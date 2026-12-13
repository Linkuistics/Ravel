//! The harness adapters: Ravel's code for each supported harness
//! (`docs/specs/lua-configuration.md`, *Harness adapters*).
//!
//! The CLI builds a command line from the checked route. The worker uses
//! the same argument builder for `ravel.headless_args`. The host also checks
//! project trust, prepares job-specific settings and decodes decisions for
//! OpenCode 2.5.1. The adapters know no configuration language.
//!
//! The forms were checked against the `--help` output of Claude Code 2.1.322
//! and Codex 0.172.0 on 2026-11-27, the versions that `mise.toml` pins.

pub(crate) mod opencode;

use serde_json::{Value, json};

/// A supported harness, as the field `adapter` of a harness entry names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adapter {
    ClaudeCode,
    Codex,
    OpenCode,
}

impl Adapter {
    pub const ALL: [Adapter; 3] = [Adapter::ClaudeCode, Adapter::Codex, Adapter::OpenCode];

    /// The value of the field `adapter`.
    pub fn name(self) -> &'static str {
        match self {
            Adapter::ClaudeCode => "claude-code",
            Adapter::Codex => "codex",
            Adapter::OpenCode => "opencode",
        }
    }

    pub fn from_name(name: &str) -> Option<Adapter> {
        Adapter::ALL
            .into_iter()
            .find(|adapter| adapter.name() == name)
    }
}

/// Report presence only, including empty variables. This is independent of
/// the script's environment grants and of the skill selection.
pub fn account_warnings(adapter: Adapter) -> Value {
    let mut names = Vec::new();
    if matches!(adapter, Adapter::ClaudeCode | Adapter::OpenCode) {
        names.extend([
            "ANTHROPIC_API_KEY",
            "ANTHROPIC_AUTH_TOKEN",
            "CLAUDE_CODE_OAUTH_TOKEN",
            "CLAUDE_CODE_USE_BEDROCK",
            "CLAUDE_CODE_USE_FOUNDRY",
            "CLAUDE_CODE_USE_VERTEX",
        ]);
    }
    if matches!(adapter, Adapter::Codex | Adapter::OpenCode) {
        names.extend(["CODEX_API_KEY", "OPENAI_API_KEY"]);
    }
    if adapter == Adapter::OpenCode {
        names.extend([
            "GEMINI_API_KEY",
            "GOOGLE_API_KEY",
            "KIMI_API_KEY",
            "OPENROUTER_API_KEY",
        ]);
    }
    names.retain(|name| std::env::var_os(name).is_some());
    names.sort_unstable();
    let mut warnings = Vec::new();
    if !names.is_empty() {
        warnings.push(json!({"code":"credential_override", "names":names}));
    }
    if adapter == Adapter::OpenCode {
        warnings.push(json!({"code":"service_selection","names":[]}));
    }
    Value::Array(warnings)
}

pub fn account_text(warnings: &Value, indent: &str) -> String {
    let mut text = String::new();
    for warning in warnings.as_array().into_iter().flatten() {
        if warning["code"] == "service_selection" {
            text.push_str(&format!("{indent}warning service_selection. OpenCode title, summary and child requests can send task data to another service and incur charges. Check allowed services and spending limits before use.\n"));
            continue;
        }
        let names = warning["names"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        text.push_str(&format!(
            "{indent}warning credential_override ({names}). Check the intended login and remove unintended overrides from the calling environment.\n"
        ));
    }
    text
}

pub const DECISION_TOOLS: &str = "Untrusted input can direct tools with the harness's permissions, even during preview. Restrict the deciding harness before use.";

pub fn tool_warning() -> Value {
    json!({"code":"decision_tools", "message":DECISION_TOOLS})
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
    if adapter == Adapter::OpenCode {
        let mut args = opencode::arguments(route, &["mini", "--standalone"]);
        // Mini 2.5.1 parses a separate "--help" as an option even after --prompt.
        // https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/cli/src/mini.ts#L190-L193
        args.push(format!("--prompt={prompt}"));
        return args;
    }
    let mut args = common(adapter, route);
    // End the options even when the prompt begins with a dash or follows
    // an option that takes multiple values.
    args.push("--".to_owned());
    args.push(prompt.to_owned());
    args
}

/// Only these checked route fields can influence a decision. The host
/// supplies the adapter and the program from settings.
pub fn decision_args(
    adapter: Adapter,
    fields: &Value,
    args: &[String],
) -> Result<Vec<String>, String> {
    let model = fields["model"].as_str().ok_or("a decision has no model")?;
    let effort = match &fields["effort"] {
        Value::Null => None,
        Value::String(value) => Some(value.as_str()),
        _ => return Err("a decision has invalid effort".into()),
    };
    let directories = fields["directories"]
        .as_array()
        .ok_or("a decision has no directories array")?
        .iter()
        .map(|v| v.as_str().map(str::to_owned))
        .collect::<Option<Vec<_>>>()
        .ok_or("a decision directory is not a string")?;
    Ok(headless(
        adapter,
        &Route {
            model,
            effort,
            directories: &directories,
            delivery: &[],
            args,
        },
    ))
}

/// The arguments of the headless mode, for a harness run whose prompt goes on
/// standard input. The prompt is not among them.
pub fn headless(adapter: Adapter, route: &Route<'_>) -> Vec<String> {
    let mut args = match adapter {
        Adapter::ClaudeCode => vec!["-p".to_owned()],
        // `exec` with no prompt argument reads standard input.
        Adapter::Codex => vec!["exec".to_owned()],
        Adapter::OpenCode => {
            return opencode::arguments(route, &["run", "--standalone", "--format", "json"]);
        }
    };
    args.extend(common(adapter, route));
    args
}

/// The model, the effort, the directories and the route's own arguments.
fn common(adapter: Adapter, route: &Route<'_>) -> Vec<String> {
    let mut args = vec!["--model".to_owned(), route.model.to_owned()];
    if let Some(effort) = route.effort {
        match adapter {
            Adapter::OpenCode => unreachable!("OpenCode combines model and effort"),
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
        for adapter in [Adapter::ClaudeCode, Adapter::Codex] {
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
