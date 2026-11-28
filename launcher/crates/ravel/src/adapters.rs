//! The harness adapters: Ravel's code for each supported harness
//! (`docs/specs/lua-configuration.md`, *Harness adapters*).
//!
//! An adapter is a pure function. It writes the command line of a harness route
//! in a fixed order: the options of the mode, the model, the effort, one option
//! per directory, the delivery options of the skills, the route's own `args`
//! unchanged, and the prompt where the prompt can never be read as an option. The Ravel CLI calls it for the launch,
//! and the worker calls it for `ravel.headless_args`. An adapter knows no
//! configuration language.
//!
//! The forms were checked against the `--help` output of Claude Code 2.1.322,
//! Codex 0.172.0 and Gemini CLI 0.71.1 on 2026-11-27, the versions that
//! `mise.toml` pins.

/// A supported harness, as the field `adapter` of a harness entry names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adapter {
    ClaudeCode,
    Codex,
    GeminiCli,
}

impl Adapter {
    pub const ALL: [Adapter; 3] = [Adapter::ClaudeCode, Adapter::Codex, Adapter::GeminiCli];

    /// The value of the field `adapter`.
    pub fn name(self) -> &'static str {
        match self {
            Adapter::ClaudeCode => "claude-code",
            Adapter::Codex => "codex",
            Adapter::GeminiCli => "gemini-cli",
        }
    }

    pub fn from_name(name: &str) -> Option<Adapter> {
        Adapter::ALL
            .into_iter()
            .find(|adapter| adapter.name() == name)
    }
}

/// The parts of a harness route that an adapter writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route<'a> {
    pub model: &'a str,
    pub effort: Option<&'a str>,
    pub directories: &'a [String],
    /// The delivery options of the skills, which the skill delivery builds
    /// for this adapter (docs/specs/skill-discovery.md#native-delivery-on-a-supported-harness).
    pub delivery: &'a [String],
    pub args: &'a [String],
}

/// A route that the adapter cannot write, with the part to change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsupported {
    pub message: String,
    pub remedy: String,
}

/// The arguments of the interactive mode, for a managed process. The prompt is
/// the last argument, or the value of the last argument on Gemini CLI.
pub fn interactive(
    adapter: Adapter,
    route: &Route<'_>,
    prompt: &str,
) -> Result<Vec<String>, Unsupported> {
    let mut args = common(adapter, route)?;
    match adapter {
        // `--` ends the options, so a prompt that begins with a dash, or that
        // follows an option taking many values such as `--add-dir`, stays the
        // prompt.
        Adapter::ClaudeCode | Adapter::Codex => {
            args.push("--".to_owned());
            args.push(prompt.to_owned());
        }
        // The `=` form keeps the prompt the value of its option.
        Adapter::GeminiCli => args.push(format!("--prompt-interactive={prompt}")),
    }
    Ok(args)
}

/// The fixed request of the headless mode of Gemini CLI. Gemini CLI appends the
/// value of `--prompt` to what it reads on standard input.
pub const GEMINI_HEADLESS_REQUEST: &str = "Answer the request above.";

/// The arguments of the headless mode, for a harness run whose prompt goes on
/// standard input. The prompt is not among them.
pub fn headless(adapter: Adapter, route: &Route<'_>) -> Result<Vec<String>, Unsupported> {
    let mut args = match adapter {
        Adapter::ClaudeCode => vec!["-p".to_owned()],
        // `exec` with no prompt argument reads standard input.
        Adapter::Codex => vec!["exec".to_owned()],
        Adapter::GeminiCli => Vec::new(),
    };
    args.extend(common(adapter, route)?);
    if adapter == Adapter::GeminiCli {
        args.push(format!("--prompt={GEMINI_HEADLESS_REQUEST}"));
    }
    Ok(args)
}

/// The model, the effort, the directories and the route's own arguments.
fn common(adapter: Adapter, route: &Route<'_>) -> Result<Vec<String>, Unsupported> {
    let mut args = vec!["--model".to_owned(), route.model.to_owned()];
    if let Some(effort) = route.effort {
        match adapter {
            Adapter::ClaudeCode => args.extend(["--effort".to_owned(), effort.to_owned()]),
            Adapter::Codex => args.extend([
                "-c".to_owned(),
                format!("model_reasoning_effort={}", toml_string(effort)),
            ]),
            Adapter::GeminiCli => {
                return Err(Unsupported {
                    message: format!(
                        "the route sets the effort {effort:?}, and Gemini CLI has no option for \
                         an effort"
                    ),
                    remedy: "remove the effort from the route of the gemini-cli entry, or route \
                             the kind to a harness that takes an effort"
                        .to_owned(),
                });
            }
        }
    }
    for directory in route.directories {
        match adapter {
            Adapter::ClaudeCode | Adapter::Codex => {
                args.extend(["--add-dir".to_owned(), directory.clone()]);
            }
            Adapter::GeminiCli => {
                // Gemini CLI splits the value at each comma and trims each part,
                // with no escape, so such a directory cannot reach it intact.
                if directory.contains(',') || directory.trim() != directory {
                    return Err(Unsupported {
                        message: format!(
                            "the directory {directory:?} holds a comma or has white space at an \
                             end, which Gemini CLI splits or removes from --include-directories"
                        ),
                        remedy: format!(
                            "rename or link the directory {directory:?} to a path without a \
                             comma or white space at its ends, or route the kind to Claude Code \
                             or Codex, which take each directory as one argument"
                        ),
                    });
                }
                args.push(format!("--include-directories={directory}"));
            }
        }
    }
    args.extend(route.delivery.iter().cloned());
    args.extend(route.args.iter().cloned());
    Ok(args)
}

/// `text` as a TOML basic string, for the value of a Codex `-c` option.
/// https://toml.io/en/v1.0.0#string
pub(crate) fn toml_string(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('"');
    for character in text.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\t' => quoted.push_str("\\t"),
            '\r' => quoted.push_str("\\r"),
            control if control.is_control() => {
                quoted.push_str(&format!("\\u{:04X}", u32::from(control)));
            }
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route<'a>(
        effort: Option<&'a str>,
        directories: &'a [String],
        args: &'a [String],
    ) -> Route<'a> {
        Route {
            model: "m",
            effort,
            directories,
            delivery: &[],
            args,
        }
    }

    #[test]
    fn each_adapter_writes_its_parts_in_order() {
        let directories = ["/a".to_owned(), "/b".to_owned()];
        let args = ["--x".to_owned()];
        let full = route(Some("high"), &directories, &args);
        assert_eq!(
            interactive(Adapter::ClaudeCode, &full, "-p").unwrap(),
            [
                "--model",
                "m",
                "--effort",
                "high",
                "--add-dir",
                "/a",
                "--add-dir",
                "/b",
                "--x",
                "--",
                "-p"
            ]
        );
        assert_eq!(
            interactive(Adapter::Codex, &full, "go").unwrap(),
            [
                "--model",
                "m",
                "-c",
                "model_reasoning_effort=\"high\"",
                "--add-dir",
                "/a",
                "--add-dir",
                "/b",
                "--x",
                "--",
                "go"
            ]
        );
        let no_effort = route(None, &directories, &args);
        assert_eq!(
            interactive(Adapter::GeminiCli, &no_effort, "go").unwrap(),
            [
                "--model",
                "m",
                "--include-directories=/a",
                "--include-directories=/b",
                "--x",
                "--prompt-interactive=go"
            ]
        );
        assert_eq!(
            headless(Adapter::ClaudeCode, &no_effort).unwrap()[..3],
            ["-p", "--model", "m"]
        );
        assert_eq!(headless(Adapter::Codex, &no_effort).unwrap()[0], "exec");
        assert_eq!(
            headless(Adapter::GeminiCli, &no_effort)
                .unwrap()
                .last()
                .unwrap(),
            &format!("--prompt={GEMINI_HEADLESS_REQUEST}")
        );
    }

    #[test]
    fn gemini_cli_refuses_an_effort_and_a_directory_it_would_split() {
        assert!(interactive(Adapter::GeminiCli, &route(Some("low"), &[], &[]), "p").is_err());
        for directory in ["/work/team,private", " /lead", "/trail "] {
            let directories = [directory.to_owned()];
            let refused =
                interactive(Adapter::GeminiCli, &route(None, &directories, &[]), "p").unwrap_err();
            assert!(refused.remedy.contains(directory), "{refused:?}");
            // The same directory reaches the other harnesses as one argument.
            assert!(interactive(Adapter::Codex, &route(None, &directories, &[]), "p").is_ok());
        }
    }

    #[test]
    fn a_codex_effort_is_a_toml_string() {
        assert_eq!(toml_string("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
        assert_eq!(toml_string("\u{1}"), "\"\\u0001\"");
    }
}
