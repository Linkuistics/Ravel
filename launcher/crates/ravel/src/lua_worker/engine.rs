//! The Lua engine of the worker (`docs/specs/lua-configuration.md`, *The Lua
//! worker*, *Globals and libraries*, *Modules* and *Route values*).
//!
//! The worker builds one Lua state in this order, before any script code runs:
//! it opens the short list of libraries and never opens `debug`, installs the
//! global hook that every coroutine shares, then installs the `ravel` table,
//! `require` and the check on undefined globals. It loads the entry in text
//! mode, runs the load phase, checks the configuration table, and resolves the
//! route value of the requested kind.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use mlua::chunk::ChunkMode;
use mlua::{
    Function, HookTriggers, Lua, LuaOptions, MultiValue, StdLib, Table, Value as Lua_, VmState,
};
use serde_json::{Value, json};

use super::convert::{self, Kit, Place, type_name};
use super::decide::{self, Decision};
use super::routes;
use super::{FUNCTION_DEPTH, HOOK_EVERY, INSTRUCTIONS, INSTRUCTIONS_BOUND, link, ravel};
use crate::config_worker::{Bounds, Phase, Reply, ScriptFailure};

/// The global names a configuration script gets, beside `ravel`, `require` and
/// `print`. Everything else that the libraries open is removed.
const GLOBALS: &[&str] = &[
    "assert",
    "error",
    "getmetatable",
    "ipairs",
    "next",
    "pairs",
    "pcall",
    "rawequal",
    "rawget",
    "rawlen",
    "rawset",
    "select",
    "setmetatable",
    "tonumber",
    "tostring",
    "type",
    "xpcall",
    "_G",
    "_VERSION",
    "string",
    "table",
    "math",
    "utf8",
    "coroutine",
];

/// The fields of the request record. It has no `skills`: Ravel lists the
/// skills only after the evaluation
/// (`docs/specs/skill-discovery.md`, *The request of a Lua configuration*).
const REQUEST_FIELDS: &[&str] = &[
    "kind",
    "originalPrompt",
    "cwd",
    "params",
    "taskFile",
    "taskId",
    "context",
    "limits",
];

/// The fields of the `limits` record.
const LIMIT_FIELDS: &[&str] = &[
    "selectionMs",
    "contextBytes",
    "sourceBytes",
    "sources",
    "messageBytes",
    "diagnosticsBytes",
    "harnessRuns",
];

/// The instructions the evaluation has run, counted by the hook.
static INSTRUCTIONS_RUN: AtomicU64 = AtomicU64::new(0);

/// What the functions of the worker share.
pub struct State {
    pub kit: Kit,
    pub phase: Cell<Phase>,
    pub bounds: Bounds,
    /// The canonical path of the entry.
    entry: String,
    /// The directory of the entry's real file, which modules load from.
    directory: PathBuf,
    /// The value of each loaded module, by canonical name.
    modules: RefCell<HashMap<String, Lua_>>,
    /// The modules whose chunk is running, by canonical name.
    loading: RefCell<Vec<String>>,
    /// Where the last error that reached the worker was raised.
    located: RefCell<Option<(String, u64)>>,
    /// The checked snapshot of each decision that `ravel.decide` made, by the
    /// index that the kit records for it.
    pub decisions: RefCell<Vec<Rc<Decision>>>,
}

/// One evaluation's input, from the evaluate frame.
pub struct Entry<'a> {
    pub name: &'a str,
    pub source: &'a str,
}

/// An error that a script raised and did not catch, with where it was raised.
struct Thrown {
    message: String,
    file: Option<String>,
    line: Option<u64>,
}

impl Thrown {
    fn failure(self, code: &str, stage: &str, what: &str) -> ScriptFailure {
        let mut failure = ScriptFailure::new(code, stage, format!("{what}: {}", self.message));
        failure.file = self.file;
        failure.line = self.line;
        failure
    }
}

/// The file and line of the nearest Lua function on the stack, for a host
/// frame or an error. Every chunk of the evaluation is named `=PATH`.
pub fn caller(lua: &Lua) -> (Option<String>, Option<u64>) {
    for level in 0..256 {
        let Some((source, line)) = lua.inspect_stack(level, |debug| {
            (
                debug.source().source.map(|source| source.into_owned()),
                debug.current_line(),
            )
        }) else {
            break;
        };
        if let (Some(source), Some(line)) = (source, line)
            && let Some(file) = source.strip_prefix('=')
            && file != "ravel"
        {
            return (Some(file.to_owned()), Some(line as u64));
        }
    }
    (None, None)
}

/// Evaluate `entry` for `request`, and report the selection or the failure.
/// A failure that must end the evaluation whatever the script does never
/// returns here: it leaves through [`link::end`].
///
/// With `inspect`, the worker runs the load phase only and describes the
/// configuration table for static inspection
/// (`docs/specs/lua-configuration.md`, *Inspection of a Lua configuration*).
pub fn evaluate(
    entry: &Entry<'_>,
    request: &Value,
    select_context: Option<&Value>,
    bounds: &Bounds,
    inspect: bool,
) -> Reply {
    match run(entry, request, select_context, bounds, inspect) {
        Ok(reply) => reply,
        Err(failure) => Reply::Failure(*failure),
    }
}

fn run(
    entry: &Entry<'_>,
    request: &Value,
    select_context: Option<&Value>,
    bounds: &Bounds,
    inspect: bool,
) -> Result<Reply, Box<ScriptFailure>> {
    let internal = |error: mlua::Error| {
        ScriptFailure::new(
            "worker_failed",
            "load",
            format!("the Lua state could not be built: {error}"),
        )
    };
    let lua = Lua::new_with(
        StdLib::COROUTINE | StdLib::TABLE | StdLib::STRING | StdLib::UTF8 | StdLib::MATH,
        LuaOptions::default(),
    )
    .map_err(internal)?;
    install_hook(&lua).map_err(internal)?;
    let state = Rc::new(State {
        kit: kit(&lua).map_err(internal)?,
        phase: Cell::new(Phase::Load),
        bounds: *bounds,
        entry: entry.name.to_owned(),
        directory: Path::new(entry.name)
            .parent()
            .unwrap_or_else(|| Path::new("/"))
            .to_path_buf(),
        modules: RefCell::new(HashMap::new()),
        loading: RefCell::new(Vec::new()),
        located: RefCell::new(None),
        decisions: RefCell::new(Vec::new()),
    });
    let call = globals(&lua, &state).map_err(internal)?;

    // The load phase: the entry's chunk, once, before any other function.
    let chunk = compile(&lua, entry.name, entry.source)?;
    let returned =
        located_call(&lua, &state, &call, &chunk, MultiValue::new()).map_err(|thrown| {
            thrown.failure(
                "config_load_failed",
                "load",
                "the load phase raised an error",
            )
        })?;
    let value = returned.into_iter().next().unwrap_or(Lua_::Nil);
    let config = routes::config(&state.kit, &value)
        .map_err(|problem| at_entry(problem.failure("load"), &state))?;
    if inspect {
        let inspection =
            inspection(&state, &config).map_err(|failure| at_entry(*failure, &state))?;
        return Ok(selection(&config.version, inspection));
    }

    // The context of the selection, then the request record of the route
    // functions. `load_context` receives its own copy of the request, so a
    // change that it makes does not reach a route function
    // (`docs/specs/skill-discovery.md`, *Evaluation order and reads*).
    let context = match &config.load_context {
        Some(loader) => {
            state.phase.set(Phase::Context);
            let loader_request = request_record(&lua, &state, request).map_err(internal)?;
            Some(load_context(&lua, &state, &call, loader, &loader_request)?)
        }
        None => match select_context.or_else(|| request.get("context")) {
            Some(value) => Some(convert::from_json(&lua, &state.kit, value).map_err(internal)?),
            None => None,
        },
    };
    let request_record = request_record(&lua, &state, request).map_err(internal)?;

    state.phase.set(Phase::Selection);
    let kind = request
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let (mut value, origin) = match config.kinds.raw_get::<Lua_>(kind).map_err(internal)? {
        Lua_::Nil => match &config.otherwise {
            Some(otherwise) => (otherwise.clone(), "otherwise".to_owned()),
            None => {
                return Err(at_entry(
                    ScriptFailure::new(
                        "kind_not_routed",
                        "selection",
                        format!(
                            "the configuration table has no route for the kind {kind:?} and no otherwise"
                        ),
                    ),
                    &state,
                ));
            }
        },
        found => (found, format!("kinds.{kind}")),
    };
    let mut reason = origin.clone();
    for depth in 0..=FUNCTION_DEPTH {
        match value {
            Lua_::Function(function) => {
                if depth == FUNCTION_DEPTH {
                    return Err(at_entry(
                        routes::too_deep(&origin).failure("selection"),
                        &state,
                    ));
                }
                let defined = defined(&function);
                reason = format!("{origin}, from the function at {defined}");
                let arguments = MultiValue::from_iter([
                    request_record.clone(),
                    context.clone().unwrap_or(Lua_::Nil),
                ]);
                let returned =
                    located_call(&lua, &state, &call, &function, arguments).map_err(|thrown| {
                        thrown.failure(
                            "selection_threw",
                            "selection",
                            "the route function raised an error",
                        )
                    })?;
                value = returned.into_iter().next().unwrap_or(Lua_::Nil);
                if value.is_nil() {
                    return Err(at_entry(
                        ScriptFailure::new(
                            "selection_abstained",
                            "selection",
                            format!(
                                "the function at {defined} returned nil for {origin}, so it selected nothing"
                            ),
                        ),
                        &state,
                    ));
                }
            }
            // A model chooses the route from the menu. The menu holds route
            // tables, which the decision checked, so the result is final.
            Lua_::Table(table) if state.kit.decision(&Lua_::Table(table.clone())).is_some() => {
                let decision = decide::of(&state, &Lua_::Table(table))
                    .expect("the kit indexes only decisions that the state holds");
                let route = decide::run(&lua, &state, &decision, request, &reason)
                    .map_err(|failure| at_entry(*failure, &state))?;
                return Ok(selection(
                    &config.version,
                    routes::with_skills(route, &config.skills),
                ));
            }
            Lua_::Table(table) if state.kit.is_refusal(&Lua_::Table(table.clone())) => {
                return Ok(selection(
                    &config.version,
                    routes::refused(&state.kit, &table),
                ));
            }
            Lua_::Table(table) => {
                let code = if reason == origin {
                    "config_invalid"
                } else {
                    "selection_malformed"
                };
                let mut route =
                    routes::route(&state.kit, &table, &origin, code).map_err(|problem| {
                        at_entry(
                            problem.failure(if code == "config_invalid" {
                                "load"
                            } else {
                                "selection"
                            }),
                            &state,
                        )
                    })?;
                if route.get("reason").is_none() {
                    route["reason"] = json!(reason);
                }
                return Ok(selection(
                    &config.version,
                    routes::with_skills(route, &config.skills),
                ));
            }
            other => {
                return Err(at_entry(
                    ScriptFailure::new(
                        "selection_malformed",
                        "selection",
                        format!(
                            "{reason}: a route value is a route table, a function, a decision or a \
                             refusal, and the function returned {}",
                            type_name(&other)
                        ),
                    ),
                    &state,
                ));
            }
        }
    }
    Err(at_entry(
        routes::too_deep(&origin).failure("selection"),
        &state,
    ))
}

/// Where `function` is defined, as `FILE:LINE`.
fn defined(function: &Function) -> String {
    let info = function.info();
    format!(
        "{}:{}",
        info.source
            .as_deref()
            .map_or("?", |source| source.trim_start_matches('=')),
        info.line_defined.unwrap_or(0)
    )
}

/// The inspection document of a checked configuration table: each kind of
/// `kinds` in the byte order of its name, then `otherwise`, each with what its
/// route value is. It calls no function of the table, so a route from a
/// function shows only where the function is defined. The skill selection of
/// the configuration table is the default of every route
/// (`docs/specs/lua-configuration.md`, *Inspection of a Lua configuration*).
fn inspection(state: &State, config: &routes::Config) -> Result<Value, Box<ScriptFailure>> {
    let mut kinds = Vec::new();
    for (kind, value) in
        routes::kinds(config).map_err(|problem| Box::new(problem.failure("load")))?
    {
        let origin = format!("kinds.{kind}");
        kinds.push(json!({
            "kind": kind,
            "value": route_value(state, config, &value, &origin)?,
        }));
    }
    let otherwise = match &config.otherwise {
        Some(value) => route_value(state, config, value, "otherwise")?,
        None => Value::Null,
    };
    Ok(json!({
        "status": "inspected",
        "kinds": kinds,
        "otherwise": otherwise,
        "skills": routes::with_skills(json!({"status": "selected"}), &config.skills)["skills"],
    }))
}

/// What one fixed route value is, for static inspection.
fn route_value(
    state: &State,
    config: &routes::Config,
    value: &Lua_,
    origin: &str,
) -> Result<Value, Box<ScriptFailure>> {
    Ok(match value {
        Lua_::Function(function) => json!({"form": "function", "defined": defined(function)}),
        Lua_::Table(_) if state.kit.decision(value).is_some() => {
            let decision = decide::of(state, value)
                .expect("the kit indexes only decisions that the state holds");
            json!({"form": "decision", "decision": decide::describe(&decision, &config.skills)})
        }
        Lua_::Table(table) if state.kit.is_refusal(value) => {
            json!({"form": "refusal", "refusal": routes::refused(&state.kit, table)})
        }
        Lua_::Table(table) => {
            let mut route = routes::route(&state.kit, table, origin, "config_invalid")
                .map_err(|problem| Box::new(problem.failure("load")))?;
            if route.get("reason").is_none() {
                route["reason"] = json!(origin);
            }
            json!({"form": "route", "route": routes::with_skills(route, &config.skills)})
        }
        // The check of the configuration table admits no other value.
        other => {
            return Err(Box::new(ScriptFailure::new(
                "config_invalid",
                "load",
                format!("{origin}: expected a route value, got {}", type_name(other)),
            )));
        }
    })
}

fn selection(version: &str, result: Value) -> Reply {
    Reply::Selection {
        version: version.to_owned(),
        result,
    }
}

/// Name the entry as the file of a failure that has no file of its own.
fn at_entry(mut failure: ScriptFailure, state: &State) -> Box<ScriptFailure> {
    if failure.file.is_none() {
        failure.file = Some(state.entry.clone());
    }
    Box::new(failure)
}

/// Count instructions for the whole evaluation, in every coroutine, and read
/// the stop flag. A breach writes `script_limit` and exits, so no Lua code runs
/// after it.
fn install_hook(lua: &Lua) -> mlua::Result<()> {
    lua.set_global_hook(
        HookTriggers::new().every_nth_instruction(HOOK_EVERY),
        |_, debug| {
            if link::stopped() {
                link::quit();
            }
            let run = INSTRUCTIONS_RUN.fetch_add(u64::from(HOOK_EVERY), Ordering::Relaxed)
                + u64::from(HOOK_EVERY);
            if run > INSTRUCTIONS {
                let source = debug.source().source.map(|source| source.into_owned());
                let mut failure = ScriptFailure::new(
                    "script_limit",
                    "evaluation",
                    format!(
                        "the configuration script ran more than {INSTRUCTIONS} Lua instructions"
                    ),
                )
                .bound(INSTRUCTIONS_BOUND);
                failure.file = source.map(|source| source.trim_start_matches('=').to_owned());
                failure.line = debug.current_line().map(|line| line as u64);
                link::end(failure);
            }
            Ok(VmState::Continue)
        },
    )
}

/// The values the converter recognises, each with a protected metatable.
pub(super) fn kit(lua: &Lua) -> mlua::Result<Kit> {
    let sealed = |name: &str| -> mlua::Result<Table> {
        let metatable = lua.create_table()?;
        metatable.raw_set("__metatable", false)?;
        metatable.raw_set("__name", name)?;
        let shown = name.to_owned();
        metatable.raw_set(
            "__tostring",
            lua.create_function(move |_, _: Lua_| Ok(shown.clone()))?,
        )?;
        Ok(metatable)
    };
    let null = lua.create_table()?;
    let null_meta = sealed("ravel.null")?;
    null_meta.raw_set(
        "__newindex",
        lua.create_function(|_, _: MultiValue| -> mlua::Result<()> {
            Err(mlua::Error::runtime("ravel.null holds no field"))
        })?,
    )?;
    null.set_metatable(Some(null_meta))?;
    let joined = sealed("joined argument")?;
    // The three prompt markers, each a sealed table that Ravel recognises by
    // identity.
    let markers = ["ravel.prompt", "ravel.original_prompt", "ravel.preamble"]
        .map(|name| -> mlua::Result<(Table, Table)> { Ok((lua.create_table()?, sealed(name)?)) });
    let [prompt, original_prompt, preamble] = markers;
    let ((prompt, prompt_meta), (original_prompt, original_meta), (preamble, preamble_meta)) =
        (prompt?, original_prompt?, preamble?);
    let weak = lua.create_table()?;
    weak.raw_set("__mode", "k")?;
    let marks = lua.create_table()?;
    marks.set_metatable(Some(weak.clone()))?;
    let decisions = lua.create_table()?;
    decisions.set_metatable(Some(weak))?;
    let decision = sealed("decision")?;
    decision.raw_set(
        "__newindex",
        lua.create_function(|_, _: MultiValue| -> mlua::Result<()> {
            Err(mlua::Error::runtime("a decision holds no field"))
        })?,
    )?;
    let kit = Kit {
        null,
        prompt: prompt.clone(),
        original_prompt: original_prompt.clone(),
        preamble: preamble.clone(),
        joined: joined.clone(),
        refusal: sealed("refusal")?,
        decision,
        decisions,
        marks,
    };
    for metatable in [&prompt_meta, &original_meta, &preamble_meta, &joined] {
        let concat_kit = kit.clone();
        metatable.raw_set(
            "__concat",
            lua.create_function(move |lua, operands: (Lua_, Lua_)| {
                ravel::concat(lua, &concat_kit, operands)
            })?,
        )?;
    }
    prompt.set_metatable(Some(prompt_meta))?;
    original_prompt.set_metatable(Some(original_meta))?;
    preamble.set_metatable(Some(preamble_meta))?;
    Ok(kit)
}

/// Keep the allowed globals, replace `print` and `setmetatable`, install
/// `ravel` and `require`, and make a read of an undefined global an error.
/// Return the function that calls a script function with the error handler.
fn globals(lua: &Lua, state: &Rc<State>) -> mlua::Result<Function> {
    let globals = lua.globals();
    let mut names = Vec::new();
    for pair in globals.pairs::<Lua_, Lua_>() {
        let (name, _) = pair?;
        names.push(name);
    }
    for name in names {
        let keep = matches!(&name, Lua_::String(text) if GLOBALS.contains(&text.to_string_lossy().as_str()));
        if !keep {
            globals.raw_set(name, Lua_::Nil)?;
        }
    }
    let string: Table = globals.raw_get("string")?;
    string.raw_set("dump", Lua_::Nil)?;

    // `print` writes to the captured configuration stdout.
    let tostring: Function = globals.raw_get("tostring")?;
    globals.raw_set(
        "print",
        lua.create_function(move |_, values: MultiValue| {
            let mut line = Vec::new();
            for (index, value) in values.into_iter().enumerate() {
                if index > 0 {
                    line.push(b'\t');
                }
                let text: mlua::LuaString = tostring.call(value)?;
                line.extend_from_slice(&text.as_bytes());
            }
            line.push(b'\n');
            use std::io::Write as _;
            let mut stdout = std::io::stdout().lock();
            stdout
                .write_all(&line)
                .and_then(|()| stdout.flush())
                .map_err(mlua::Error::external)?;
            Ok(())
        })?,
    )?;

    // `setmetatable` refuses a `__gc` field: Lua runs a finaliser with every
    // hook off, so neither the instruction bound nor the stop flag reaches it.
    let original: Function = globals.raw_get("setmetatable")?;
    globals.raw_set(
        "setmetatable",
        lua.create_function(move |_, (table, metatable): (Lua_, Lua_)| {
            if let Lua_::Table(metatable) = &metatable
                && !metatable.raw_get::<Lua_>("__gc")?.is_nil()
            {
                return Err(mlua::Error::runtime(
                    "setmetatable: a metatable with a __gc field is not allowed, because Lua runs a \
                     finaliser with the instruction hook off",
                ));
            }
            original.call::<Lua_>((table, metatable))
        })?,
    )?;

    ravel::install(lua, state)?;

    let require_state = Rc::clone(state);
    let call_cell: Rc<RefCell<Option<Function>>> = Rc::new(RefCell::new(None));
    let require_call = Rc::clone(&call_cell);
    globals.raw_set(
        "require",
        lua.create_function(move |lua, name: Lua_| {
            let call = require_call
                .borrow()
                .clone()
                .expect("the caller is installed before any script");
            require(lua, &require_state, &call, &name)
        })?,
    )?;

    // A read of an undefined global raises an error that names it.
    let strict = lua.create_table()?;
    strict.raw_set(
        "__index",
        lua.create_function(|_, (_, name): (Lua_, Lua_)| -> mlua::Result<Lua_> {
            let name = match &name {
                Lua_::String(text) => text.to_string_lossy(),
                other => type_name(other).to_owned(),
            };
            Err(mlua::Error::runtime(format!("undefined global `{name}`")))
        })?,
    )?;
    globals.set_metatable(Some(strict))?;

    // The error handler records where an error that reaches the worker was
    // raised, and leaves the error value as it is.
    let handler_state = Rc::clone(state);
    let handler = lua.create_function(move |lua, error: Lua_| {
        let (file, line) = caller(lua);
        *handler_state.located.borrow_mut() = file.zip(line);
        Ok(error)
    })?;
    let xpcall: Function = globals.raw_get("xpcall")?;
    let call: Function = lua
        .load("local xpcall, handler = ...\nreturn function(f, ...) return xpcall(f, handler, ...) end")
        .set_name("=ravel")
        .set_mode(ChunkMode::Text)
        .call((xpcall, handler))?;
    *call_cell.borrow_mut() = Some(call.clone());
    Ok(call)
}

/// Compile a chunk in text mode. A syntax error, or a binary chunk, refuses as
/// `config_parse_failed`, which no script can catch.
fn compile(lua: &Lua, name: &str, source: &str) -> Result<Function, Box<ScriptFailure>> {
    lua.load(source)
        .set_name(format!("={name}"))
        .set_mode(ChunkMode::Text)
        .into_function()
        .map_err(|error| {
            let message = match &error {
                mlua::Error::SyntaxError { message, .. } => message.clone(),
                other => other.to_string(),
            };
            let (line, message) = strip_position(name, &message);
            let mut failure = ScriptFailure::new("config_parse_failed", "load", message);
            failure.file = Some(name.to_owned());
            failure.line = line;
            Box::new(failure)
        })
}

/// Split `PATH:LINE: ` off a message of the Lua parser or of `error`.
fn strip_position(name: &str, message: &str) -> (Option<u64>, String) {
    if let Some(rest) = message
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix(':'))
        && let Some((line, text)) = rest.split_once(": ")
        && let Ok(line) = line.parse::<u64>()
    {
        return (Some(line), text.to_owned());
    }
    (None, message.to_owned())
}

/// Call `function` through the error handler. An error that the script did
/// not catch comes back with its message and where it was raised.
fn located_call(
    lua: &Lua,
    state: &State,
    call: &Function,
    function: &Function,
    arguments: MultiValue,
) -> Result<MultiValue, Thrown> {
    let mut all = MultiValue::from_iter([Lua_::Function(function.clone())]);
    all.extend(arguments);
    let mut results: MultiValue = call.call(all).map_err(|error| Thrown {
        message: error.to_string(),
        file: None,
        line: None,
    })?;
    match results.pop_front() {
        Some(Lua_::Boolean(true)) => Ok(results),
        _ => {
            let error = results.pop_front().unwrap_or(Lua_::Nil);
            let located = state.located.borrow_mut().take();
            let (file, line) =
                located.map_or((None, None), |(file, line)| (Some(file), Some(line)));
            Err(Thrown {
                message: error_message(lua, &error, file.as_deref()),
                file,
                line,
            })
        }
    }
}

/// The message of an error value: its text without the position Lua added, the
/// code and message of a data failure, or its type.
fn error_message(lua: &Lua, error: &Lua_, file: Option<&str>) -> String {
    let _ = lua;
    match error {
        Lua_::String(text) => {
            let text = text.to_string_lossy();
            match file {
                Some(file) => strip_position(file, &text).1,
                None => text,
            }
        }
        Lua_::Table(table) => {
            let field = |name: &str| table.raw_get::<Option<String>>(name).ok().flatten();
            match (field("code"), field("message")) {
                (Some(code), Some(message)) => format!("{code}: {message}"),
                (None, Some(message)) => message,
                _ => "an error that is a table without a message".to_owned(),
            }
        }
        Lua_::Error(error) => innermost(error),
        other => format!("an error that is {}", type_name(other)),
    }
}

/// The message of the innermost cause of a Rust error that crossed Lua.
fn innermost(error: &mlua::Error) -> String {
    match error {
        mlua::Error::CallbackError { cause, .. } => innermost(cause),
        mlua::Error::RuntimeError(message) => message.clone(),
        other => other.to_string(),
    }
}

/// `require(name)`: a module from the directory of the entry, once each.
fn require(lua: &Lua, state: &Rc<State>, call: &Function, name: &Lua_) -> mlua::Result<Lua_> {
    let (file, line) = caller(lua);
    let refuse = |message: String| -> ! {
        let mut failure =
            ScriptFailure::new("config_import_failed", state.phase.get().name(), message);
        failure.file = file.clone().or_else(|| Some(state.entry.clone()));
        failure.line = line;
        link::end(failure)
    };
    let name = match name {
        Lua_::String(text) => text.to_string_lossy(),
        other => refuse(format!(
            "require takes a module name, and it was given {}",
            type_name(other)
        )),
    };
    let segments: Vec<&str> = name.split('.').collect();
    let valid = segments.iter().all(|segment| {
        (1..=64).contains(&segment.len())
            && segment
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    });
    if !valid {
        refuse(format!(
            "the module name {name:?} is not one or more segments joined by dots, each of 1 to 64 \
             ASCII letters, digits, _ or -"
        ));
    }
    if segments[0] == "ravel" {
        refuse(format!(
            "the module name {name:?} begins with ravel, which Ravel reserves for its own helpers"
        ));
    }
    let mut path = state.directory.clone();
    for segment in &segments {
        path.push(segment);
    }
    path.set_extension("lua");
    let mut frame = ravel::host_frame(lua, state, "import");
    frame["path"] = json!(path.to_string_lossy());
    frame["from"] = json!(file.clone().unwrap_or_else(|| state.entry.clone()));
    let answer = match link::ask(&frame) {
        Ok(answer) => answer,
        Err(why) => refuse(format!("the module {name:?} could not be asked for: {why}")),
    };
    let Some(canonical) = answer
        .get("name")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        refuse(format!("the answer for the module {name:?} names no file"));
    };
    if let Some(value) = state.modules.borrow().get(&canonical) {
        return Ok(value.clone());
    }
    let chain = state.loading.borrow().clone();
    if chain.contains(&canonical) || answer.get("source").is_none_or(Value::is_null) {
        let mut cycle = chain.clone();
        cycle.push(canonical.clone());
        refuse(format!(
            "the module {name:?} requires itself through the cycle {}",
            cycle.join(" -> ")
        ));
    }
    let source = answer
        .get("source")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let chunk = match compile(lua, &canonical, &source) {
        Ok(chunk) => chunk,
        Err(failure) => link::end(*failure),
    };
    state.loading.borrow_mut().push(canonical.clone());
    let returned = located_call(lua, state, call, &chunk, MultiValue::new());
    state.loading.borrow_mut().pop();
    let value = match returned {
        Ok(values) => match values.into_iter().next() {
            None | Some(Lua_::Nil) => Lua_::Boolean(true),
            Some(value) => value,
        },
        Err(thrown) => link::end(thrown.failure(
            "config_import_failed",
            state.phase.get().name(),
            &format!("the module {name:?} raised an error"),
        )),
    };
    state.modules.borrow_mut().insert(canonical, value.clone());
    Ok(value)
}

/// The request as a record. The prompt is absent: Ravel places it.
fn request_record(lua: &Lua, state: &State, request: &Value) -> mlua::Result<Lua_> {
    let table = lua.create_table()?;
    for field in REQUEST_FIELDS {
        if *field == "limits" {
            continue;
        }
        if let Some(value) = request.get(*field).filter(|value| !value.is_null()) {
            table.raw_set(*field, convert::from_json(lua, &state.kit, value)?)?;
        }
    }
    let limits = ravel::record(
        lua,
        &state.kit,
        "limits",
        LIMIT_FIELDS,
        &state.bounds.to_json(),
    )?;
    table.raw_set("limits", limits)?;
    ravel::seal(lua, &state.kit, &table, "request", REQUEST_FIELDS)?;
    Ok(Lua_::Table(table))
}

/// Run `load_context`, send what it returned to the front, and take the
/// delivered context back.
fn load_context(
    lua: &Lua,
    state: &State,
    call: &Function,
    loader: &Function,
    request: &Lua_,
) -> Result<Lua_, Box<ScriptFailure>> {
    let returned = located_call(
        lua,
        state,
        call,
        loader,
        MultiValue::from_iter([request.clone()]),
    )
    .map_err(|thrown| {
        thrown.failure(
            "context_loader_failed",
            "context",
            "load_context raised an error",
        )
    })?;
    let value = returned.into_iter().next().unwrap_or(Lua_::Nil);
    let json = if value.is_nil() {
        return Err(at_entry(
            ScriptFailure::new(
                "context_invalid",
                "context",
                "load_context returned nil, which is no context",
            ),
            state,
        ));
    } else if state.kit.is_refusal(&value) {
        let Lua_::Table(refusal) = &value else {
            unreachable!("a refusal is a table")
        };
        routes::refused(&state.kit, refusal)
    } else {
        convert::to_json(&state.kit, &value, "context", Place::default()).map_err(|refused| {
            let mut failure = ScriptFailure::new("context_invalid", "context", refused.to_string());
            failure.path = Some(refused.path);
            at_entry(failure, state)
        })?
    };
    let size = serde_json::to_vec(&json).map_or(u64::MAX, |bytes| bytes.len() as u64);
    let frame = if size > state.bounds.context_bytes {
        json!({ "type": "context", "oversize": size })
    } else {
        json!({ "type": "context", "value": json })
    };
    let answer =
        link::ask(&frame).map_err(|why| ScriptFailure::new("worker_failed", "context", why))?;
    let delivered = answer.get("context").ok_or_else(|| {
        ScriptFailure::new(
            "worker_failed",
            "context",
            "the delivered frame has no context",
        )
    })?;
    convert::from_json(lua, &state.kit, delivered).map_err(|error| {
        Box::new(ScriptFailure::new(
            "worker_failed",
            "context",
            error.to_string(),
        ))
    })
}
