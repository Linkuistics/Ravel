//! The checks of the configuration table and of route tables
//! (`docs/specs/lua-configuration.md`, *The configuration table*, *Route
//! tables*, *Base routes* and *Misspelt and invalid fields*).
//!
//! Every table that Ravel checks is read field by field in the order of the
//! field names, so the first refusal is the same on every run. An unknown field
//! refuses with its path, and names a known field one or two edits away.

use std::collections::{BTreeMap, HashSet};

use mlua::{Table, Value as Lua_};
use serde_json::{Value, json};

use super::convert::{self, Kit, Place, Shape, type_name};
use super::{BASE_DEPTH, FUNCTION_DEPTH};
use crate::config_worker::ScriptFailure;

/// The fields of the configuration table.
const CONFIG_FIELDS: [&str; 5] = ["contract", "kinds", "load_context", "otherwise", "version"];
/// The contract this Ravel reads.
pub const CONTRACT: i64 = 1;
/// The fields of a harness route.
const HARNESS_FIELDS: [&str; 7] = [
    "args",
    "directories",
    "effort",
    "harness",
    "model",
    "provider",
    "reason",
];
/// The fields of a command route.
const COMMAND_FIELDS: [&str; 6] = ["args", "effort", "model", "program", "provider", "reason"];

/// A failure of a check, before the stage and the file are known.
#[derive(Debug)]
pub struct Problem {
    pub code: &'static str,
    pub message: String,
}

impl Problem {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Problem {
            code,
            message: message.into(),
        }
    }

    pub fn failure(self, stage: &str) -> ScriptFailure {
        ScriptFailure::new(self.code, stage, self.message)
    }
}

/// The configuration table, checked.
pub struct Config {
    pub version: String,
    pub kinds: Table,
    pub otherwise: Option<Lua_>,
    pub load_context: Option<mlua::Function>,
}

/// Check the value the entry returned, and every fixed route value in it.
pub fn config(kit: &Kit, value: &Lua_) -> Result<Config, Problem> {
    let invalid = |message: String| Problem::new("config_invalid", message);
    let Lua_::Table(table) = value else {
        return Err(invalid(format!(
            "the entry must return the configuration table, and it returned {}",
            type_name(value)
        )));
    };
    let fields = string_fields(table, "the configuration table", "")?;
    let mut contract = None;
    let mut version = None;
    let mut kinds = None;
    let mut otherwise = None;
    let mut load_context = None;
    for (name, field) in &fields {
        match name.as_str() {
            "contract" => {
                if !matches!(field, Lua_::Integer(CONTRACT)) {
                    return Err(Problem::new(
                        "unsupported_version",
                        format!(
                            "contract: the configuration table declares the contract {}, and this \
                             Ravel reads only the contract {CONTRACT}",
                            shown(field)
                        ),
                    ));
                }
                contract = Some(());
            }
            "version" => version = Some(nonblank(field, "version")?),
            "kinds" => match field {
                Lua_::Table(kinds_table) => kinds = Some(kinds_table.clone()),
                other => {
                    return Err(invalid(format!(
                        "kinds: expected a table, got {}",
                        type_name(other)
                    )));
                }
            },
            "otherwise" => otherwise = Some(field.clone()),
            "load_context" => match field {
                Lua_::Function(function) => load_context = Some(function.clone()),
                other => {
                    return Err(invalid(format!(
                        "load_context: expected a function, got {}",
                        type_name(other)
                    )));
                }
            },
            unknown => return Err(invalid(unknown_field("", unknown, &CONFIG_FIELDS))),
        }
    }
    for (present, name) in [
        (contract.is_some(), "contract"),
        (kinds.is_some(), "kinds"),
        (version.is_some(), "version"),
    ] {
        if !present {
            return Err(invalid(format!(
                "{name}: the configuration table has no {name}, which is required"
            )));
        }
    }
    let kinds = kinds.expect("checked above");
    // Every fixed route value is checked now, whatever kind the caller asks for.
    for (kind, route) in string_fields(&kinds, "kinds", "kinds.")? {
        if kind.is_empty() {
            return Err(invalid("kinds: a kind is an empty string".to_owned()));
        }
        fixed(kit, &route, &format!("kinds.{kind}"))?;
    }
    if let Some(route) = &otherwise {
        fixed(kit, route, "otherwise")?;
    }
    Ok(Config {
        version: version.expect("checked above"),
        kinds,
        otherwise,
        load_context,
    })
}

/// Check a route value that the configuration table holds directly. A
/// decision was checked when `ravel.decide` made it, and its snapshot cannot
/// change, so a decision of this evaluation passes as it is.
fn fixed(kit: &Kit, value: &Lua_, path: &str) -> Result<(), Problem> {
    match value {
        Lua_::Function(_) => Ok(()),
        Lua_::Table(_) if kit.is_refusal(value) => Ok(()),
        Lua_::Table(_) if kit.decision(value).is_some() => Ok(()),
        Lua_::Table(table) => route(kit, table, path, "config_invalid").map(drop),
        other => Err(Problem::new(
            "config_invalid",
            format!(
                "{path}: expected a route value (a route table, a function, a decision or a \
                 refusal), got {}",
                type_name(other)
            ),
        )),
    }
}

/// The string-keyed fields of `table`, in the order of their names. Any other
/// key refuses as `config_invalid`.
fn string_fields(
    table: &Table,
    what: &str,
    prefix: &str,
) -> Result<BTreeMap<String, Lua_>, Problem> {
    let mut fields = BTreeMap::new();
    for pair in table.pairs::<Lua_, Lua_>() {
        let (key, value) =
            pair.map_err(|error| Problem::new("config_invalid", error.to_string()))?;
        match key {
            Lua_::String(text) => {
                let text = text.to_str().map_err(|_| {
                    Problem::new(
                        "config_invalid",
                        format!("{prefix}: a key of {what} is not UTF-8"),
                    )
                })?;
                fields.insert(text.to_owned(), value);
            }
            other => {
                return Err(Problem::new(
                    "config_invalid",
                    format!(
                        "{}: {what} holds the key {}, and only string keys are allowed",
                        prefix.trim_end_matches('.'),
                        shown(&other)
                    ),
                ));
            }
        }
    }
    Ok(fields)
}

/// The refusal of an unknown field `name` at `prefix`, naming a known field one
/// or two edits away.
pub(super) fn unknown_field(prefix: &str, name: &str, known: &[&str]) -> String {
    let near = known
        .iter()
        .map(|candidate| (distance(name, candidate), *candidate))
        .filter(|(edits, _)| *edits <= 2)
        .min();
    let hint = near.map_or_else(String::new, |(_, candidate)| {
        format!(" (did you mean \"{candidate}\"?)")
    });
    format!("{prefix}{name}: unknown field \"{name}\"{hint}")
}

/// The Levenshtein distance between two field names.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let substitution = previous + usize::from(ca != *cb);
            previous = row[j + 1];
            row[j + 1] = substitution.min(row[j] + 1).min(row[j + 1] + 1);
        }
    }
    row[b.len()]
}

/// A value for a refusal message: a scalar as written, anything else by type.
fn shown(value: &Lua_) -> String {
    match value {
        Lua_::Integer(integer) => integer.to_string(),
        Lua_::Number(float) => format!("{float:?}"),
        Lua_::String(text) => format!("{:?}", text.to_string_lossy()),
        Lua_::Boolean(flag) => flag.to_string(),
        other => type_name(other).to_owned(),
    }
}

pub(super) fn nonblank(value: &Lua_, path: &str) -> Result<String, Problem> {
    match value {
        Lua_::String(text) => {
            let text = text.to_str().map_err(|_| {
                Problem::new("config_invalid", format!("{path}: the string is not UTF-8"))
            })?;
            if text.trim().is_empty() {
                return Err(Problem::new(
                    "config_invalid",
                    format!("{path}: must not be blank"),
                ));
            }
            if let Some(offset) = text.find('\0') {
                return Err(Problem::new(
                    "config_invalid",
                    format!("{path}: holds a NUL character at byte {offset}"),
                ));
            }
            Ok(text.to_owned())
        }
        other => Err(Problem::new(
            "config_invalid",
            format!("{path}: expected a string, got {}", type_name(other)),
        )),
    }
}

/// Merge the base routes of `table`, then check the result as one route table,
/// and return its selection document without `reason`. `code` is the code of a
/// field problem: `config_invalid` for a fixed route, `selection_malformed` for
/// a route that a function returned.
pub fn route(kit: &Kit, table: &Table, path: &str, code: &'static str) -> Result<Value, Problem> {
    let mut open = HashSet::new();
    let fields = merge(table, path, 0, &mut open)?;
    check(kit, &fields, path, code)
}

/// The fields of `table` after its bases, each with the base it came from.
fn merge(
    table: &Table,
    path: &str,
    depth: usize,
    open: &mut HashSet<usize>,
) -> Result<BTreeMap<String, Lua_>, Problem> {
    let conflict = |message: String| Problem::new("route_conflict", message);
    if depth > BASE_DEPTH {
        return Err(conflict(format!(
            "{path}: the base routes nest deeper than {BASE_DEPTH} levels"
        )));
    }
    let pointer = table.to_pointer() as usize;
    if !open.insert(pointer) {
        return Err(conflict(format!("{path}: a base route contains itself")));
    }
    let mut own = BTreeMap::new();
    let mut bases = BTreeMap::new();
    for pair in table.pairs::<Lua_, Lua_>() {
        let (key, value) =
            pair.map_err(|error| Problem::new("config_invalid", error.to_string()))?;
        match key {
            Lua_::String(text) => {
                let text = text.to_str().map_err(|_| {
                    Problem::new(
                        "config_invalid",
                        format!("{path}: a field name is not UTF-8"),
                    )
                })?;
                own.insert(text.to_owned(), value);
            }
            Lua_::Integer(index) => {
                bases.insert(index, value);
            }
            other => {
                return Err(Problem::new(
                    "config_invalid",
                    format!("{path}: a route table holds the key {}", shown(&other)),
                ));
            }
        }
    }
    let mut merged: BTreeMap<String, Lua_> = BTreeMap::new();
    let mut origin: BTreeMap<String, String> = BTreeMap::new();
    for (expected, (index, base)) in (1i64..).zip(&bases) {
        let at = format!("{path}[{index}]");
        if *index != expected {
            return Err(Problem::new(
                "config_invalid",
                format!(
                    "{path}: the base routes must run from 1 without a hole, but base {expected} is missing"
                ),
            ));
        }
        let Lua_::Table(base) = base else {
            return Err(Problem::new(
                "config_invalid",
                format!(
                    "{at}: a base route is a route table, got {}",
                    type_name(base)
                ),
            ));
        };
        for (name, value) in merge(base, &at, depth + 1, open)? {
            if let Some(first) = origin.get(&name) {
                return Err(conflict(format!(
                    "{path}: the bases {first} and {at} both set the field \"{name}\", and no order \
                     settles which one applies; set \"{name}\" in the route itself, or remove it from \
                     one base"
                )));
            }
            origin.insert(name.clone(), at.clone());
            merged.insert(name, value);
        }
    }
    open.remove(&pointer);
    // A field that the route writes itself replaces the field of its bases.
    merged.extend(own);
    Ok(merged)
}

/// Check merged route fields as one route table.
fn check(
    kit: &Kit,
    fields: &BTreeMap<String, Lua_>,
    path: &str,
    code: &'static str,
) -> Result<Value, Problem> {
    let problem = |message: String| Problem::new(code, message);
    let harness = fields.contains_key("harness");
    let program = fields.contains_key("program");
    let known: &[&str] = match (harness, program) {
        (true, false) => &HARNESS_FIELDS,
        (false, true) => &COMMAND_FIELDS,
        (true, true) => {
            return Err(problem(format!(
                "{path}: a route holds exactly one of harness and program, and this one holds both"
            )));
        }
        (false, false) => {
            // An unknown field is the likelier mistake, such as a misspelt harness.
            let all: Vec<&str> = HARNESS_FIELDS
                .iter()
                .chain(&COMMAND_FIELDS)
                .copied()
                .collect();
            if let Some(name) = fields.keys().find(|name| !all.contains(&name.as_str())) {
                return Err(problem(unknown_field(&format!("{path}."), name, &all)));
            }
            return Err(problem(format!(
                "{path}: a route holds exactly one of harness and program, and this one holds neither"
            )));
        }
    };
    let mut selection = serde_json::Map::new();
    selection.insert("status".into(), json!("selected"));
    for (name, value) in fields {
        let at = format!("{path}.{name}");
        let checked = match name.as_str() {
            "harness" | "program" | "provider" | "model" | "effort" | "reason" => {
                json!(nonblank(value, &at).map_err(|found| problem(found.message))?)
            }
            "directories" => {
                let json = array(kit, value, &at, false).map_err(|found| problem(found.message))?;
                for (index, directory) in json.iter().enumerate() {
                    let text = directory.as_str().unwrap_or_default();
                    if !text.starts_with('/') {
                        return Err(problem(format!(
                            "{at}[{}]: a directory is an absolute path, and {text:?} is not",
                            index + 1
                        )));
                    }
                }
                Value::Array(json)
            }
            "args" => Value::Array(
                array(kit, value, &at, program).map_err(|found| problem(found.message))?,
            ),
            unknown => return Err(problem(unknown_field(&format!("{path}."), unknown, known))),
        };
        selection.insert(name.clone(), checked);
    }
    let required: &[&str] = if harness {
        &["harness", "provider", "model"]
    } else {
        &["program", "args", "provider", "model", "effort"]
    };
    for name in required {
        if !selection.contains_key(*name) {
            return Err(problem(format!(
                "{path}.{name}: the route has no {name}, which a {} route requires",
                if harness { "harness" } else { "command" }
            )));
        }
    }
    if harness {
        selection.entry("effort").or_insert(Value::Null);
        selection.entry("directories").or_insert(json!([]));
        selection.entry("args").or_insert(json!([]));
    }
    Ok(Value::Object(selection))
}

/// An array of strings at `path`. With `prompt`, an element can also be
/// `ravel.prompt` or a joined argument, as in the `args` of a command route.
/// An argument can be empty, and no element holds a NUL.
fn array(kit: &Kit, value: &Lua_, path: &str, prompt: bool) -> Result<Vec<Value>, Problem> {
    let invalid = |message: String| Problem::new("config_invalid", message);
    if !matches!(value, Lua_::Table(_)) || kit.is_prompt(value) || kit.is_joined(value) {
        return Err(invalid(format!(
            "{path}: expected an array, got {}",
            type_name(value)
        )));
    }
    let place = Place {
        empty: Some(Shape::Array),
        prompt,
    };
    let json = convert::to_json(kit, value, path, place)
        .map_err(|refused| invalid(refused.to_string()))?;
    let Value::Array(items) = json else {
        return Err(invalid(format!(
            "{path}: expected an array, got a table with string keys"
        )));
    };
    for (index, item) in items.iter().enumerate() {
        let at = format!("{path}[{}]", index + 1);
        match item {
            Value::String(text) => {
                if let Some(offset) = text.find('\0') {
                    return Err(invalid(format!(
                        "{at}: holds a NUL character at byte {offset}"
                    )));
                }
            }
            Value::Object(_) if prompt => {}
            other => {
                return Err(invalid(format!(
                    "{at}: expected a string, got {}",
                    json_type(other)
                )));
            }
        }
    }
    Ok(items)
}

fn json_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "ravel.null",
        Value::Bool(_) => "a boolean",
        Value::Number(number) if number.is_i64() || number.is_u64() => "an integer",
        Value::Number(_) => "a float",
        Value::String(_) => "a string",
        Value::Array(_) => "a table",
        Value::Object(_) => "a table",
    }
}

/// The refused selection document of a refusal value.
pub fn refused(kit: &Kit, refusal: &Table) -> Value {
    let field = |name: &str| refusal.raw_get::<String>(name).unwrap_or_default();
    let _ = kit;
    json!({
        "status": "refused",
        "code": field("code"),
        "message": field("message"),
        "remedy": field("remedy"),
    })
}

/// The depth of a function chain, as a refusal states it.
pub fn too_deep(path: &str) -> Problem {
    Problem::new(
        "selection_malformed",
        format!(
            "{path}: the route value is a chain of more than {FUNCTION_DEPTH} functions, each \
             returning another"
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_misspelt_field_names_the_field_one_or_two_edits_away() {
        assert_eq!(
            unknown_field("kinds.review.", "efort", &HARNESS_FIELDS),
            "kinds.review.efort: unknown field \"efort\" (did you mean \"effort\"?)"
        );
        assert_eq!(
            unknown_field("", "flavour", &CONFIG_FIELDS),
            "flavour: unknown field \"flavour\""
        );
        assert_eq!(distance("kinds", "kind"), 1);
        assert_eq!(distance("version", "versoin"), 2);
    }
}
