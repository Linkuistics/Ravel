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
//! The forms were checked against the `--help` output of Claude Code 2.1.322
//! and Codex 0.172.0 on 2026-11-27, the versions that `mise.toml` pins.

/// A supported harness, as the field `adapter` of a harness entry names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adapter {
    ClaudeCode,
    Codex,
}

impl Adapter {
    pub const ALL: [Adapter; 2] = [Adapter::ClaudeCode, Adapter::Codex];

    /// The value of the field `adapter`.
    pub fn name(self) -> &'static str {
        match self {
            Adapter::ClaudeCode => "claude-code",
            Adapter::Codex => "codex",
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

/// The arguments of the interactive mode, for a managed process. The prompt is
/// the last argument.
pub fn interactive(adapter: Adapter, route: &Route<'_>, prompt: &str) -> Vec<String> {
    let mut args = common(adapter, route);
    // End the options even when the prompt begins with a dash or follows
    // an option that takes multiple values.
    args.push("--".to_owned());
    args.push(prompt.to_owned());
    args
}

/// The arguments of the headless mode, for a harness run whose prompt goes on
/// standard input. The prompt is not among them.
pub fn headless(adapter: Adapter, route: &Route<'_>) -> Vec<String> {
    let mut args = match adapter {
        Adapter::ClaudeCode => vec!["-p".to_owned()],
        // `exec` with no prompt argument reads standard input.
        Adapter::Codex => vec!["exec".to_owned()],
    };
    args.extend(common(adapter, route));
    args
}

/// The model, the effort, the directories and the route's own arguments.
fn common(adapter: Adapter, route: &Route<'_>) -> Vec<String> {
    let mut args = vec!["--model".to_owned(), route.model.to_owned()];
    if let Some(effort) = route.effort {
        match adapter {
            Adapter::ClaudeCode => args.extend(["--effort".to_owned(), effort.to_owned()]),
            Adapter::Codex => args.extend([
                "-c".to_owned(),
                format!("model_reasoning_effort={}", toml_string(effort)),
            ]),
        }
    }
    for directory in route.directories {
        args.extend(["--add-dir".to_owned(), directory.clone()]);
    }
    args.extend(route.delivery.iter().cloned());
    args.extend(route.args.iter().cloned());
    args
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
            interactive(Adapter::ClaudeCode, &full, "-p"),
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
            interactive(Adapter::Codex, &full, "go"),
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
            headless(Adapter::ClaudeCode, &no_effort)[..3],
            ["-p", "--model", "m"]
        );
        assert_eq!(headless(Adapter::Codex, &no_effort)[0], "exec");
    }

    #[test]
    fn each_directory_is_one_argument() {
        let directories = ["/work/team,private".to_owned(), " /lead ".to_owned()];
        for adapter in Adapter::ALL {
            let args = interactive(adapter, &route(None, &directories, &[]), "p");
            assert_eq!(
                &args[2..6],
                ["--add-dir", "/work/team,private", "--add-dir", " /lead "]
            );
        }
    }

    #[test]
    fn a_codex_effort_is_a_toml_string() {
        assert_eq!(toml_string("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
        assert_eq!(toml_string("\u{1}"), "\"\\u0001\"");
    }
}
