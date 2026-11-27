//! The judge of a selection in the command form with prompt places, or in the
//! harness form (`docs/specs/configuration-evaluation.md`, *Request, context and
//! selection*, and `docs/specs/lua-configuration.md`, *Harness adapters*).
//!
//! The Ravel CLI places the prompt itself: at each `{"ravelPrompt": true}` of a
//! command route, or through the adapter of a harness route. A selection never
//! carries a prompt body, so none reaches a notice or a log. The display form of
//! the arguments writes `<prompt>` in each place.

use serde_json::{Map, Value};

use crate::adapters::{self, Adapter};
use crate::config::Command;
use crate::refusal::{EXIT_REFUSED, Refusal, Stage};
use crate::settings::Directory;

/// What the display form writes in the place of the prompt.
pub const PROMPT_PLACE: &str = "<prompt>";

/// The command to launch, and the program to resolve for it.
#[derive(Debug)]
pub struct Judged {
    pub command: Command,
    /// What the notice reports about a model-chosen route: the kind, the
    /// outcome and the chosen name, or `null` for any other route
    /// (`docs/specs/lua-configuration.md`, *A kind that a model routes*).
    pub decision: Value,
    /// The members that a version-3 notice adds to `selection`: the form of
    /// the route, and for a harness route its entry and its adapter
    /// (`docs/specs/configuration-evaluation.md`, *Diagnostics, notices and
    /// results*).
    pub form: Map<String, Value>,
}

/// Judge the selection document of a language whose specification has prompt
/// places and harness routes.
pub fn judge(
    result: &Value,
    kind: &str,
    source: &str,
    directory: &Directory,
    prompt: &str,
) -> Result<Judged, Refusal> {
    let malformed = |location: &str, message: String| {
        Refusal::new(
            "selection_malformed",
            Stage::Selection,
            EXIT_REFUSED,
            message,
            format!(
                "return a route table, a function or ravel.refuse {{ … }} from the route value in {source}"
            ),
        )
        .source(source)
        .location(location)
    };
    let fields = result
        .as_object()
        .ok_or_else(|| malformed("result", "a selection is an object".to_owned()))?;
    let text = |name: &str| -> Result<String, Refusal> {
        match fields.get(name) {
            Some(Value::String(text)) if !text.trim().is_empty() && !text.contains('\0') => {
                Ok(text.clone())
            }
            _ => Err(malformed(
                &format!("result.{name}"),
                format!("`{name}` must be a nonblank string without a NUL"),
            )),
        }
    };
    let decision = decision(fields, &malformed)?;
    match fields.get("status").and_then(Value::as_str) {
        Some("refused") => {
            only(fields, &["status", "code", "message", "remedy"], &malformed)?;
            let (code, message, remedy) = (text("code")?, text("message")?, text("remedy")?);
            Err(Refusal::new(
                "config_refused",
                Stage::Selection,
                EXIT_REFUSED,
                format!("the configuration script {source} refused the selection: {message}"),
                remedy,
            )
            .config_code(code)
            .input(format!("--kind {kind}"))
            .source(source))
        }
        Some("selected") if fields.contains_key("harness") => {
            only(
                fields,
                &[
                    "status",
                    "harness",
                    "provider",
                    "model",
                    "effort",
                    "directories",
                    "args",
                    "reason",
                    "decision",
                ],
                &malformed,
            )?;
            let name = text("harness")?;
            let effort = match fields.get("effort") {
                Some(Value::Null) | None => None,
                Some(_) => Some(text("effort")?),
            };
            let directories = strings(fields, "directories", &malformed)?;
            let args = strings(fields, "args", &malformed)?;
            let unsupported = |message: String, remedy: String| {
                Refusal::new(
                    "route_unsupported",
                    Stage::Selection,
                    EXIT_REFUSED,
                    message,
                    remedy,
                )
                .source(source)
                .input(format!("--kind {kind}"))
            };
            let entry = directory.harnesses.get(&name).ok_or_else(|| {
                unsupported(
                    format!("the route of the kind {kind:?} names the harness entry {name:?}, which the settings do not hold"),
                    format!("add the harness entry {name:?} with an adapter to settings.json, or route the kind to a command route"),
                )
            })?;
            let adapter: Adapter = entry.adapter.ok_or_else(|| {
                unsupported(
                    format!("the harness entry {name:?} names no adapter, so Ravel cannot build its command line"),
                    format!(
                        "set adapter in harnesses.{name} of settings.json to claude-code, codex or gemini-cli, or route the kind to a command route"
                    ),
                )
            })?;
            let model = text("model")?;
            let route = adapters::Route {
                model: &model,
                effort: effort.as_deref(),
                directories: &directories,
                args: &args,
            };
            let built = adapters::interactive(adapter, &route, prompt)
                .map_err(|refused| unsupported(refused.message, refused.remedy))?;
            let shown = adapters::interactive(adapter, &route, PROMPT_PLACE)
                .map_err(|refused| unsupported(refused.message, refused.remedy))?;
            Ok(Judged {
                command: Command {
                    program: entry.program.clone(),
                    args: built,
                    provider: text("provider")?,
                    model,
                    effort: effort.unwrap_or_default(),
                    reason: text("reason")?,
                    shown: Some(shown),
                },
                decision,
                form: Map::from_iter([
                    ("form".to_owned(), Value::from("harness")),
                    ("harness".to_owned(), Value::from(name)),
                    ("adapter".to_owned(), Value::from(adapter.name())),
                ]),
            })
        }
        Some("selected") => {
            only(
                fields,
                &[
                    "status", "program", "args", "provider", "model", "effort", "reason",
                    "decision",
                ],
                &malformed,
            )?;
            let items = fields
                .get("args")
                .and_then(Value::as_array)
                .ok_or_else(|| malformed("result.args", "`args` must be an array".to_owned()))?;
            let mut args = Vec::with_capacity(items.len());
            let mut shown = Vec::with_capacity(items.len());
            for (index, item) in items.iter().enumerate() {
                let location = format!("result.args[{}]", index + 1);
                let parts = match item {
                    Value::String(text) => vec![Part::Text(text)],
                    Value::Object(object) if is_prompt(object) => vec![Part::Prompt],
                    Value::Object(object) => joined(object).ok_or_else(|| {
                        malformed(
                            &location,
                            "an argument is a string, ravel.prompt or a joined argument".to_owned(),
                        )
                    })?,
                    _ => {
                        return Err(malformed(
                            &location,
                            "an argument is a string, ravel.prompt or a joined argument".to_owned(),
                        ));
                    }
                };
                let write = |place: &str| -> String {
                    parts
                        .iter()
                        .map(|part| match part {
                            Part::Text(text) => *text,
                            Part::Prompt => place,
                        })
                        .collect()
                };
                let argument = write(prompt);
                if let Some(offset) = argument.find('\0') {
                    return Err(malformed(
                        &location,
                        format!("a NUL character at byte {offset}, which no argument can carry"),
                    ));
                }
                args.push(argument);
                shown.push(write(PROMPT_PLACE));
            }
            Ok(Judged {
                command: Command {
                    program: text("program")?,
                    args,
                    provider: text("provider")?,
                    model: text("model")?,
                    effort: text("effort")?,
                    reason: text("reason")?,
                    shown: Some(shown),
                },
                decision,
                form: Map::from_iter([("form".to_owned(), Value::from("command"))]),
            })
        }
        _ => Err(malformed(
            "result.status",
            "`status` must be \"selected\" or \"refused\"".to_owned(),
        )),
    }
}

/// The `decision` member of a selected route: an object of the strings `kind`,
/// `outcome` and `choice`, or `null` when the route has none. A refusal never
/// carries one.
fn decision(
    fields: &Map<String, Value>,
    malformed: &impl Fn(&str, String) -> Refusal,
) -> Result<Value, Refusal> {
    let Some(given) = fields.get("decision") else {
        return Ok(Value::Null);
    };
    let well_formed = given.as_object().is_some_and(|members| {
        members.len() == 3
            && ["kind", "outcome", "choice"]
                .iter()
                .all(|name| members.get(*name).is_some_and(Value::is_string))
    });
    if !well_formed || fields.get("status") != Some(&Value::from("selected")) {
        return Err(malformed(
            "result.decision",
            "`decision` belongs to a selected route, and holds the strings kind, outcome and choice"
                .to_owned(),
        ));
    }
    Ok(given.clone())
}

enum Part<'a> {
    Text(&'a str),
    Prompt,
}

fn is_prompt(object: &Map<String, Value>) -> bool {
    object.len() == 1 && object.get("ravelPrompt") == Some(&Value::Bool(true))
}

/// The parts of `{"ravelJoin": PARTS}`: at least two, each a string or the
/// prompt, and at least one the prompt.
fn joined(object: &Map<String, Value>) -> Option<Vec<Part<'_>>> {
    if object.len() != 1 {
        return None;
    }
    let parts = object.get("ravelJoin")?.as_array()?;
    let parts: Option<Vec<Part<'_>>> = parts
        .iter()
        .map(|part| match part {
            Value::String(text) => Some(Part::Text(text)),
            Value::Object(object) if is_prompt(object) => Some(Part::Prompt),
            _ => None,
        })
        .collect();
    let parts = parts?;
    (parts.len() >= 2 && parts.iter().any(|part| matches!(part, Part::Prompt))).then_some(parts)
}

fn only(
    fields: &Map<String, Value>,
    allowed: &[&str],
    malformed: &dyn Fn(&str, String) -> Refusal,
) -> Result<(), Refusal> {
    match fields.keys().find(|key| !allowed.contains(&key.as_str())) {
        Some(unknown) => Err(malformed(
            &format!("result.{unknown}"),
            format!(
                "unknown field `{unknown}`: this selection has only {}",
                allowed.join(", ")
            ),
        )),
        None => Ok(()),
    }
}

fn strings(
    fields: &Map<String, Value>,
    name: &str,
    malformed: &dyn Fn(&str, String) -> Refusal,
) -> Result<Vec<String>, Refusal> {
    let items = fields.get(name).and_then(Value::as_array).ok_or_else(|| {
        malformed(
            &format!("result.{name}"),
            format!("`{name}` must be an array of strings"),
        )
    })?;
    items
        .iter()
        .map(|item| match item {
            Value::String(text) if !text.contains('\0') => Ok(text.clone()),
            _ => Err(malformed(
                &format!("result.{name}"),
                format!("`{name}` must be an array of strings without a NUL"),
            )),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::harness_entries::Harness;

    fn directory() -> Directory {
        let mut directory = Directory::default();
        for (name, adapter) in [("claude", Some(Adapter::ClaudeCode)), ("bare", None)] {
            directory.harnesses.insert(
                name.to_owned(),
                Harness {
                    program: name.to_owned(),
                    capabilities: Vec::new(),
                    adapter,
                },
            );
        }
        directory
    }

    #[test]
    fn a_command_route_places_the_prompt_and_shows_its_places() {
        let judged = judge(
            &json!({
                "status": "selected", "program": "agent", "provider": "p", "model": "m",
                "effort": "e", "reason": "r",
                "args": ["--x", {"ravelJoin": ["--query=", {"ravelPrompt": true}]}, {"ravelPrompt": true}],
            }),
            "impl",
            "/c.lua",
            &directory(),
            "the task",
        )
        .unwrap();
        assert_eq!(judged.command.args, ["--x", "--query=the task", "the task"]);
        assert_eq!(
            judged.command.shown.unwrap(),
            ["--x", "--query=<prompt>", "<prompt>"]
        );
    }

    #[test]
    fn a_harness_route_needs_an_entry_with_an_adapter() {
        let route = |harness: &str| {
            json!({
                "status": "selected", "harness": harness, "provider": "p", "model": "m",
                "effort": null, "directories": [], "args": [], "reason": "r",
            })
        };
        let judged = judge(&route("claude"), "impl", "/c.lua", &directory(), "-go").unwrap();
        assert_eq!(judged.command.program, "claude");
        assert_eq!(judged.command.args, ["--model", "m", "--", "-go"]);
        for missing in ["bare", "absent"] {
            let refusal = judge(&route(missing), "impl", "/c.lua", &directory(), "p").unwrap_err();
            assert_eq!(refusal.code, "route_unsupported");
        }
    }
}
