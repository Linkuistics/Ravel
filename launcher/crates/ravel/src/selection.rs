//! The judge of a selection in the command form with prompt places, or in the
//! harness form (`docs/specs/configuration-evaluation.md`, *Request, context and
//! selection*, and `docs/specs/lua-configuration.md`, *Harness adapters*).
//!
//! The Ravel CLI places the prompt itself: at each prompt marker of a command
//! route, or through the adapter of a harness route. A selection never carries
//! a prompt body, so none reaches a notice or a log. The display form of the
//! arguments writes a placeholder, such as `<prompt>`, in each place
//! (`docs/specs/skill-discovery.md`, *The routing notice and the logs*).

use serde_json::{Map, Value};

use crate::adapters::{self, Adapter};
use crate::config::Command;
use crate::refusal::{EXIT_REFUSED, Refusal, Stage};
use crate::settings::Directory;
use crate::skills::delivery::Requested;

/// What the display form writes in the place of the prompt.
pub const PROMPT_PLACE: &str = "<prompt>";

/// The three texts that a route can place, by its markers or through its
/// adapter (`docs/specs/skill-discovery.md`, *The prepared prompt and the
/// markers*).
#[derive(Clone, Copy, Debug)]
pub struct Texts<'a> {
    /// The prepared prompt: `ravel.prompt`, and the prompt of a harness route.
    pub prompt: &'a str,
    /// `ravel.original_prompt`.
    pub original: &'a str,
    /// `ravel.preamble`.
    pub preamble: &'a str,
    /// The delivery options that the adapter of a harness route adds after
    /// the directory options. Empty without a native delivery.
    pub options: &'a [String],
    /// The delivery options as the routing notice shows them, with
    /// `<skill-text>` in place of the skill text that an option holds.
    pub shown_options: &'a [String],
}

impl<'a> Texts<'a> {
    /// The texts of an empty skill selection.
    pub fn plain(original: &'a str) -> Self {
        Texts {
            prompt: original,
            original,
            preamble: "",
            options: &[],
            shown_options: &[],
        }
    }

    /// The placeholders of the routing notice.
    pub const SHOWN: Texts<'static> = Texts {
        prompt: PROMPT_PLACE,
        original: "<original-prompt>",
        preamble: "<preamble>",
        options: &[],
        shown_options: &[],
    };
}

/// The command to launch, and the program to resolve for it.
#[derive(Debug)]
pub struct Judged {
    pub command: Command,
    pub directories: adapters::opencode::Directories,
    /// What the notice reports about a model-chosen route: the kind, the
    /// outcome and the chosen name, or `null` for any other route
    /// (`docs/specs/lua-configuration.md`, *A kind that a model routes*).
    pub decision: Value,
    /// The members that a version-3 notice adds to `selection`: the form of
    /// the route, and for a harness route its entry and its adapter
    /// (`docs/specs/configuration-evaluation.md`, *Diagnostics, notices and
    /// results*).
    pub form: Map<String, Value>,
    /// The skill selection that the route carries, as the worker sent it.
    pub skills: Requested,
}

/// Judge the selection document of a language whose specification has prompt
/// places and harness routes.
pub fn judge(
    result: &Value,
    kind: &str,
    source: &str,
    directory: &Directory,
    texts: &Texts<'_>,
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
    let skills = match fields.get("skills") {
        None => Requested::default(),
        Some(value) => Requested::from_document(value)
            .map_err(|message| malformed("result.skills", message))?,
    };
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
                    "skills",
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
                        "set adapter in harnesses.{name} of settings.json to claude-code, codex or opencode, or route the kind to a command route"
                    ),
                )
            })?;
            let job = if adapter == Adapter::OpenCode {
                if !skills.names_no_skill() {
                    adapters::opencode::check_skill_options(&args)
                        .map_err(|why| unsupported(why, adapters::opencode::REMEDY.to_owned()))?;
                }
                adapters::opencode::preflight(result)
                    .map_err(|why| unsupported(why, adapters::opencode::REMEDY.to_owned()))?
            } else {
                Default::default()
            };
            let model = text("model")?;
            let route = adapters::Route {
                model: &model,
                effort: effort.as_deref(),
                directories: &directories,
                delivery: texts.options,
                args: &args,
            };
            let built = adapters::interactive(adapter, &route, texts.prompt);
            let shown_route = adapters::Route {
                delivery: texts.shown_options,
                ..route.clone()
            };
            let shown = adapters::interactive(adapter, &shown_route, PROMPT_PLACE);
            Ok(Judged {
                directories: job,
                command: Command {
                    program: entry.program.clone(),
                    args: built,
                    provider: text("provider")?,
                    model,
                    effort: effort.unwrap_or_default(),
                    reason: text("reason")?,
                    shown: Some(shown),
                    markers: Vec::new(),
                },
                decision,
                form: Map::from_iter([
                    ("form".to_owned(), Value::from("harness")),
                    ("harness".to_owned(), Value::from(name)),
                    ("adapter".to_owned(), Value::from(adapter.name())),
                    (
                        "accountWarnings".to_owned(),
                        adapters::account_warnings(adapter),
                    ),
                ]),
                skills,
            })
        }
        Some("selected") => {
            only(
                fields,
                &[
                    "status", "program", "args", "provider", "model", "effort", "reason",
                    "decision", "skills",
                ],
                &malformed,
            )?;
            let items = fields
                .get("args")
                .and_then(Value::as_array)
                .ok_or_else(|| malformed("result.args", "`args` must be an array".to_owned()))?;
            let mut args = Vec::with_capacity(items.len());
            let mut shown = Vec::with_capacity(items.len());
            let mut markers = Vec::new();
            for (index, item) in items.iter().enumerate() {
                let location = format!("result.args[{}]", index + 1);
                let not_argument = || {
                    malformed(
                        &location,
                        "an argument is a string, a prompt marker or a joined argument".to_owned(),
                    )
                };
                let parts = match item {
                    Value::String(text) => vec![Part::Text(text)],
                    Value::Object(object) => match marker(object) {
                        Some(marker) => vec![Part::Marker(marker)],
                        None => joined(object).ok_or_else(not_argument)?,
                    },
                    _ => return Err(not_argument()),
                };
                markers.extend(parts.iter().filter_map(|part| match part {
                    Part::Marker(marker) => Some(*marker),
                    Part::Text(_) => None,
                }));
                let write = |texts: &Texts<'_>| -> String {
                    parts
                        .iter()
                        .map(|part| match part {
                            Part::Text(text) => *text,
                            Part::Marker(marker) => marker.text(texts),
                        })
                        .collect()
                };
                let argument = write(texts);
                if let Some(offset) = argument.find('\0') {
                    return Err(malformed(
                        &location,
                        format!("a NUL character at byte {offset}, which no argument can carry"),
                    ));
                }
                args.push(argument);
                shown.push(write(&Texts::SHOWN));
            }
            Ok(Judged {
                directories: Default::default(),
                command: Command {
                    program: text("program")?,
                    args,
                    provider: text("provider")?,
                    model: text("model")?,
                    effort: text("effort")?,
                    reason: text("reason")?,
                    shown: Some(shown),
                    markers: {
                        markers.sort_unstable();
                        markers.dedup();
                        markers
                    },
                },
                decision,
                form: Map::from_iter([("form".to_owned(), Value::from("command"))]),
                skills,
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
    let mut decision = given.clone();
    decision["warnings"] = Value::Array(vec![adapters::tool_warning()]);
    Ok(decision)
}

enum Part<'a> {
    Text(&'a str),
    Marker(Marker),
}

/// The three prompt markers of a command route.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Marker {
    Prompt,
    Original,
    Preamble,
}

impl Marker {
    /// The name of the marker in a configuration script.
    pub fn name(self) -> &'static str {
        match self {
            Marker::Prompt => "ravel.prompt",
            Marker::Original => "ravel.original_prompt",
            Marker::Preamble => "ravel.preamble",
        }
    }

    /// The text that the marker places, from `texts`.
    pub fn text<'a>(self, texts: &Texts<'a>) -> &'a str {
        match self {
            Marker::Prompt => texts.prompt,
            Marker::Original => texts.original,
            Marker::Preamble => texts.preamble,
        }
    }
}

/// The marker that `object` writes: `{"ravelPrompt": true}`,
/// `{"ravelOriginalPrompt": true}` or `{"ravelPreamble": true}`.
fn marker(object: &Map<String, Value>) -> Option<Marker> {
    let (name, value) = object.iter().next().filter(|_| object.len() == 1)?;
    if value != &Value::Bool(true) {
        return None;
    }
    match name.as_str() {
        "ravelPrompt" => Some(Marker::Prompt),
        "ravelOriginalPrompt" => Some(Marker::Original),
        "ravelPreamble" => Some(Marker::Preamble),
        _ => None,
    }
}

/// The parts of `{"ravelJoin": PARTS}`: at least two, each a string or a
/// marker, and at least one a marker.
fn joined(object: &Map<String, Value>) -> Option<Vec<Part<'_>>> {
    if object.len() != 1 {
        return None;
    }
    let parts = object.get("ravelJoin")?.as_array()?;
    let parts: Option<Vec<Part<'_>>> = parts
        .iter()
        .map(|part| match part {
            Value::String(text) => Some(Part::Text(text)),
            Value::Object(object) => marker(object).map(Part::Marker),
            _ => None,
        })
        .collect();
    let parts = parts?;
    (parts.len() >= 2 && parts.iter().any(|part| matches!(part, Part::Marker(_)))).then_some(parts)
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
            &Texts::plain("the task"),
        )
        .unwrap();
        assert_eq!(judged.command.args, ["--x", "--query=the task", "the task"]);
        assert_eq!(
            judged.command.shown.unwrap(),
            ["--x", "--query=<prompt>", "<prompt>"]
        );
        assert_eq!(judged.skills, Requested::default());
    }

    #[test]
    fn each_marker_places_its_own_text_and_shows_its_own_placeholder() {
        let judged = judge(
            &json!({
                "status": "selected", "program": "agent", "provider": "p", "model": "m",
                "effort": "e", "reason": "r",
                "args": [
                    {"ravelPreamble": true},
                    {"ravelJoin": ["--q=", {"ravelOriginalPrompt": true}, "/", {"ravelPrompt": true}]},
                ],
                "skills": {"applied": ["a:x"], "available": [], "bareNames": []},
            }),
            "impl",
            "/c.lua",
            &directory(),
            &Texts {
                prompt: "PREPARED",
                original: "TASK",
                preamble: "PRE",
                options: &[],
                shown_options: &[],
            },
        )
        .unwrap();
        assert_eq!(judged.command.args, ["PRE", "--q=TASK/PREPARED"]);
        assert_eq!(
            judged.command.shown.unwrap(),
            ["<preamble>", "--q=<original-prompt>/<prompt>"]
        );
        assert_eq!(judged.skills.applied, ["a:x"]);
    }

    #[test]
    fn a_harness_route_needs_an_entry_with_an_adapter() {
        let route = |harness: &str| {
            json!({
                "status": "selected", "harness": harness, "provider": "p", "model": "m",
                "effort": null, "directories": [], "args": [], "reason": "r",
            })
        };
        let judged = judge(
            &route("claude"),
            "impl",
            "/c.lua",
            &directory(),
            &Texts::plain("-go"),
        )
        .unwrap();
        assert_eq!(judged.command.program, "claude");
        assert_eq!(judged.command.args, ["--model", "m", "--", "-go"]);
        for missing in ["bare", "absent"] {
            let refusal = judge(
                &route(missing),
                "impl",
                "/c.lua",
                &directory(),
                &Texts::plain("p"),
            )
            .unwrap_err();
            assert_eq!(refusal.code, "route_unsupported");
        }
    }
}
