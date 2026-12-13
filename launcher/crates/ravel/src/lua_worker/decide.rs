//! A kind that a model routes (`docs/specs/lua-configuration.md`, *A kind that
//! a model routes*).
//!
//! `ravel.decide { … }` checks its fields when it is called and returns a
//! decision: a sealed, empty table whose checked snapshot the worker keeps. The
//! snapshot holds `ask` and every menu route merged and checked as JSON, so a
//! later change to a shared base table cannot change the decision.
//!
//! When the route of the kind resolves to a decision, [`run`] follows the steps
//! of the spec. It reads `ravel.remaining()` once, computes the deadline of the
//! run, runs the deciding model through its adapter's headless form with the
//! text on standard input, and checks the answer against the menu. Every outcome
//! other than `chosen` gives the fallback, or refuses as `decision_failed`.
//!
//! No question, task, answer or reason of the model leaves this module in a
//! failure or a route. The route reports the kind, the outcome and the chosen
//! name.

use std::collections::BTreeMap;
use std::rc::Rc;

use mlua::{Lua, MultiValue, Table, Value as Lua_};
use serde_json::{Map, Value, json};

use super::convert::{self, Place, Shape, type_name};
use super::engine::State;
use super::ravel::{self as host, invalid};
use super::routes;
use crate::config_worker::ScriptFailure;
use crate::schema::Schema;

const FUNCTION: &str = "decide";

/// The fields of the argument of `ravel.decide`, in the order of their names.
const FIELDS: [&str; 6] = ["ask", "choose", "fallback", "question", "sees", "timeoutMs"];

/// The request fields that `sees` can name.
const SEEN: [&str; 5] = ["context", "cwd", "kind", "params", "taskId"];

/// The size of a menu.
const MENU: std::ops::RangeInclusive<usize> = 1..=16;

/// The shortest deadline of a run, in milliseconds. `timeoutMs` is at least
/// this, and a deadline under it is the outcome `no_time`.
pub const SHORTEST_MS: u64 = 1_000;

/// The question when the decision sets none.
pub const DEFAULT_QUESTION: &str = "Choose the route that fits the caller's task best.";

/// The time that a decision keeps back from the whole deadline: the kill-grace
/// of the runner, for the teardown of a run that reaches its deadline, and one
/// second for the answer, the check and the fallback.
pub fn reserve_ms() -> u64 {
    let kill_grace = crate::run::ESCALATION.kill_grace.as_millis();
    u64::try_from(kill_grace).unwrap_or(u64::MAX) + 1_000
}

/// The checked snapshot of one decision.
#[derive(Debug)]
pub struct Decision {
    /// The deciding model: a checked harness route, without `reason`.
    ask: Value,
    /// Each menu name, in the order of the names.
    menu: BTreeMap<String, Entry>,
    question: Option<String>,
    sees: Vec<String>,
    fallback: Option<String>,
    timeout_ms: Option<u64>,
}

#[derive(Debug)]
struct Entry {
    /// A checked route table, without `reason` unless the owner wrote one.
    route: Value,
    when: String,
}

/// How a decision ended. Every outcome but `Chosen` uses the fallback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Chosen(String),
    NoBudget,
    NoTime,
    /// The run did not start, with the code of the reason.
    Unavailable(String),
    TimedOut,
    /// The run was signalled, broke the output bound or exited with a status
    /// other than 0. The text says which, and holds nothing the model wrote.
    Failed(String),
    InvalidAnswer,
}

impl Outcome {
    pub fn name(&self) -> &'static str {
        match self {
            Outcome::Chosen(_) => "chosen",
            Outcome::NoBudget => "no_budget",
            Outcome::NoTime => "no_time",
            Outcome::Unavailable(_) => "unavailable",
            Outcome::TimedOut => "timed_out",
            Outcome::Failed(_) => "failed",
            Outcome::InvalidAnswer => "invalid_answer",
        }
    }
}

/// `ravel.decide { … }`: check the fields and return a decision.
pub fn create(lua: &Lua, state: &Rc<State>, args: MultiValue) -> mlua::Result<Table> {
    let bad = |field: &str, reason: String| invalid(lua, state, FUNCTION, field, &reason);
    let Some(Lua_::Table(given)) = args.front() else {
        return Err(bad(
            "decision",
            "it must be a table with ask, choose and the optional question, sees, fallback and \
             timeoutMs"
                .to_owned(),
        ));
    };
    let mut fields = BTreeMap::new();
    for pair in given.pairs::<Lua_, Lua_>() {
        let (key, value) = pair?;
        let Lua_::String(name) = &key else {
            return Err(bad(
                "decision",
                format!(
                    "it holds a key that is {}, and only field names are allowed",
                    type_name(&key)
                ),
            ));
        };
        let Ok(name) = name.to_str() else {
            return Err(bad("decision", "a field name is not UTF-8".to_owned()));
        };
        fields.insert(name.to_owned(), value);
    }
    if let Some(unknown) = fields.keys().find(|name| !FIELDS.contains(&name.as_str())) {
        return Err(bad(unknown, routes::unknown_field("", unknown, &FIELDS)));
    }

    // Each field in the order of the names, so the first refusal is the same on
    // every run. `fallback` is checked against the menu after the menu.
    let ask = match fields.get("ask") {
        None => {
            return Err(bad(
                "ask",
                "it is required: the harness route of the deciding model".to_owned(),
            ));
        }
        Some(Lua_::Table(table)) => {
            let route = routes::route(&state.kit, table, "ask", "host_request_invalid")
                .map_err(|problem| bad("ask", problem.message))?;
            if route.get("harness").is_none() {
                return Err(bad(
                    "ask",
                    "it is a command route, and the deciding model needs a harness route, whose \
                     adapter writes the headless form"
                        .to_owned(),
                ));
            }
            route
        }
        Some(other) => {
            return Err(bad(
                "ask",
                format!("expected a route table, got {}", type_name(other)),
            ));
        }
    };
    let menu = match fields.get("choose") {
        None => {
            return Err(bad(
                "choose",
                "it is required: the menu of 1 to 16 named routes".to_owned(),
            ));
        }
        Some(Lua_::Table(table)) => {
            menu(state, table).map_err(|(field, reason)| bad(&field, reason))?
        }
        Some(other) => {
            return Err(bad(
                "choose",
                format!("expected a table, got {}", type_name(other)),
            ));
        }
    };
    let fallback = match fields.get("fallback") {
        None => None,
        Some(value) => {
            let name = routes::nonblank(value, "fallback")
                .map_err(|problem| bad("fallback", problem.message))?;
            if !menu.contains_key(&name) {
                return Err(bad(
                    "fallback",
                    format!(
                        "fallback: {name:?} is no name of the menu, which holds {}",
                        menu.keys().cloned().collect::<Vec<_>>().join(", ")
                    ),
                ));
            }
            Some(name)
        }
    };
    let question = match fields.get("question") {
        None => None,
        Some(value) => Some(
            routes::nonblank(value, "question")
                .map_err(|problem| bad("question", problem.message))?,
        ),
    };
    let sees = match fields.get("sees") {
        None => Vec::new(),
        Some(value) => sees(state, value).map_err(|reason| bad("sees", reason))?,
    };
    let timeout_ms = match fields.get("timeoutMs") {
        None => None,
        Some(Lua_::Integer(ms)) if u64::try_from(*ms).is_ok_and(|ms| ms >= SHORTEST_MS) => {
            u64::try_from(*ms).ok()
        }
        Some(other) => {
            return Err(bad(
                "timeoutMs",
                format!(
                    "timeoutMs: expected an integer of at least {SHORTEST_MS} milliseconds, got {}",
                    shown(other)
                ),
            ));
        }
    };

    let decision = Decision {
        ask,
        menu,
        question,
        sees,
        fallback,
        timeout_ms,
    };
    let index = {
        let mut decisions = state.decisions.borrow_mut();
        decisions.push(Rc::new(decision));
        decisions.len() - 1
    };
    let proxy = lua.create_table()?;
    proxy.set_metatable(Some(state.kit.decision.clone()))?;
    state.kit.decisions.raw_set(proxy.clone(), index as i64)?;
    Ok(proxy)
}

/// A value for a refusal message: an integer as written, anything else by type.
fn shown(value: &Lua_) -> String {
    match value {
        Lua_::Integer(integer) => integer.to_string(),
        other => type_name(other).to_owned(),
    }
}

/// Whether `name` is a menu name: 1 to 64 lowercase ASCII letters, digits, `_`
/// or `-`, beginning with a letter.
fn is_menu_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name.as_bytes()[0].is_ascii_lowercase()
        && name.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'-'
        })
}

/// The checked menu, or the field and the reason of its first problem.
fn menu(state: &State, table: &Table) -> Result<BTreeMap<String, Entry>, (String, String)> {
    let mut given = BTreeMap::new();
    for pair in table.pairs::<Lua_, Lua_>() {
        let (key, value) = pair.map_err(|error| ("choose".to_owned(), error.to_string()))?;
        let name = match &key {
            Lua_::String(text) => text.to_str().map(|text| text.to_owned()).ok(),
            _ => None,
        };
        let Some(name) = name.filter(|name| is_menu_name(name)) else {
            return Err((
                "choose".to_owned(),
                format!(
                    "choose: the key {} is no menu name, which is 1 to 64 lowercase ASCII letters, \
                     digits, _ or -, beginning with a letter",
                    match &key {
                        Lua_::String(text) => format!("{:?}", text.to_string_lossy()),
                        other => type_name(other).to_owned(),
                    }
                ),
            ));
        };
        given.insert(name, value);
    }
    if !MENU.contains(&given.len()) {
        return Err((
            "choose".to_owned(),
            format!(
                "choose: a menu holds {} to {} entries, and this one holds {}",
                MENU.start(),
                MENU.end(),
                given.len()
            ),
        ));
    }
    let mut menu = BTreeMap::new();
    for (name, value) in given {
        let at = format!("choose.{name}");
        let Lua_::Table(entry) = &value else {
            return Err((
                at.clone(),
                format!(
                    "{at}: expected {{ route = …, when = … }}, got {}",
                    type_name(&value)
                ),
            ));
        };
        let mut route = None;
        let mut when = None;
        let mut members = BTreeMap::new();
        for pair in entry.pairs::<Lua_, Lua_>() {
            let (key, member) = pair.map_err(|error| (at.clone(), error.to_string()))?;
            let key = match &key {
                Lua_::String(text) => text.to_string_lossy(),
                other => {
                    return Err((
                        at.clone(),
                        format!("{at}: an entry holds the key {}", type_name(other)),
                    ));
                }
            };
            members.insert(key, member);
        }
        for (key, member) in &members {
            match key.as_str() {
                "route" => {
                    let Lua_::Table(table) = member else {
                        return Err((
                            format!("{at}.route"),
                            format!(
                                "{at}.route: expected a route table, got {}",
                                type_name(member)
                            ),
                        ));
                    };
                    let path = format!("{at}.route");
                    route = Some(
                        routes::route(&state.kit, table, &path, "host_request_invalid")
                            .map_err(|problem| (path.clone(), problem.message))?,
                    );
                }
                "when" => {
                    let path = format!("{at}.when");
                    when = Some(
                        routes::nonblank(member, &path)
                            .map_err(|problem| (path.clone(), problem.message))?,
                    );
                }
                unknown => {
                    return Err((
                        format!("{at}.{unknown}"),
                        routes::unknown_field(&format!("{at}."), unknown, &["route", "when"]),
                    ));
                }
            }
        }
        let (Some(route), Some(when)) = (route, when) else {
            return Err((
                at.clone(),
                format!(
                    "{at}: an entry holds both route and when, the description that the model reads"
                ),
            ));
        };
        menu.insert(name, Entry { route, when });
    }
    Ok(menu)
}

/// The checked `sees`: request fields that the model also reads.
fn sees(state: &State, value: &Lua_) -> Result<Vec<String>, String> {
    let json = convert::to_json(
        &state.kit,
        value,
        "sees",
        Place {
            empty: Some(Shape::Array),
            prompt: false,
        },
    )
    .map_err(|refused| refused.to_string())?;
    let Value::Array(items) = json else {
        return Err("sees: expected an array of request field names".to_owned());
    };
    let mut names = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let at = format!("sees[{}]", index + 1);
        let Some(name) = item.as_str().filter(|name| SEEN.contains(name)) else {
            return Err(format!(
                "{at}: expected one of {}, the request fields that a model can read",
                SEEN.join(", ")
            ));
        };
        if names.iter().any(|seen| seen == name) {
            return Err(format!("{at}: {name:?} is named twice"));
        }
        names.push(name.to_owned());
    }
    Ok(names)
}

/// The decision of a value, if it is one that this evaluation made.
pub fn of(state: &State, value: &Lua_) -> Option<Rc<Decision>> {
    let index = state.kit.decision(value)?;
    state.decisions.borrow().get(index).cloned()
}

/// What static inspection shows of `decision`: the deciding model, each menu
/// entry with its description and its route, `sees`, the question, the
/// fallback and `timeoutMs`. Each menu route carries its skill selection, or
/// the default of the configuration table, `defaults`
/// (`docs/specs/lua-configuration.md`, *Inspection of a Lua configuration*).
pub fn describe(decision: &Decision, defaults: &Map<String, Value>) -> Value {
    let menu: Vec<Value> = decision
        .menu
        .iter()
        .map(|(name, entry)| {
            json!({
                "name": name,
                "when": entry.when,
                "route": routes::with_skills(entry.route.clone(), defaults),
            })
        })
        .collect();
    json!({
        "ask": decision.ask,
        "menu": menu,
        "question": decision.question,
        "sees": decision.sees,
        "fallback": decision.fallback,
        "timeoutMs": decision.timeout_ms,
    })
}

/// The text that the deciding model reads on standard input, in the order of
/// the spec: the question, the menu, the fields that `sees` names, the format
/// of the answer, and the caller's task last.
pub fn text(decision: &Decision, request: &Value) -> String {
    let mut text = String::new();
    text.push_str(decision.question.as_deref().unwrap_or(DEFAULT_QUESTION));
    text.push_str("\n\nThe routes, each with when it fits:\n");
    for (name, entry) in &decision.menu {
        text.push_str(&format!("- {name}: {}\n", entry.when));
    }
    if !decision.sees.is_empty() {
        // serde_json writes no whitespace and keeps the members in the order of
        // their code points, Ravel's canonical form.
        let fields: Map<String, Value> = decision
            .sees
            .iter()
            .map(|name| {
                (
                    name.clone(),
                    request.get(name).cloned().unwrap_or(Value::Null),
                )
            })
            .collect();
        text.push_str("\nThe request fields, as one JSON object:\n");
        text.push_str(&Value::Object(fields).to_string());
        text.push('\n');
    }
    text.push_str(
        "\nAnswer with one JSON object and nothing else. It has exactly two members: \"choice\", \
         one route name from the list above, and \"reason\", one sentence.\n",
    );
    text.push_str("\nThe caller's task:\n");
    text.push_str(
        request
            .get("originalPrompt")
            .and_then(Value::as_str)
            .unwrap_or_default(),
    );
    text
}

/// The answer without the white space at both ends, and without one Markdown
/// code fence around the whole of it.
pub fn unfenced(stdout: &str) -> &str {
    let trimmed = stdout.trim();
    let Some(inner) = trimmed
        .strip_prefix("```")
        .and_then(|rest| rest.strip_suffix("```"))
    else {
        return trimmed;
    };
    // The opening fence can name a language, such as ```json, up to its line end.
    match inner.split_once('\n') {
        Some((info, body)) if !info.contains(['{', '"']) => body.trim(),
        _ => inner.trim(),
    }
}

/// The menu name that the answer chooses, or `None` when the answer is not one
/// JSON object with exactly `choice`, a menu name, and `reason`, a string.
pub fn chosen(decision: &Decision, stdout: &str) -> Option<String> {
    // A repeated choice is ambiguous even if the last value is in the menu.
    let answer = crate::strict_json::parse(unfenced(stdout).as_bytes()).ok()?;
    let names: Vec<Value> = decision.menu.keys().map(|name| json!(name)).collect();
    let schema = Schema::parse(
        &json!({
            "type": "object",
            "properties": { "choice": { "enum": names }, "reason": { "type": "string" } },
            "required": ["choice", "reason"],
            "additionalProperties": false,
        }),
        "schema",
    )
    .expect("the answer schema is in the subset");
    schema.check(&answer, "answer").ok()?;
    answer
        .get("choice")
        .and_then(Value::as_str)
        .map(str::to_owned)
}

/// The outcome of a finished harness run, from its result map.
pub fn settled(decision: &Decision, run: &Value) -> Outcome {
    let text = |field: &str| run.get(field).and_then(Value::as_str);
    match text("status") {
        Some("unavailable") => Outcome::Unavailable(
            run.pointer("/error/code")
                .and_then(Value::as_str)
                .unwrap_or("unavailable")
                .to_owned(),
        ),
        Some("timed_out") => Outcome::TimedOut,
        Some("exited") if run.get("exitCode") == Some(&json!(0)) => {
            match chosen(decision, text("stdout").unwrap_or_default()) {
                Some(name) => Outcome::Chosen(name),
                None => Outcome::InvalidAnswer,
            }
        }
        Some("exited") => Outcome::Failed(format!(
            "it exited with the status {}",
            run.get("exitCode")
                .map_or("unknown".to_owned(), Value::to_string)
        )),
        Some("signalled") => Outcome::Failed(format!(
            "it was ended by {}",
            text("signal").unwrap_or("a signal")
        )),
        Some("output_limit") => Outcome::Failed("it wrote more than the output bound".to_owned()),
        other => Outcome::Failed(format!(
            "it ended with the status {}",
            other.unwrap_or("unknown")
        )),
    }
}

/// Run `decision` for the kind of `request`, whose route value came from
/// `origin`. Return the selection document of the chosen or fallback route,
/// with its reason and its `decision` member.
pub fn run(
    lua: &Lua,
    state: &State,
    decision: &Decision,
    request: &Value,
    origin: &str,
) -> Result<Value, Box<ScriptFailure>> {
    let internal = |error: mlua::Error| {
        Box::new(ScriptFailure::new(
            "worker_failed",
            "selection",
            format!("the decision of {origin} could not run: {error}"),
        ))
    };
    let harness = decision.ask["harness"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let model = decision.ask["model"]
        .as_str()
        .unwrap_or_default()
        .to_owned();

    // Step 1: one read of what remains.
    let answer = host::ask(
        state,
        "remaining",
        &host::host_frame(lua, state, "remaining"),
    )
    .map_err(internal)?;
    let remaining = |field: &str| {
        answer
            .pointer(&format!("/value/{field}"))
            .and_then(Value::as_u64)
    };
    let (ms, runs) = (
        remaining("ms").unwrap_or(0),
        remaining("harnessRuns").unwrap_or(0),
    );

    let outcome = if runs == 0 {
        Outcome::NoBudget
    } else {
        // Step 2: the deadline of the run.
        let left = ms.saturating_sub(reserve_ms());
        let deadline = decision
            .timeout_ms
            .map_or(left, |timeout| timeout.min(left));
        if deadline < SHORTEST_MS {
            Outcome::NoTime
        } else {
            // Step 3: the run, in the headless form of the adapter.
            let adapter = host::adapter_of(lua, state, &harness).map_err(internal)?;
            let unsupported = |message: String, remedy: String| {
                let mut failure = ScriptFailure::new("route_unsupported", "selection", message)
                    .path(format!("{origin}.ask"));
                failure.remedy = Some(remedy);
                Box::new(failure)
            };
            if adapter.is_none() {
                return Err(unsupported(
                    format!(
                        "{origin}.ask: the deciding model names the harness entry {harness:?}, which \
                         the settings do not hold or which names no adapter"
                    ),
                    format!(
                        "add the harness entry {harness:?} with an adapter to settings.json, or route \
                         ask to an entry that has one"
                    ),
                ));
            }
            let mut frame = host::host_frame(lua, state, "decide");
            for key in ["harness", "model", "effort", "directories", "args"] {
                frame[key] = decision.ask[key].clone();
            }
            frame["stdin"] = Value::from(text(decision, request));
            frame["timeoutMs"] = Value::from(deadline);
            let result = host::send_run(state, &frame).map_err(internal)?;
            // Steps 4 to 6: the answer, checked against the menu.
            settled(decision, &result)
        }
    };

    let kind = request
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let (name, reason) = match (&outcome, &decision.fallback) {
        (Outcome::Chosen(name), _) => (
            name.clone(),
            format!("{origin}, chosen by the model {model} on {harness}: {name}"),
        ),
        (other, Some(fallback)) => (
            fallback.clone(),
            format!(
                "{origin}, the fallback {fallback} of the model {model} on {harness}, after the \
                 outcome {}",
                other.name()
            ),
        ),
        (other, None) => return Err(Box::new(failed(origin, &harness, &model, other))),
    };
    let mut route = decision.menu[&name].route.clone();
    if route.get("reason").is_none() {
        route["reason"] = json!(reason);
    }
    route["decision"] = json!({ "kind": kind, "outcome": outcome.name(), "choice": name });
    Ok(route)
}

/// The refusal of a decision without a fallback. Its remedy names the outcome
/// and the setting to change.
fn failed(origin: &str, harness: &str, model: &str, outcome: &Outcome) -> ScriptFailure {
    let detail = match outcome {
        Outcome::Unavailable(code) => format!(": the run did not start ({code})"),
        Outcome::Failed(how) => format!(": {how}"),
        _ => String::new(),
    };
    let message = format!(
        "{origin}: the model {model} on {harness} chose no menu entry, with the outcome {}{detail}, \
         and the decision has no fallback",
        outcome.name()
    );
    let reserve = reserve_ms() / 1_000;
    let change = match outcome {
        Outcome::NoBudget => {
            "raise budgets.harnessRuns in settings.json to at least 1, so that the decision can run its model"
                .to_owned()
        }
        Outcome::NoTime => format!(
            "raise the whole deadline (timeoutMs in settings.json, or --timeout-ms) so that more than \
             {} seconds remain, because a decision keeps {reserve} seconds back and runs for at least one",
            reserve + 1
        ),
        Outcome::Unavailable(_) => format!(
            "make the program of the harness entry {harness:?} available on PATH, or route ask to an \
             entry whose program runs"
        ),
        Outcome::TimedOut => format!(
            "raise timeoutMs of the decision, or the whole deadline, so that the model {model} can \
             answer in time, or ask a faster model"
        ),
        Outcome::Failed(_) => format!(
            "check that {harness:?} runs headless with the model {model}, for example its sign-in and \
             the args of ask"
        ),
        Outcome::InvalidAnswer => format!(
            "ask a model that follows the answer format, or make the question and the when of each \
             entry clearer, so that the model {model} answers with one menu name"
        ),
        Outcome::Chosen(_) => unreachable!("a chosen entry is no failure"),
    };
    let mut failure = ScriptFailure::new("decision_failed", "selection", message).path(origin);
    failure.remedy = Some(format!(
        "the outcome {} of the decision of {origin}: {change}; or give the decision a fallback",
        outcome.name()
    ));
    failure
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decision(sees: &[&str]) -> Decision {
        let entry = |when: &str| Entry {
            route: json!({ "status": "selected" }),
            when: when.to_owned(),
        };
        Decision {
            ask: json!({ "harness": "decider", "model": "small" }),
            menu: BTreeMap::from([
                ("quick".to_owned(), entry("A small change.")),
                ("deep".to_owned(), entry("Design work.")),
            ]),
            question: None,
            sees: sees.iter().map(|name| (*name).to_owned()).collect(),
            fallback: None,
            timeout_ms: None,
        }
    }

    #[test]
    fn the_text_holds_the_parts_in_order_and_the_task_last() {
        let request = json!({ "kind": "triage", "cwd": "/w", "originalPrompt": "fix it" });
        let text = text(&decision(&["kind", "taskId"]), &request);
        let at = |part: &str| {
            text.find(part)
                .unwrap_or_else(|| panic!("{part:?} in {text}"))
        };
        assert!(at(DEFAULT_QUESTION) < at("- deep: Design work."));
        // The menu is in the order of the names.
        assert!(at("- deep:") < at("- quick:"));
        assert!(at("- quick:") < at(r#"{"kind":"triage","taskId":null}"#));
        assert!(at(r#"{"kind""#) < at("\"choice\""));
        assert!(text.ends_with("The caller's task:\nfix it"), "{text}");
        assert!(!text.contains("/w"), "{text}");
        // Without sees, the text leaves out the request fields.
        assert!(!super::text(&decision(&[]), &request).contains("request fields"));
    }

    #[test]
    fn one_code_fence_around_the_whole_answer_is_removed() {
        let answer = r#"{"choice":"quick","reason":"small"}"#;
        for fenced in [
            answer.to_owned(),
            format!("  {answer}\n"),
            format!("```json\n{answer}\n```"),
            format!("```\n{answer}\n```\n"),
            format!("```{answer}```"),
        ] {
            assert_eq!(unfenced(&fenced), answer, "{fenced:?}");
            assert_eq!(chosen(&decision(&[]), &fenced).as_deref(), Some("quick"));
        }
        // Text around the fence is no answer.
        assert_eq!(
            chosen(&decision(&[]), &format!("Sure!\n```\n{answer}\n```")),
            None
        );
    }

    #[test]
    fn only_an_object_of_a_menu_name_and_a_reason_passes() {
        let decision = decision(&[]);
        for answer in [
            r#"{"choice":"other","reason":"x"}"#,
            r#"{"choice":"quick"}"#,
            r#"{"choice":"quick","reason":"x","extra":1}"#,
            r#"{"choice":"quick","reason":3}"#,
            r#"["quick"]"#,
            "quick",
            "",
        ] {
            assert_eq!(chosen(&decision, answer), None, "{answer}");
        }
    }

    #[test]
    fn each_run_status_has_its_outcome() {
        let decision = decision(&[]);
        let run = |value: Value| settled(&decision, &value);
        assert_eq!(
            run(
                json!({ "status": "exited", "exitCode": 0, "stdout": r#"{"choice":"deep","reason":"r"}"# })
            ),
            Outcome::Chosen("deep".to_owned())
        );
        assert_eq!(
            run(json!({ "status": "exited", "exitCode": 0, "stdout": "no" })),
            Outcome::InvalidAnswer
        );
        assert_eq!(
            run(json!({ "status": "exited", "exitCode": 2 })).name(),
            "failed"
        );
        assert_eq!(
            run(json!({ "status": "signalled", "signal": "SIGKILL" })).name(),
            "failed"
        );
        assert_eq!(run(json!({ "status": "output_limit" })).name(), "failed");
        assert_eq!(run(json!({ "status": "timed_out" })), Outcome::TimedOut);
        assert_eq!(
            run(json!({ "status": "unavailable", "error": { "code": "program_missing" } })),
            Outcome::Unavailable("program_missing".to_owned())
        );
    }

    #[test]
    fn a_failure_names_the_outcome_and_the_setting_and_nothing_the_model_wrote() {
        for (outcome, setting) in [
            (Outcome::NoBudget, "budgets.harnessRuns"),
            (Outcome::NoTime, "timeoutMs in settings.json"),
            (Outcome::Unavailable("program_missing".to_owned()), "PATH"),
            (Outcome::TimedOut, "timeoutMs of the decision"),
            (
                Outcome::Failed("it exited with the status 1".to_owned()),
                "headless",
            ),
            (Outcome::InvalidAnswer, "answer format"),
        ] {
            let failure = failed("kinds.triage", "decider", "small", &outcome);
            let remedy = failure.remedy.unwrap();
            assert!(remedy.contains(outcome.name()), "{remedy}");
            assert!(remedy.contains(setting), "{remedy}");
            assert!(remedy.contains("fallback"), "{remedy}");
            assert!(
                failure.message.contains(outcome.name()),
                "{}",
                failure.message
            );
            assert_eq!(failure.code, "decision_failed");
        }
    }

    #[test]
    fn the_reserve_is_the_kill_grace_and_one_second() {
        assert_eq!(reserve_ms(), 6_000);
    }

    #[test]
    fn a_menu_name_begins_with_a_letter() {
        for name in ["quick", "a", "deep-2", "x_y"] {
            assert!(is_menu_name(name), "{name}");
        }
        for name in ["", "2nd", "Quick", "-a", "a b", &"a".repeat(65)] {
            assert!(!is_menu_name(name), "{name}");
        }
    }
}
