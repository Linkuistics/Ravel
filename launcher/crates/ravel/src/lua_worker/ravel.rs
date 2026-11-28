//! The `ravel` table (`docs/specs/lua-configuration.md`, *The ravel table*):
//! the host capabilities of the shared specification and the helpers of the Lua
//! contract.
//!
//! A host function sends one `host` frame through [`link`](super::link) and
//! reads the reply. A data failure raises a table with `code`, `message` and,
//! where it applies, `name`, which `pcall` catches. A malformed argument ends
//! the evaluation as `host_request_invalid`, which no script can catch.

use std::rc::Rc;

use mlua::{Function, Lua, MultiValue, Table, Value as Lua_};
use serde_json::{Value, json};

use super::convert::{self, Kit, Place, Shape, type_name};
use super::engine::State;
use super::link;
use crate::adapters::{self, Adapter};
use crate::config_worker::{Phase, ScriptFailure, data};
use crate::schema::Schema;

/// The documented fields of each record.
pub const READ_TEXT_FIELDS: &[&str] = &["text", "source"];
pub const READ_JSON_FIELDS: &[&str] = &["value", "source"];
pub const RUN_FIELDS: &[&str] = &[
    "status",
    "exitCode",
    "signal",
    "stdout",
    "stderr",
    "result",
    "elapsedMs",
    "error",
];
pub const HARNESS_FIELDS: &[&str] = &[
    "name",
    "program",
    "available",
    "resolved",
    "reason",
    "capabilities",
    "adapter",
];
pub const REMAINING_FIELDS: &[&str] = &["ms", "harnessRuns", "sources"];

/// Install `ravel` in the globals.
pub fn install(lua: &Lua, state: &Rc<State>) -> mlua::Result<()> {
    let ravel = lua.create_table()?;
    let kit = &state.kit;
    ravel.raw_set("null", kit.null.clone())?;
    ravel.raw_set("prompt", kit.prompt.clone())?;
    ravel.raw_set("original_prompt", kit.original_prompt.clone())?;
    ravel.raw_set("preamble", kit.preamble.clone())?;
    // Raising a data failure: a host function returns `false` and the error
    // table, and this wrapper raises it as the error value, so `pcall` catches
    // the table itself.
    let raising: Function = lua
        .load(
            r#"local raw, error, select = ...
return function(...)
  local results = table.pack(raw(...))
  if results[1] then return table.unpack(results, 2, results.n) end
  error(results[2], 2)
end"#,
        )
        .set_name("=ravel")
        .set_mode(mlua::chunk::ChunkMode::Text)
        .into_function()?;
    let error_function: Function = lua.globals().raw_get("error")?;
    let wrap = |function: Function| -> mlua::Result<Function> {
        raising.call((function, error_function.clone(), Lua_::Nil))
    };

    for (name, fields) in [
        ("read_text", READ_TEXT_FIELDS),
        ("read_json", READ_JSON_FIELDS),
    ] {
        let state = Rc::clone(state);
        let raw = lua
            .create_function(move |lua, args: MultiValue| read(lua, &state, name, fields, args))?;
        ravel.raw_set(name, wrap(raw)?)?;
    }
    {
        let state = Rc::clone(state);
        let raw = lua.create_function(move |lua, args: MultiValue| {
            let text = string_arg(lua, &state, "json_parse", "text", args.front())?;
            match serde_json::from_str::<Value>(&text) {
                Err(error) => failure(lua, "json_invalid", format!("not JSON: {error}"), None),
                Ok(value) => match crate::config_worker::depth::check_depth(&value, "value") {
                    Err(refused) => {
                        failure(lua, "json_invalid", format!("not usable: {refused}"), None)
                    }
                    Ok(()) => ok(lua, convert::from_json(lua, &state.kit, &value)?),
                },
            }
        })?;
        ravel.raw_set("json_parse", wrap(raw)?)?;
    }
    {
        let state = Rc::clone(state);
        let raw = lua.create_function(move |lua, args: MultiValue| {
            let value = args.front().cloned().unwrap_or(Lua_::Nil);
            match convert::to_json(&state.kit, &value, "value", Place::default()) {
                // serde_json writes no whitespace and keeps its members in the
                // order of their code points, Ravel's canonical form.
                Ok(json) => ok(lua, Lua_::String(lua.create_string(json.to_string())?)),
                Err(refused) => failure(lua, "json_unencodable", refused.to_string(), None),
            }
        })?;
        ravel.raw_set("json_encode", wrap(raw)?)?;
    }
    {
        let state = Rc::clone(state);
        let raw = lua.create_function(move |lua, args: MultiValue| {
            let value = args.front().cloned().unwrap_or(Lua_::Nil);
            let schema = args.get(1).cloned().unwrap_or(Lua_::Nil);
            let invalid = |path: &str, reason: &str| {
                failure(
                    lua,
                    "schema_invalid",
                    format!("the schema is outside the subset, at {path}: {reason}"),
                    None,
                )
            };
            let schema = match convert::to_json(&state.kit, &schema, "schema", Place::default()) {
                Ok(schema) => schema,
                Err(refused) => return invalid(&refused.path, &refused.reason),
            };
            let schema = match Schema::parse(&schema, "schema") {
                Ok(schema) => schema,
                Err(why) => return invalid(&why.path, &why.reason),
            };
            let json = match convert::to_json(&state.kit, &value, "value", Place::default()) {
                Ok(json) => json,
                Err(refused) => return failure(lua, "json_unencodable", refused.to_string(), None),
            };
            match schema.check(&json, "value") {
                Ok(()) => ok(lua, value),
                Err(why) => failure(
                    lua,
                    "json_mismatch",
                    format!("the value does not match the schema: {why}"),
                    None,
                ),
            }
        })?;
        ravel.raw_set("json_check", wrap(raw)?)?;
    }
    {
        let raw = lua.create_function(|lua, ()| match data::uuid_v4() {
            Ok(uuid) => ok(lua, Lua_::String(lua.create_string(uuid)?)),
            Err(error) => failure(
                lua,
                "random_unavailable",
                format!("the operating system gave no random bytes: {error}"),
                None,
            ),
        })?;
        ravel.raw_set("uuid_v4", wrap(raw)?)?;
    }
    {
        let state = Rc::clone(state);
        let raw = lua.create_function(move |lua, args: MultiValue| {
            let base = string_arg(lua, &state, "path_resolve", "base", args.front())?;
            let path = string_arg(lua, &state, "path_resolve", "path", args.get(1))?;
            if !base.starts_with('/') {
                return not_absolute(lua, "path_resolve", "base", &base);
            }
            ok(
                lua,
                Lua_::String(lua.create_string(data::resolved(&base, &path))?),
            )
        })?;
        ravel.raw_set("path_resolve", wrap(raw)?)?;
    }
    {
        let state = Rc::clone(state);
        let raw = lua.create_function(move |lua, args: MultiValue| {
            let path = string_arg(lua, &state, "path_parent", "path", args.front())?;
            if !path.starts_with('/') {
                return not_absolute(lua, "path_parent", "path", &path);
            }
            ok(lua, Lua_::String(lua.create_string(data::dirname(&path))?))
        })?;
        ravel.raw_set("path_parent", wrap(raw)?)?;
    }
    {
        let state = Rc::clone(state);
        let raw = lua.create_function(move |lua, args: MultiValue| {
            let name = string_arg(lua, &state, "env", "name", args.front())?;
            let mut frame = host_frame(lua, &state, "env");
            frame["name"] = json!(name);
            let answer = ask(&state, "env", &frame)?;
            match status(&answer) {
                Some("ok") => match answer.get("value") {
                    Some(Value::String(text)) => ok(lua, Lua_::String(lua.create_string(text)?)),
                    Some(Value::Null) => ok(lua, Lua_::Nil),
                    _ => protocol(&state, "env", "an env reply has no string or null value"),
                },
                Some("error") => failure_reply(lua, &answer),
                _ => protocol(&state, "env", "an env reply has no known status"),
            }
        })?;
        ravel.raw_set("env", wrap(raw)?)?;
    }
    {
        let state = Rc::clone(state);
        let raw = lua.create_function(move |lua, ()| {
            let answer = ask(&state, "harnesses", &host_frame(lua, &state, "harnesses"))?;
            let Some(Value::Array(entries)) = answer.get("value") else {
                return protocol(&state, "harnesses", "a discovery reply has no array");
            };
            let list = lua.create_table()?;
            for (index, entry) in entries.iter().enumerate() {
                list.raw_set(
                    index + 1,
                    record(lua, &state.kit, "harness entry", HARNESS_FIELDS, entry)?,
                )?;
            }
            state.kit.set_mark(&list, Shape::Array)?;
            ok(lua, Lua_::Table(list))
        })?;
        ravel.raw_set("harnesses", wrap(raw)?)?;
    }
    {
        let state = Rc::clone(state);
        let raw = lua.create_function(move |lua, ()| {
            let answer = ask(&state, "remaining", &host_frame(lua, &state, "remaining"))?;
            let Some(value) = answer.get("value") else {
                return protocol(&state, "remaining", "a discovery reply has no value");
            };
            ok(
                lua,
                record(lua, &state.kit, "remaining", REMAINING_FIELDS, value)?,
            )
        })?;
        ravel.raw_set("remaining", wrap(raw)?)?;
    }
    {
        let state = Rc::clone(state);
        let raw =
            lua.create_function(move |lua, args: MultiValue| run_harness(lua, &state, args))?;
        ravel.raw_set("run_harness", wrap(raw)?)?;
    }
    {
        let state = Rc::clone(state);
        let raw =
            lua.create_function(move |lua, args: MultiValue| headless_args(lua, &state, args))?;
        ravel.raw_set("headless_args", wrap(raw)?)?;
    }
    {
        let state = Rc::clone(state);
        let refuse = lua.create_function(move |lua, args: MultiValue| refuse(lua, &state, args))?;
        ravel.raw_set("refuse", refuse)?;
    }
    {
        let state = Rc::clone(state);
        let decide = lua.create_function(move |lua, args: MultiValue| {
            super::decide::create(lua, &state, args)
        })?;
        ravel.raw_set("decide", decide)?;
    }
    for (name, shape) in [("array", Shape::Array), ("object", Shape::Object)] {
        let state = Rc::clone(state);
        let mark = lua.create_function(move |lua, args: MultiValue| {
            let table = match args.front() {
                None | Some(Lua_::Nil) => lua.create_table()?,
                Some(Lua_::Table(table))
                    if !state.kit.is_null(&Lua_::Table(table.clone()))
                        && !state.kit.is_prompt(&Lua_::Table(table.clone())) =>
                {
                    table.clone()
                }
                Some(other) => {
                    return Err(invalid(
                        lua,
                        &state,
                        name,
                        "table",
                        &format!(
                            "it must be a table or absent, and it is {}",
                            type_name(other)
                        ),
                    ));
                }
            };
            state.kit.set_mark(&table, shape)?;
            Ok(table)
        })?;
        ravel.raw_set(name, mark)?;
    }
    lua.globals().raw_set("ravel", ravel)
}

/// The two results of a host function that succeeded.
fn ok(lua: &Lua, value: Lua_) -> mlua::Result<MultiValue> {
    let _ = lua;
    Ok(MultiValue::from_iter([Lua_::Boolean(true), value]))
}

/// The two results of a data failure, which the wrapper raises.
fn failure(lua: &Lua, code: &str, message: String, name: Option<&str>) -> mlua::Result<MultiValue> {
    let error = lua.create_table()?;
    error.raw_set("code", code)?;
    error.raw_set("message", message)?;
    if let Some(name) = name {
        error.raw_set("name", name)?;
    }
    Ok(MultiValue::from_iter([
        Lua_::Boolean(false),
        Lua_::Table(error),
    ]))
}

/// A data failure that the front reported.
fn failure_reply(lua: &Lua, answer: &Value) -> mlua::Result<MultiValue> {
    let text = |field: &str| answer.get(field).and_then(Value::as_str).map(str::to_owned);
    failure(
        lua,
        &text("code").unwrap_or_default(),
        text("message").unwrap_or_default(),
        text("name").as_deref(),
    )
}

fn not_absolute(lua: &Lua, function: &str, field: &str, given: &str) -> mlua::Result<MultiValue> {
    failure(
        lua,
        "path_not_absolute",
        format!("ravel.{function} needs an absolute {field}, and {given:?} is not"),
        None,
    )
}

fn status(answer: &Value) -> Option<&str> {
    answer.get("status").and_then(Value::as_str)
}

/// End the evaluation: the answer of the front broke the protocol.
fn protocol<T>(state: &State, what: &str, why: &str) -> mlua::Result<T> {
    link::end(ScriptFailure::new(
        "worker_failed",
        state.phase.get().name(),
        format!("the answer to {what} broke the protocol: {why}"),
    ))
}

/// Ask the front, or end the evaluation when there is no front.
pub(super) fn ask(state: &State, what: &str, frame: &Value) -> mlua::Result<Value> {
    match link::ask(frame) {
        Ok(answer) => Ok(answer),
        Err(why) => protocol(state, what, &why),
    }
}

/// End the evaluation as `host_request_invalid`: a malformed argument to
/// `ravel.FUNCTION`, at the line of the call.
pub fn invalid(lua: &Lua, state: &State, function: &str, field: &str, reason: &str) -> mlua::Error {
    let (file, line) = super::engine::caller(lua);
    let mut failure = ScriptFailure::new(
        "host_request_invalid",
        state.phase.get().name(),
        format!("ravel.{function} was called with a malformed {field}: {reason}"),
    )
    .path(format!("ravel.{function}({field})"));
    failure.file = file;
    failure.line = line;
    link::end(failure)
}

/// A string argument, or the end of the evaluation.
fn string_arg(
    lua: &Lua,
    state: &State,
    function: &str,
    field: &str,
    value: Option<&Lua_>,
) -> mlua::Result<String> {
    match value {
        Some(Lua_::String(text)) => match text.to_str() {
            Ok(text) => Ok(text.to_owned()),
            Err(_) => Err(invalid(lua, state, function, field, "it must be UTF-8")),
        },
        Some(other) => Err(invalid(
            lua,
            state,
            function,
            field,
            &format!("it must be a string, and it is {}", type_name(other)),
        )),
        None => Err(invalid(lua, state, function, field, "it is required")),
    }
}

/// The common fields of a `host` frame for a call made from the current line.
pub fn host_frame(lua: &Lua, state: &State, call: &str) -> Value {
    let (file, line) = super::engine::caller(lua);
    json!({
        "type": "host",
        "call": call,
        "phase": state.phase.get().name(),
        "file": file,
        "line": line,
        "column": null,
    })
}

/// A record: a table with a fixed set of fields. A read of an undocumented
/// field raises an error that names the record and the field. A null field of
/// the JSON object is absent, so it reads as `nil`.
pub fn record(
    lua: &Lua,
    kit: &Kit,
    name: &str,
    fields: &[&str],
    value: &Value,
) -> mlua::Result<Lua_> {
    let table = lua.create_table()?;
    if let Value::Object(members) = value {
        for (key, member) in members {
            if member.is_null() {
                continue;
            }
            table.raw_set(key.as_str(), convert::from_json(lua, kit, member)?)?;
        }
    }
    seal(lua, kit, &table, name, fields)?;
    Ok(Lua_::Table(table))
}

/// Give `table` the record metatable of `name` with its documented `fields`.
pub fn seal(lua: &Lua, kit: &Kit, table: &Table, name: &str, fields: &[&str]) -> mlua::Result<()> {
    let metatable = lua.create_table()?;
    let documented: Vec<String> = fields.iter().map(|field| (*field).to_owned()).collect();
    let record_name = name.to_owned();
    let index = lua.create_function(move |_, (_, key): (Lua_, Lua_)| {
        let key_text = match &key {
            Lua_::String(text) => text.to_string_lossy(),
            other => format!("{other:?}"),
        };
        if documented.contains(&key_text) {
            return Ok(Lua_::Nil);
        }
        Err(mlua::Error::runtime(format!(
            "{record_name} has no field `{key_text}`"
        )))
    })?;
    metatable.raw_set("__index", index)?;
    metatable.raw_set("__metatable", false)?;
    // The record metatable is one per record, so it is told apart by a marker.
    metatable.raw_set("__name", format!("ravel {name}"))?;
    let _ = kit;
    table.set_metatable(Some(metatable))
}

fn read(
    lua: &Lua,
    state: &State,
    function: &'static str,
    fields: &[&str],
    args: MultiValue,
) -> mlua::Result<MultiValue> {
    let path = match args.front() {
        Some(Lua_::String(text)) if !text.as_bytes().is_empty() => match text.to_str() {
            Ok(text) => text.to_owned(),
            Err(_) => return Err(invalid(lua, state, function, "path", "it must be UTF-8")),
        },
        _ => {
            return Err(invalid(
                lua,
                state,
                function,
                "path",
                "it must be a nonempty string",
            ));
        }
    };
    let max = match args.get(1) {
        None | Some(Lua_::Nil) => Value::Null,
        Some(Lua_::Integer(max)) if *max >= 1 => json!(max),
        Some(_) => {
            return Err(invalid(
                lua,
                state,
                function,
                "max_bytes",
                "it must be a positive integer",
            ));
        }
    };
    let mut frame = host_frame(lua, state, function);
    frame["path"] = json!(path);
    frame["maxBytes"] = max;
    let answer = ask(state, function, &frame)?;
    match status(&answer) {
        Some("ok") => {
            let field = if function == "read_json" {
                "value"
            } else {
                "text"
            };
            let (Some(value), Some(source)) = (answer.get(field), answer.get("source")) else {
                return protocol(state, function, "a read reply lacks its value or source");
            };
            let mut object = serde_json::Map::new();
            object.insert(field.into(), value.clone());
            object.insert("source".into(), source.clone());
            let table = lua.create_table()?;
            // A JSON null value of `read_json` is data, so it stays `ravel.null`.
            table.raw_set(field, convert::from_json(lua, &state.kit, value)?)?;
            table.raw_set("source", convert::from_json(lua, &state.kit, source)?)?;
            seal(lua, &state.kit, &table, "read result", fields)?;
            ok(lua, Lua_::Table(table))
        }
        Some("error") => failure_reply(lua, &answer),
        _ => protocol(state, function, "a read reply has no known status"),
    }
}

/// `ravel.run_harness { harness, args, stdin, timeoutMs }`.
fn run_harness(lua: &Lua, state: &State, args: MultiValue) -> mlua::Result<MultiValue> {
    const FUNCTION: &str = "run_harness";
    if state.phase.get() == Phase::Load {
        return Err(invalid(
            lua,
            state,
            FUNCTION,
            "request",
            "a harness run is not available in the load phase, which static inspection also runs",
        ));
    }
    let Some(Lua_::Table(request)) = args.front() else {
        return Err(invalid(
            lua,
            state,
            FUNCTION,
            "request",
            "it must be a table with harness, args and, where needed, stdin and timeoutMs",
        ));
    };
    let json = convert::to_json(
        &state.kit,
        &Lua_::Table(request.clone()),
        "request",
        Place {
            empty: Some(Shape::Object),
            prompt: false,
        },
    )
    .map_err(|refused| invalid(lua, state, FUNCTION, &refused.path, &refused.reason))?;
    let fields = json.as_object().cloned().unwrap_or_default();
    if let Some(unknown) = fields
        .keys()
        .find(|key| !matches!(key.as_str(), "harness" | "args" | "stdin" | "timeoutMs"))
    {
        return Err(invalid(
            lua,
            state,
            FUNCTION,
            unknown,
            "it is no field of a harness request, which holds harness, args, stdin and timeoutMs",
        ));
    }
    let Some(Value::String(harness)) = fields.get("harness") else {
        return Err(invalid(
            lua,
            state,
            FUNCTION,
            "harness",
            "it is required, and it must be a string",
        ));
    };
    let words = match fields.get("args") {
        Some(Value::Array(items)) => items,
        _ => {
            return Err(invalid(
                lua,
                state,
                FUNCTION,
                "args",
                "it is required, and it must be an array of strings",
            ));
        }
    };
    for (index, word) in words.iter().enumerate() {
        match word {
            Value::String(text) if !text.contains('\0') => {}
            _ => {
                return Err(invalid(
                    lua,
                    state,
                    FUNCTION,
                    &format!("args[{}]", index + 1),
                    "it must be a string without a NUL byte",
                ));
            }
        }
    }
    let stdin = match fields.get("stdin") {
        None => None,
        Some(Value::String(stdin)) => Some(stdin.as_str()),
        Some(_) => {
            return Err(invalid(
                lua,
                state,
                FUNCTION,
                "stdin",
                "it must be a string",
            ));
        }
    };
    let timeout_ms = match fields.get("timeoutMs") {
        None => None,
        Some(Value::Number(ms)) if ms.as_u64().is_some_and(|ms| ms >= 1) => ms.as_u64(),
        Some(_) => {
            return Err(invalid(
                lua,
                state,
                FUNCTION,
                "timeoutMs",
                "it must be a positive integer",
            ));
        }
    };
    let value = send_run(lua, state, harness, words, stdin, timeout_ms)?;
    ok(
        lua,
        record(lua, &state.kit, "harness run", RUN_FIELDS, &value)?,
    )
}

/// Send one harness run of checked arguments to the front, and return the
/// result map. A frame over the message bound ends the evaluation. `ravel.decide`
/// runs its deciding model through this too.
pub(super) fn send_run(
    lua: &Lua,
    state: &State,
    harness: &str,
    args: &[Value],
    stdin: Option<&str>,
    timeout_ms: Option<u64>,
) -> mlua::Result<Value> {
    const FUNCTION: &str = "run_harness";
    let mut frame = host_frame(lua, state, FUNCTION);
    frame["harness"] = json!(harness);
    frame["args"] = json!(args);
    if let Some(stdin) = stdin {
        frame["stdin"] = json!(stdin);
    }
    if let Some(ms) = timeout_ms {
        frame["timeoutMs"] = json!(ms);
    }
    let size = serde_json::to_vec(&frame).map_or(u64::MAX, |bytes| bytes.len() as u64);
    if size > state.bounds.message_bytes {
        let mut failure = ScriptFailure::new(
            "message_too_large",
            state.phase.get().name(),
            format!(
                "ravel.run_harness of {harness} encodes to {size} bytes, over the message bound of {}",
                state.bounds.message_bytes
            ),
        );
        failure.actual = Some(size);
        link::end(failure);
    }
    let answer = ask(state, FUNCTION, &frame)?;
    match (status(&answer), answer.get("value")) {
        (Some("ok"), Some(value)) => Ok(value.clone()),
        _ => protocol(state, FUNCTION, "a run reply has no value"),
    }
}

/// `ravel.headless_args(route)`: the arguments of the headless mode of a
/// harness route, without the prompt.
fn headless_args(lua: &Lua, state: &State, args: MultiValue) -> mlua::Result<MultiValue> {
    const FUNCTION: &str = "headless_args";
    let Some(Lua_::Table(route)) = args.front() else {
        return Err(invalid(
            lua,
            state,
            FUNCTION,
            "route",
            "it must be a harness route",
        ));
    };
    let selection = super::routes::route(&state.kit, route, "route", "host_request_invalid")
        .map_err(|problem| invalid(lua, state, FUNCTION, "route", &problem.message))?;
    let Some(harness) = selection.get("harness").and_then(Value::as_str) else {
        return Err(invalid(
            lua,
            state,
            FUNCTION,
            "route",
            "it is a command route, and only a harness route has an adapter",
        ));
    };
    let Some(adapter) = adapter_of(lua, state, harness)? else {
        return Err(invalid(
            lua,
            state,
            FUNCTION,
            "route",
            &format!(
                "the harness entry {harness:?} does not exist in settings, or names no adapter"
            ),
        ));
    };
    let built = headless_of(adapter, &selection)
        .map_err(|unsupported| invalid(lua, state, FUNCTION, "route", &unsupported.message))?;
    let list = lua.create_table()?;
    for (index, word) in built.iter().enumerate() {
        list.raw_set(index + 1, word.as_str())?;
    }
    state.kit.set_mark(&list, Shape::Array)?;
    ok(lua, Lua_::Table(list))
}

/// The adapter of the harness entry `harness`, as discovery reports it, or
/// `None` when settings hold no such entry or the entry names no adapter.
pub(super) fn adapter_of(lua: &Lua, state: &State, harness: &str) -> mlua::Result<Option<Adapter>> {
    let answer = ask(state, "harnesses", &host_frame(lua, state, "harnesses"))?;
    Ok(answer
        .get("value")
        .and_then(Value::as_array)
        .and_then(|entries| {
            entries
                .iter()
                .find(|entry| entry.get("name").and_then(Value::as_str) == Some(harness))
        })
        .and_then(|entry| entry.get("adapter").and_then(Value::as_str))
        .and_then(Adapter::from_name))
}

/// The headless arguments that `adapter` writes for a checked harness route.
pub(super) fn headless_of(
    adapter: Adapter,
    selection: &Value,
) -> Result<Vec<String>, adapters::Unsupported> {
    let strings = |field: &str| -> Vec<String> {
        selection
            .get(field)
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    let (directories, route_args) = (strings("directories"), strings("args"));
    adapters::headless(
        adapter,
        &adapters::Route {
            model: selection["model"].as_str().unwrap_or_default(),
            effort: selection["effort"].as_str(),
            directories: &directories,
            delivery: &[],
            args: &route_args,
        },
    )
}

/// `ravel.refuse { code, message, remedy }`: a refusal, which is a route value.
fn refuse(lua: &Lua, state: &State, args: MultiValue) -> mlua::Result<Table> {
    const FUNCTION: &str = "refuse";
    let Some(Lua_::Table(given)) = args.front() else {
        return Err(invalid(
            lua,
            state,
            FUNCTION,
            "refusal",
            "it must be a table with code, message and remedy",
        ));
    };
    let json = convert::to_json(
        &state.kit,
        &Lua_::Table(given.clone()),
        "refusal",
        Place::default(),
    )
    .map_err(|refused| invalid(lua, state, FUNCTION, &refused.path, &refused.reason))?;
    let fields = json.as_object().cloned().unwrap_or_default();
    if let Some(unknown) = fields
        .keys()
        .find(|key| !matches!(key.as_str(), "code" | "message" | "remedy"))
    {
        return Err(invalid(
            lua,
            state,
            FUNCTION,
            unknown,
            "it is no field of a refusal, which holds code, message and remedy",
        ));
    }
    let refusal = lua.create_table()?;
    for field in ["code", "message", "remedy"] {
        match fields.get(field) {
            Some(Value::String(text)) if !text.trim().is_empty() => {
                refusal.raw_set(field, text.as_str())?
            }
            _ => {
                return Err(invalid(
                    lua,
                    state,
                    FUNCTION,
                    field,
                    "it is required, and it must be a nonblank string",
                ));
            }
        }
    }
    refusal.set_metatable(Some(state.kit.refusal.clone()))?;
    Ok(refusal)
}

/// `__concat` of a prompt marker and of a joined argument: a new joined
/// argument.
pub fn concat(lua: &Lua, kit: &Kit, (left, right): (Lua_, Lua_)) -> mlua::Result<Table> {
    let parts = lua.create_table()?;
    let mut count = 0;
    for operand in [&left, &right] {
        if kit.is_prompt(operand) || matches!(operand, Lua_::String(_)) {
            count += 1;
            parts.raw_set(count, operand.clone())?;
        } else if kit.is_joined(operand) {
            let Lua_::Table(joined) = operand else {
                unreachable!("a joined argument is a table")
            };
            let inner: Table = joined.raw_get("parts")?;
            for index in 1..=inner.raw_len() {
                count += 1;
                parts.raw_set(count, inner.raw_get::<Lua_>(index)?)?;
            }
        } else {
            return Err(mlua::Error::runtime(format!(
                "a prompt marker joins only with a string, a prompt marker or a joined argument, \
                 not {}",
                type_name(operand)
            )));
        }
    }
    let joined = lua.create_table()?;
    joined.raw_set("parts", parts)?;
    joined.set_metatable(Some(kit.joined.clone()))?;
    Ok(joined)
}
