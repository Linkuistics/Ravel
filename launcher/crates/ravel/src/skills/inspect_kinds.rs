//! The Kinds section of `ravel inspect-config`: what each route value of a
//! Lua configuration table is, and the refusal that a launch of the kind
//! would give (docs/specs/skill-discovery.md#ravel-inspect-config and
//! docs/specs/lua-configuration.md#inspection-of-a-lua-configuration).
//!
//! The Lua worker describes each route value without a call of a function of
//! the table. This module joins that description to the settings and to the
//! listing of the skills. It runs the judge of a launch on each route table,
//! and the checks of a skill selection before the capture. It captures
//! nothing, so a refusal that only the capture finds does not show here.
//!
//! The module builds the facts as JSON first, and the text section renders
//! those facts. The two outputs therefore hold the same facts.

use std::fmt::Write as _;

use serde_json::{Map, Value, json};

use super::catalog::{Catalog, Skill};
use super::delivery::{self, Blocked, Requested, Route};
use super::native::{self, Channel};
use crate::adapters::{self, Adapter};
use crate::limits::Limits;
use crate::lua_worker::{DEFAULT_QUESTION, SHORTEST_MS, reserve_ms};
use crate::refusal::Refusal;
use crate::selection::{self, Texts};
use crate::settings::Directory;

/// What the facts of each kind are read against.
pub struct Context<'a> {
    pub catalog: &'a Catalog,
    pub directory: &'a Directory,
    /// The configuration entry, as a refusal names it.
    pub source: &'a str,
    pub limits: &'a Limits,
}

/// The `kinds` member: each kind of the inspection document in the byte
/// order of its name, then `otherwise`. With `only`, the one kind that a
/// launch of that kind would route: its own entry, else `otherwise`, else
/// the refusal `kind_not_routed`.
pub fn facts(context: &Context<'_>, inspection: &Value, only: Option<&str>) -> Vec<Value> {
    let kinds = inspection["kinds"].as_array().cloned().unwrap_or_default();
    let otherwise = &inspection["otherwise"];
    let defaults = &inspection["skills"];
    let Some(kind) = only else {
        let mut all: Vec<Value> = kinds
            .iter()
            .map(|entry| {
                let kind = entry["kind"].as_str().unwrap_or_default();
                let from = format!("kinds.{kind}");
                let facts = value(context, kind, &from, &entry["value"], defaults);
                with_kind(Some(kind), &from, facts)
            })
            .collect();
        if !otherwise.is_null() {
            all.push(with_kind(
                None,
                "otherwise",
                value(context, "otherwise", "otherwise", otherwise, defaults),
            ));
        }
        return all;
    };
    let own = kinds.iter().find(|entry| entry["kind"] == kind);
    let fact = match (own, otherwise.is_null()) {
        (Some(entry), _) => {
            let from = format!("kinds.{kind}");
            let facts = value(context, kind, &from, &entry["value"], defaults);
            with_kind(Some(kind), &from, facts)
        }
        (None, false) => with_kind(
            Some(kind),
            "otherwise",
            value(context, kind, "otherwise", otherwise, defaults),
        ),
        (None, true) => json!({
            "kind": kind,
            "from": Value::Null,
            "form": "unrouted",
            "refusal": {
                "code": "kind_not_routed",
                "message": format!(
                    "the configuration table has no route for the kind {kind:?} and no otherwise"
                ),
            },
        }),
    };
    vec![fact]
}

fn with_kind(kind: Option<&str>, from: &str, facts: Map<String, Value>) -> Value {
    let mut entry = Map::new();
    entry.insert("kind".into(), json!(kind));
    entry.insert("from".into(), json!(from));
    entry.extend(facts);
    Value::Object(entry)
}

/// The facts of one route value, as the worker described it. `kind` is the
/// kind that a launch names, and `from` where its route value stands.
fn value(
    context: &Context<'_>,
    kind: &str,
    from: &str,
    value: &Value,
    defaults: &Value,
) -> Map<String, Value> {
    let mut facts = Map::new();
    let form = value["form"].as_str().unwrap_or_default();
    facts.insert("form".into(), json!(form));
    match form {
        "route" => facts.extend(route(context, kind, &value["route"])),
        "function" => {
            facts.insert("defined".into(), value["defined"].clone());
            let requested = requested(defaults);
            let (skills, limitations, refusal, support) =
                skills(context, &requested, Route::Computed);
            facts.insert("skills".into(), skills);
            facts.insert("limitations".into(), limitations);
            facts.insert("fullSkillSupport".into(), support);
            // The function can return its own fields, so the refusal of the
            // default is conditional.
            facts.insert("defaultRefusal".into(), refusal);
        }
        "decision" => facts.extend(decision(context, kind, from, &value["decision"])),
        "refusal" => {
            let refusal = &value["refusal"];
            for field in ["code", "message", "remedy"] {
                facts.insert(field.into(), refusal[field].clone());
            }
        }
        _ => {}
    }
    facts
}

/// The facts of one route table: the merged route, its skill selection with
/// the channel of each part, its limitations and the refusal that a launch
/// would give. The judge of a launch refuses first, so a route that it
/// refuses shows no check of its skills.
fn route(context: &Context<'_>, kind: &str, document: &Value) -> Map<String, Value> {
    let mut facts = Map::new();
    let judged = selection::judge(
        document,
        kind,
        context.source,
        context.directory,
        &Texts::SHOWN,
    );
    let mut shown = Map::new();
    if let Some(harness) = document["harness"].as_str() {
        let adapter = context
            .directory
            .harnesses
            .get(harness)
            .and_then(|entry| entry.adapter)
            .map(Adapter::name);
        shown.insert("harness".into(), json!(harness));
        shown.insert("adapter".into(), json!(adapter));
        for field in ["provider", "model", "effort", "directories", "args"] {
            shown.insert(field.into(), document[field].clone());
        }
    } else {
        shown.insert("program".into(), document["program"].clone());
        let args = match &judged {
            Ok(judged) => json!(judged.command.shown),
            Err(_) => document["args"].clone(),
        };
        shown.insert("args".into(), args);
        for field in ["provider", "model", "effort"] {
            shown.insert(field.into(), document[field].clone());
        }
    }
    shown.insert("reason".into(), document["reason"].clone());
    facts.insert("route".into(), Value::Object(shown));
    let requested = requested(&document["skills"]);
    match judged {
        Err(refusal) => {
            facts.insert(
                "skills".into(),
                requested_json(&requested, Value::Null, None),
            );
            facts.insert("limitations".into(), json!([]));
            facts.insert("fullSkillSupport".into(), Value::Null);
            facts.insert("refusal".into(), refusal_json(&refusal));
        }
        Ok(judged) => {
            let route = match (
                judged.form.get("harness").and_then(Value::as_str),
                judged.form.get("adapter").and_then(Value::as_str),
            ) {
                (Some(entry), Some(adapter)) => Route::Harness { entry, adapter },
                _ => Route::Command,
            };
            let (skills, limitations, refusal, support) = skills(context, &requested, route);
            facts.insert("skills".into(), skills);
            facts.insert("limitations".into(), limitations);
            facts.insert("fullSkillSupport".into(), support);
            facts.insert("refusal".into(), refusal);
        }
    }
    facts
}

/// The skill selection of a route, checked against the listing: the
/// selection, the codes of its limitations, the refusal or `null`, and the
/// line about full skill support or `null`. A route that a function
/// computes has no known channel, so it shows no channel and no limitation.
fn skills(
    context: &Context<'_>,
    requested: &Requested,
    route: Route<'_>,
) -> (Value, Value, Value, Value) {
    let channel = Channel::of(route);
    let nothing = |refusal: Value| {
        (
            requested_json(requested, Value::Null, None),
            json!([]),
            refusal,
            Value::Null,
        )
    };
    if requested.names_no_skill() {
        return nothing(Value::Null);
    }
    match delivery::check(context.catalog, requested, route) {
        Ok(None) => nothing(Value::Null),
        Ok(Some(selection)) => {
            let identifiers = |skills: &[&Skill]| -> Vec<String> {
                skills
                    .iter()
                    .map(|skill| skill.identifier.clone())
                    .collect()
            };
            let delivers = json!({
                "applied": identifiers(&selection.applied),
                "available": identifiers(&selection.available),
                "bareNames": selection.bare_names.iter().map(|(name, id)| json!({
                    "name": name,
                    "id": id,
                })).collect::<Vec<_>>(),
            });
            let applied: Vec<(&str, &super::form::Facts)> = selection
                .applied
                .iter()
                .map(|skill| (skill.identifier.as_str(), &skill.facts))
                .collect();
            let available: Vec<&super::form::Facts> = selection
                .available
                .iter()
                .map(|skill| &skill.facts)
                .collect();
            let shape = native::Shape::of(&applied, &available);
            let (limitations, support) = match channel {
                Some(channel) => (
                    json!(
                        native::gaps(channel, shape)
                            .iter()
                            .map(|gap| gap.code)
                            .collect::<Vec<_>>()
                    ),
                    native::full_support(channel, shape.handlers).unwrap_or(Value::Null),
                ),
                None => (json!([]), Value::Null),
            };
            (
                requested_json(requested, delivers, channel),
                limitations,
                Value::Null,
                support,
            )
        }
        Err(Blocked::Refused(refusal)) => {
            let support = if refusal.code == "skill_hook_unsupported" {
                json!({"given": false, "message": refusal.message, "condition": Value::Null})
            } else {
                Value::Null
            };
            let (skills, limitations, refusal, _) = nothing(refusal_json(&refusal));
            (skills, limitations, refusal, support)
        }
        Err(Blocked::Source(namespace)) => {
            nothing(namespace.refusal.as_ref().map_or(Value::Null, refusal_json))
        }
    }
}

/// The `skills` member of a route: the references as the route gives them,
/// and with a delivery the skills that it delivers and the channel of each
/// part, when the route is known.
fn requested_json(requested: &Requested, delivers: Value, channel: Option<Channel>) -> Value {
    let channels = match channel {
        Some(channel) if !delivers.is_null() => Value::Object(
            channel
                .parts()
                .iter()
                .map(|(part, channel)| ((*part).to_owned(), json!(channel)))
                .collect(),
        ),
        _ => Value::Null,
    };
    json!({
        "applied": requested.applied,
        "available": requested.available,
        "bareNames": requested.bare_names,
        "delivers": delivers,
        "channels": channels,
    })
}

fn requested(document: &Value) -> Requested {
    Requested::from_document(document).unwrap_or_default()
}

fn refusal_json(refusal: &Refusal) -> Value {
    json!({"code": refusal.code, "message": refusal.message})
}

/// The facts of a decision: the deciding model, the menu with the facts of
/// each route, `sees`, the fallback, `timeoutMs` and the cost of one harness
/// run. It warns about a budget of no harness run and about a deadline that
/// is under `timeoutMs` after the reserve. A launch refuses for certain when
/// no run can happen and no fallback exists, or when the deciding model has
/// no adapter that writes its route.
fn decision(context: &Context<'_>, kind: &str, from: &str, decision: &Value) -> Map<String, Value> {
    let mut facts = Map::new();
    let ask = &decision["ask"];
    let harness = ask["harness"].as_str().unwrap_or_default();
    let adapter = context
        .directory
        .harnesses
        .get(harness)
        .and_then(|entry| entry.adapter);
    let mut shown = Map::new();
    shown.insert("harness".into(), json!(harness));
    shown.insert("adapter".into(), json!(adapter.map(Adapter::name)));
    for field in ["provider", "model", "effort", "directories", "args"] {
        shown.insert(field.into(), ask[field].clone());
    }
    facts.insert("ask".into(), Value::Object(shown));
    let menu: Vec<Value> = decision["menu"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|entry| {
            let mut item = Map::new();
            item.insert("name".into(), entry["name"].clone());
            item.insert("when".into(), entry["when"].clone());
            // A launch gives a menu route without its own reason the reason
            // of the outcome, which only the run knows.
            let mut document = entry["route"].clone();
            if document["reason"].is_null() {
                document["reason"] = json!(format!(
                    "{from}, the menu entry {}, as the decision chooses it",
                    plain(&entry["name"])
                ));
            }
            item.extend(route(context, kind, &document));
            Value::Object(item)
        })
        .collect();
    let question = decision["question"].as_str().unwrap_or(DEFAULT_QUESTION);
    facts.insert("question".into(), json!(question));
    facts.insert("sees".into(), decision["sees"].clone());
    facts.insert("fallback".into(), decision["fallback"].clone());
    facts.insert("timeoutMs".into(), decision["timeoutMs"].clone());
    let budget = context.limits.budgets.harness_runs;
    facts.insert("cost".into(), json!({"harnessRuns": 1, "budget": budget}));

    let left = context.limits.selection.value.saturating_sub(reserve_ms());
    let mut warnings = Vec::new();
    if budget == 0 {
        warnings.push(json!({
            "code": "decision_no_budget",
            "message": "budgets.harnessRuns is 0, so the decision runs no harness and its \
                        outcome is no_budget",
        }));
    }
    if let Some(timeout) = decision["timeoutMs"].as_u64()
        && left < timeout
    {
        warnings.push(json!({
            "code": "decision_short_deadline",
            "message": format!(
                "the whole deadline leaves {left} ms after the reserve of {} ms, under timeoutMs \
                 {timeout}",
                reserve_ms()
            ),
        }));
    }
    facts.insert("warnings".into(), json!(warnings));

    let never_runs = budget == 0 || left < SHORTEST_MS;
    let refusal = if never_runs && decision["fallback"].is_null() {
        let outcome = if budget == 0 { "no_budget" } else { "no_time" };
        json!({
            "code": "decision_failed",
            "message": format!(
                "the decision can never run its harness, so its outcome is {outcome}, and it has \
                 no fallback"
            ),
        })
    } else if never_runs {
        Value::Null
    } else {
        ask_refusal(ask, harness, adapter)
    };
    facts.insert("menu".into(), json!(menu));
    facts.insert("refusal".into(), refusal);
    facts
}

/// The refusal `route_unsupported` of a deciding model that a launch cannot
/// run: its harness entry has no adapter, or the adapter cannot write its
/// route in the headless form.
fn ask_refusal(ask: &Value, harness: &str, adapter: Option<Adapter>) -> Value {
    let Some(adapter) = adapter else {
        return json!({
            "code": "route_unsupported",
            "message": format!(
                "the deciding model names the harness entry {harness:?}, which the settings do \
                 not hold or which names no adapter"
            ),
        });
    };
    let strings = |field: &str| -> Vec<String> {
        ask[field]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| item.as_str().map(str::to_owned))
            .collect()
    };
    let (directories, args) = (strings("directories"), strings("args"));
    let route = adapters::Route {
        model: ask["model"].as_str().unwrap_or_default(),
        effort: ask["effort"].as_str(),
        directories: &directories,
        delivery: &[],
        args: &args,
    };
    match adapters::headless(adapter, &route) {
        Ok(_) => Value::Null,
        Err(refused) => json!({"code": "route_unsupported", "message": refused.message}),
    }
}

/// The skill references that the shown kinds name, for `--kind`.
pub fn references(kinds: &[Value]) -> Vec<String> {
    let mut found = Vec::new();
    let mut add = |skills: &Value| {
        for field in ["applied", "available"] {
            for reference in skills[field].as_array().into_iter().flatten() {
                if let Some(reference) = reference.as_str() {
                    found.push(reference.to_owned());
                }
            }
        }
    };
    for kind in kinds {
        add(&kind["skills"]);
        for entry in kind["menu"].as_array().into_iter().flatten() {
            add(&entry["skills"]);
        }
    }
    found
}

/// The Kinds section of the text report.
pub fn text(kinds: &[Value]) -> String {
    let mut text = String::from("\nKinds\n");
    if kinds.is_empty() {
        text.push_str("  none\n");
    }
    for kind in kinds {
        match (kind["kind"].as_str(), kind["from"].as_str()) {
            (Some(name), Some(from)) if from == format!("kinds.{name}") => {
                let _ = writeln!(text, "  {name}");
            }
            (Some(name), Some(from)) => {
                let _ = writeln!(text, "  {name} (from {from})");
            }
            (Some(name), None) => {
                let _ = writeln!(text, "  {name}");
            }
            (None, _) => text.push_str("  otherwise\n"),
        }
        kind_text(&mut text, kind, "    ");
    }
    text
}

fn kind_text(text: &mut String, kind: &Value, indent: &str) {
    match kind["form"].as_str().unwrap_or_default() {
        "route" => route_text(text, kind, indent, "refuses as"),
        "function" => {
            let _ = writeln!(
                text,
                "{indent}route: computed by the function at {}",
                plain(&kind["defined"])
            );
            skills_text(
                text,
                &kind["skills"],
                &kind["limitations"],
                indent,
                " (the default of the configuration table, unless the function returns its own \
                 fields)",
            );
            if let Some(code) = kind["defaultRefusal"]["code"].as_str() {
                let _ = writeln!(
                    text,
                    "{indent}the default refuses as {code}, unless the function returns its own \
                     fields: {}",
                    plain(&kind["defaultRefusal"]["message"])
                );
            }
        }
        "decision" => decision_text(text, kind, indent),
        "refusal" => {
            let _ = writeln!(
                text,
                "{indent}route: the refusal {}: {}",
                plain(&kind["code"]),
                plain(&kind["message"])
            );
            let _ = writeln!(text, "{indent}remedy: {}", plain(&kind["remedy"]));
            let _ = writeln!(text, "{indent}refuses as config_refused");
        }
        "unrouted" => {
            let _ = writeln!(
                text,
                "{indent}refuses as kind_not_routed: {}",
                plain(&kind["refusal"]["message"])
            );
        }
        _ => {}
    }
}

/// A route table, with its skill selection and its refusal. `refuses` is how
/// the refusal line begins.
fn route_text(text: &mut String, facts: &Value, indent: &str, refuses: &str) {
    let route = &facts["route"];
    if let Some(harness) = route["harness"].as_str() {
        let adapter = route["adapter"]
            .as_str()
            .map_or_else(|| "no adapter".to_owned(), |name| format!("adapter {name}"));
        let _ = writeln!(text, "{indent}harness entry: {harness} ({adapter})");
    } else {
        let _ = writeln!(text, "{indent}program: {}", plain(&route["program"]));
    }
    let _ = writeln!(text, "{indent}provider: {}", plain(&route["provider"]));
    let _ = writeln!(text, "{indent}model: {}", plain(&route["model"]));
    match route["effort"].as_str() {
        Some(effort) => {
            let _ = writeln!(text, "{indent}effort: {effort}");
        }
        None => {
            let _ = writeln!(text, "{indent}effort: none");
        }
    }
    if let Some(directories) = route["directories"].as_array()
        && !directories.is_empty()
    {
        let _ = writeln!(text, "{indent}directories: {}", joined(directories));
    }
    if let Some(args) = route["args"].as_array()
        && !args.is_empty()
    {
        let _ = writeln!(text, "{indent}args: {}", joined(args));
    }
    let _ = writeln!(text, "{indent}reason: {}", plain(&route["reason"]));
    skills_text(text, &facts["skills"], &facts["limitations"], indent, "");
    support_text(text, &facts["fullSkillSupport"], indent);
    if let Some(code) = facts["refusal"]["code"].as_str() {
        let _ = writeln!(
            text,
            "{indent}{refuses} {code}: {}",
            plain(&facts["refusal"]["message"])
        );
    }
}

/// The line about full skill support, for a route whose applied skills
/// declare a hook (docs/specs/skill-discovery.md#full-skill-support).
fn support_text(text: &mut String, support: &Value, indent: &str) {
    if support.is_null() {
        return;
    }
    if support["given"] == true {
        let _ = writeln!(
            text,
            "{indent}full skill support: yes, because {}, on the condition that {}",
            plain(&support["message"]),
            plain(&support["condition"])
        );
    } else {
        let _ = writeln!(
            text,
            "{indent}full skill support: no, because {}",
            plain(&support["message"])
        );
    }
}

fn skills_text(text: &mut String, skills: &Value, limitations: &Value, indent: &str, mark: &str) {
    let list = |field: &str| -> String {
        let items = skills[field].as_array().cloned().unwrap_or_default();
        if items.is_empty() {
            "none".to_owned()
        } else {
            joined(&items)
        }
    };
    let delivers = &skills["delivers"];
    let channel = |field: &str| -> String {
        skills["channels"][field]
            .as_str()
            .map_or_else(String::new, |channel| format!(", through the {channel}"))
    };
    let _ = writeln!(text, "{indent}applied: {}{mark}", list("applied"));
    if let Some(applied) = delivers["applied"].as_array()
        && !applied.is_empty()
    {
        let _ = writeln!(
            text,
            "{indent}  delivers {}{}",
            joined(applied),
            channel("applied")
        );
    }
    let _ = writeln!(text, "{indent}available: {}{mark}", list("available"));
    if let Some(available) = delivers["available"].as_array()
        && !available.is_empty()
    {
        let _ = writeln!(
            text,
            "{indent}  delivers {}{}",
            joined(available),
            channel("available")
        );
    }
    let _ = writeln!(text, "{indent}bare names: {}{mark}", list("bareNames"));
    if let Some(map) = delivers["bareNames"].as_array()
        && !map.is_empty()
    {
        let pairs: Vec<String> = map
            .iter()
            .map(|pair| format!("{} -> {}", plain(&pair["name"]), plain(&pair["id"])))
            .collect();
        let _ = writeln!(
            text,
            "{indent}  maps {}{}",
            pairs.join(", "),
            channel("bareNames")
        );
    }
    if let Some(limitations) = limitations.as_array()
        && !limitations.is_empty()
    {
        let _ = writeln!(text, "{indent}limitations: {}", joined(limitations));
    }
}

fn decision_text(text: &mut String, facts: &Value, indent: &str) {
    let ask = &facts["ask"];
    let adapter = ask["adapter"]
        .as_str()
        .map_or_else(|| "no adapter".to_owned(), |name| format!("adapter {name}"));
    let _ = writeln!(
        text,
        "{indent}route: a decision by the model {} on the harness entry {} ({adapter}), \
         provider {}",
        plain(&ask["model"]),
        plain(&ask["harness"]),
        plain(&ask["provider"])
    );
    let _ = writeln!(text, "{indent}question: {}", plain(&facts["question"]));
    let sees = facts["sees"].as_array().cloned().unwrap_or_default();
    let _ = writeln!(
        text,
        "{indent}sees: {}",
        if sees.is_empty() {
            "none".to_owned()
        } else {
            joined(&sees)
        }
    );
    match facts["fallback"].as_str() {
        Some(fallback) => {
            let _ = writeln!(text, "{indent}fallback: {fallback}");
        }
        None => {
            let _ = writeln!(text, "{indent}fallback: none: refuses");
        }
    }
    match facts["timeoutMs"].as_u64() {
        Some(timeout) => {
            let _ = writeln!(text, "{indent}timeoutMs: {timeout}");
        }
        None => {
            let _ = writeln!(
                text,
                "{indent}timeoutMs: none: the time that remains, less the reserve"
            );
        }
    }
    let _ = writeln!(
        text,
        "{indent}cost: one harness run of budgets.harnessRuns {}",
        facts["cost"]["budget"]
    );
    for warning in facts["warnings"].as_array().into_iter().flatten() {
        let _ = writeln!(
            text,
            "{indent}warning {}: {}",
            plain(&warning["code"]),
            plain(&warning["message"])
        );
    }
    if let Some(code) = facts["refusal"]["code"].as_str() {
        let _ = writeln!(
            text,
            "{indent}refuses as {code}: {}",
            plain(&facts["refusal"]["message"])
        );
    }
    let _ = writeln!(text, "{indent}menu:");
    let inner = format!("{indent}    ");
    for entry in facts["menu"].as_array().into_iter().flatten() {
        let _ = writeln!(
            text,
            "{indent}  {}: {}",
            plain(&entry["name"]),
            plain(&entry["when"])
        );
        route_text(text, entry, &inner, "if chosen, refuses as");
    }
}

/// A JSON string as its text, and any other value as JSON.
fn plain(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

fn joined(items: &[Value]) -> String {
    items.iter().map(plain).collect::<Vec<_>>().join(", ")
}
