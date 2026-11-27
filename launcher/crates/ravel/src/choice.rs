//! Read owner authority and inputs, evaluate the configuration script, validate its selection and resolve its program.

use std::path::Path;

use serde_json::{Map, Value};

use crate::authority::{self, ConfigEntry};
use crate::cancellation;
use crate::cli::SelectionArgs;
use crate::config::{self, Command};
use crate::config_worker::front as shared_front;
use crate::config_worker::harness::{RunRecord, RunSetup};
use crate::context::{self, Delivered, Measured, SourceBreach};
use crate::inputs::Inputs;
use crate::languages::Engine;
use crate::limits::{Bound, Limits, Origin};
use crate::program::{self, Executable};
use crate::refusal::{Diagnostics, EXIT_REFUSED, EXIT_WORKER, Failure, Refusal, Stage};
use crate::rhai_worker::engine::SCHEMA_VERSION;
use crate::rhai_worker::front::{self as rhai_front, Admitted, Session};
use crate::rhai_worker::{Limit, Module, Read, Reply, ScriptFailure};
use crate::selection;
use crate::settings::Settings;
use crate::skills::launch::Delivery;

#[derive(Debug)]
pub struct Choice {
    pub version: String,
    pub worker: rhai_front::Identity,
    pub elapsed: std::time::Duration,
    pub inputs: Inputs,
    pub entry: ConfigEntry,
    /// The command `select` returned, exactly.
    pub command: Command,
    /// The `decision` member of a Lua notice: the kind, the outcome and the
    /// chosen name of a model-chosen route, or JSON `null`. A Rhai evaluation
    /// has `None`, and its notice has no such member.
    pub decision: Option<Value>,
    /// The file its program resolved to.
    pub executable: Executable,
    /// The context selection saw, when there was one: a loader's result, or
    /// the caller's document, measured.
    pub context: Option<Delivered>,
    /// The entry first, then each module it imported, as measured.
    pub modules: Vec<Module>,
    /// Every measured read of the Rhai path, with the phase that made it. (rhai)
    pub reads: Vec<Read>,
    /// Every harness run of the Rhai path, in order. (rhai)
    pub runs: Vec<RunRecord>,
    /// The prepared skill delivery, or `None` with delivery disabled.
    pub skills: Option<Delivery>,
    pub diagnostics: Diagnostics,
    pub operational: Vec<String>,
}

/// Resolve owner authority and inputs without evaluating any configuration script code.
pub struct Prepared {
    pub inputs: Inputs,
    pub entry: ConfigEntry,
    /// The prepared skill delivery, or `None` with delivery disabled.
    pub skills: Option<Delivery>,
}

/// Read the settings, the caller inputs and the entry, then resolve the skill
/// sources and prepare the prompt. A skill refusal comes before the worker
/// and the result channel
/// (docs/specs/skill-discovery.md, "Ownership and order").
pub fn prepare(args: &SelectionArgs) -> Result<Prepared, Failure> {
    let home = std::env::var_os("HOME");
    let settings = Settings::read(home.as_deref())?;
    let inputs = Inputs::read(args, &settings)?;
    let entry = authority::resolve(args.config.as_deref(), &inputs.cwd, home.as_deref())?;
    let config_dir = Path::new(&entry.path)
        .parent()
        .expect("a canonical configuration entry has a parent");
    let skills = crate::skills::launch::prepare(
        home.as_deref().map(Path::new),
        &settings,
        config_dir,
        &inputs.prompt.text,
    )?;
    Ok(Prepared {
        inputs,
        entry,
        skills,
    })
}

pub fn choose_prepared(prepared: Prepared, setup: &RunSetup) -> Result<Selected, Failure> {
    let Prepared {
        inputs,
        entry,
        skills,
    } = prepared;
    let source = entry.display();
    let evaluated = match entry.engine {
        Engine::Lua => evaluate_and_resolve_lua(inputs, entry, skills, setup),
        Engine::Rhai => evaluate_and_resolve_rhai(inputs, entry, skills, setup),
    };

    match evaluated {
        // The program is resolved, and the handlers stay: the caller decides
        // when a signal stops cancelling.
        Ok(choice) => match cancellation::received() {
            None => Ok(Selected { choice, source }),
            Some(signal) => Err(Failure::with_diagnostics(
                cancellation::refusal(signal, &source).report(
                    &choice.operational.join("\n"),
                    "inspect any reported worker operation before retrying",
                ),
                choice.diagnostics,
            )),
        },
        Err(failure) => Err(overruled(failure, &source)),
    }
}

/// A choice made while the evaluation's handlers are still installed: a
/// handled signal from here on is noted, and nothing yet acts on it.
pub struct Selected {
    pub choice: Choice,
    /// The configuration entry, as a cancellation names it.
    pub source: String,
}

/// A handled signal received before launch decides the outcome:
/// a refusal reached meanwhile is reported as the cancellation, with whatever
/// the configuration script printed.
pub fn overruled(failure: Failure, source: &str) -> Failure {
    match cancellation::received() {
        None => failure,
        Some(signal) => failure.cancelled_by(signal, source),
    }
}

/// Evaluate an entry of the Rhai path in the Rhai worker, judge what it
/// reports and resolve the program it selected. (rhai)
///
/// The worker reads no file, so the front reads the entry on its reader thread
/// and the source travels in the evaluate frame exactly as read. The context `select` receives is the caller's document
/// with its measurement attached, which only this side can measure.
fn evaluate_and_resolve_rhai(
    inputs: Inputs,
    entry: ConfigEntry,
    skills: Option<Delivery>,
    setup: &RunSetup,
) -> Result<Choice, Failure> {
    let source = entry.display();
    let unreadable = |what: &str| entry.admitted.unreadable(what);

    let context = inputs
        .context
        .as_ref()
        .map(|caller| {
            context::deliver(
                caller.value.clone(),
                vec![caller.measured.clone()],
                false,
                &inputs.limits,
                &caller.measured.name,
            )
        })
        .transpose()?;
    let program = rhai_front::executable()?;
    // The worker has no environment of its own. A grant is for `ravel::env`,
    // which reads the caller's environment.
    let launch = rhai_front::launch(&program, Vec::new());
    let mut judge =
        |value: Value, sources: Vec<Measured>| rhai_context(value, sources, &inputs, &source);
    // A refusal is part of the conversation, so retain it even when the later
    // worker reap or private-directory cleanup fails. Never resolve a program
    // until the supervisor has admitted the successful reply.
    let reply_judge = |reply: &Reply| match reply {
        Reply::Selection { result, .. } => {
            config::judge_result(result.clone(), &inputs.kind, &source).map(|_| ())
        }
        Reply::Failure(failure) => Err(script_refusal(
            failure,
            &source,
            &inputs.limits,
            "the Rhai worker",
        )),
    };
    let evaluation = rhai_front::evaluate(
        &Admitted {
            name: &entry.path,
            unreadable: &unreadable,
        },
        &rhai_request(&inputs, skills.as_ref()),
        context.as_ref().map(|delivered| &delivered.value),
        launch,
        &inputs.limits,
        Session {
            cwd: &inputs.cwd,
            grants: &inputs.grants,
            directory: &inputs.directory,
            caller: inputs.context.as_ref().map(|caller| &caller.measured),
            setup,
            judge: &mut judge,
            reply_judge: &reply_judge,
        },
    )?;
    let diagnostics = evaluation.diagnostics;
    let refuse = |refusal: Refusal| {
        let refusal = if evaluation.operational.is_empty() {
            refusal
        } else {
            refusal.report(
                &evaluation.operational.join("\n"),
                "inspect reported worker operations before retrying",
            )
        };
        Failure::with_diagnostics(refusal, diagnostics.clone())
    };

    let (version, result) = match evaluation.reply {
        Reply::Selection { version, result } => (version, result),
        Reply::Failure(failure) => {
            return Err(refuse(script_refusal(
                &failure,
                &source,
                &inputs.limits,
                "the Rhai worker",
            )));
        }
    };
    let command = config::judge_result(result, &inputs.kind, &source).map_err(refuse)?;
    cancellation::check(&source).map_err(refuse)?;
    let path = std::env::var_os("PATH");
    let executable = program::resolve(&command.program, &source, &inputs.cwd, path.as_deref())
        .map_err(refuse)?;

    Ok(Choice {
        version,
        worker: evaluation.worker,
        elapsed: evaluation.elapsed,
        inputs,
        entry,
        command,
        decision: None,
        executable,
        // What `load_context` returned, or else the caller's own document.
        context: evaluation.delivered.or(context),
        modules: evaluation.modules,
        reads: evaluation.reads,
        runs: evaluation.runs,
        skills,
        diagnostics,
        operational: evaluation.operational,
    })
}

/// Evaluate an entry of Lua in the Lua worker, judge its selection and resolve
/// the program (`docs/specs/lua-configuration.md`). The worker sends a route in
/// the command form with prompt places, in the harness form, or a refusal. The
/// prompt to deliver goes into the places, or through the adapter.
fn evaluate_and_resolve_lua(
    inputs: Inputs,
    entry: ConfigEntry,
    skills: Option<Delivery>,
    setup: &RunSetup,
) -> Result<Choice, Failure> {
    let source = entry.display();
    let unreadable = |what: &str| entry.admitted.unreadable(what);
    let language = &crate::lua_worker::front::LANGUAGE;
    let context = inputs
        .context
        .as_ref()
        .map(|caller| {
            context::deliver(
                caller.value.clone(),
                vec![caller.measured.clone()],
                false,
                &inputs.limits,
                &caller.measured.name,
            )
        })
        .transpose()?;
    let program = shared_front::executable(language)?;
    let launch = shared_front::launch(language, &program, Vec::new());
    let prompt = skills
        .as_ref()
        .map_or(inputs.prompt.text.clone(), |skills| skills.prompt.clone());
    let mut judge =
        |value: Value, sources: Vec<Measured>| lua_context(value, sources, &inputs, &source);
    let reply_judge = |reply: &Reply| match reply {
        Reply::Selection { result, .. } => {
            selection::judge(result, &inputs.kind, &source, &inputs.directory, &prompt).map(|_| ())
        }
        Reply::Failure(failure) => Err(lua_refusal(failure, &source, &inputs)),
    };
    let evaluation = shared_front::evaluate(
        language,
        &Admitted {
            name: &entry.path,
            unreadable: &unreadable,
        },
        &lua_request(&inputs, skills.as_ref()),
        context.as_ref().map(|delivered| &delivered.value),
        launch,
        &inputs.limits,
        Session {
            cwd: &inputs.cwd,
            grants: &inputs.grants,
            directory: &inputs.directory,
            caller: inputs.context.as_ref().map(|caller| &caller.measured),
            setup,
            judge: &mut judge,
            reply_judge: &reply_judge,
        },
    )?;
    let diagnostics = evaluation.diagnostics;
    let refuse = |refusal: Refusal| {
        let refusal = if evaluation.operational.is_empty() {
            refusal
        } else {
            refusal.report(
                &evaluation.operational.join("\n"),
                "inspect reported worker operations before retrying",
            )
        };
        Failure::with_diagnostics(refusal, diagnostics.clone())
    };
    let (version, result) = match evaluation.reply {
        Reply::Selection { version, result } => (version, result),
        Reply::Failure(failure) => return Err(refuse(lua_refusal(&failure, &source, &inputs))),
    };
    let judged = selection::judge(&result, &inputs.kind, &source, &inputs.directory, &prompt)
        .map_err(refuse)?;
    let (command, decision) = (judged.command, judged.decision);
    cancellation::check(&source).map_err(refuse)?;
    let path = std::env::var_os("PATH");
    let executable = program::resolve(&command.program, &source, &inputs.cwd, path.as_deref())
        .map_err(refuse)?;
    Ok(Choice {
        version,
        worker: evaluation.worker,
        elapsed: evaluation.elapsed,
        inputs,
        entry,
        command,
        decision: Some(decision),
        executable,
        context: evaluation.delivered.or(context),
        modules: evaluation.modules,
        reads: evaluation.reads,
        runs: evaluation.runs,
        skills,
        diagnostics,
        operational: evaluation.operational,
    })
}

/// The request of a Lua evaluation. It has no `prompt` and no `schemaVersion`:
/// Ravel places the prompt, and the configuration table declares its contract.
/// The worker adds `limits` from its own copy of the bounds.
fn lua_request(inputs: &Inputs, skills: Option<&Delivery>) -> Value {
    let mut request = rhai_request(inputs, skills);
    if let Some(fields) = request.as_object_mut() {
        fields.remove("prompt");
    }
    request
}

/// Judge the context that `load_context` returned. A refusal arrives in the
/// refused form of the selection document.
fn lua_context(
    value: Value,
    sources: Vec<Measured>,
    inputs: &Inputs,
    source: &str,
) -> Result<Delivered, Refusal> {
    if let Some(fields) = value
        .as_object()
        .filter(|fields| fields.get("status") == Some(&Value::from("refused")))
    {
        let text = |name: &str| {
            fields
                .get(name)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        return Err(Refusal::new(
            "config_refused",
            Stage::Context,
            EXIT_REFUSED,
            format!(
                "the configuration script {source} refused the selection in load_context: {}",
                text("message")
            ),
            text("remedy"),
        )
        .config_code(text("code"))
        .input(format!("--kind {}", inputs.kind))
        .source(source)
        .location("load_context"));
    }
    context::deliver(value, sources, true, &inputs.limits, source)
}

/// The refusal for a failure the Lua worker reported. The codes of the shared
/// specification keep their refusals. The codes of the Lua contract take Lua
/// remedies, and a position becomes `LINE`.
fn lua_refusal(failure: &ScriptFailure, source: &str, inputs: &Inputs) -> Refusal {
    let file = failure.file.as_deref().unwrap_or(source);
    let stage_of = |stage: &str| match stage {
        "load" => Stage::Load,
        "context" => Stage::Context,
        _ => Stage::Selection,
    };
    let (code, stage, remedy): (&'static str, Stage, String) = match failure.code.as_str() {
        "config_parse_failed" => (
            "config_parse_failed",
            Stage::Load,
            format!(
                "fix the syntax error in {file}, at the line the location names; a configuration \
                 script is Lua 5.5 text, never a binary chunk"
            ),
        ),
        "config_import_failed" => (
            "config_import_failed",
            stage_of(&failure.stage),
            format!(
                "fix {file}, or the module it requires: a module name is segments of ASCII \
                 letters, digits, _ or - joined by dots, the name lib.routes loads lib/routes.lua \
                 from the directory of the entry, a module is UTF-8 text of at most 1 MiB, at most \
                 64 modules load, none may require itself, and the chunk of each must run to its end"
            ),
        ),
        "config_load_failed" => (
            "config_load_failed",
            Stage::Load,
            format!(
                "fix the top level of {file} so that it runs to its end and returns the \
                 configuration table"
            ),
        ),
        "config_invalid" => (
            "config_invalid",
            Stage::Load,
            format!(
                "correct the named field in {file}: the configuration table holds contract = 1, a \
                 nonblank version and kinds, and optionally otherwise and load_context; a route \
                 holds exactly one of harness and program"
            ),
        ),
        "unsupported_version" => (
            "unsupported_version",
            Stage::Load,
            format!(
                "set contract = 1 in the configuration table of {file}; this release reads only the contract 1"
            ),
        ),
        "route_conflict" => (
            "route_conflict",
            stage_of(&failure.stage),
            format!(
                "in {file}, set the named field in the route itself, or remove it from all but one \
                 base; base routes nest at most 8 levels and never contain themselves"
            ),
        ),
        "kind_not_routed" => (
            "kind_not_routed",
            Stage::Selection,
            format!(
                "add the kind {:?} to kinds in {file}, or give the configuration table an otherwise",
                inputs.kind
            ),
        ),
        "selection_abstained" => (
            "selection_abstained",
            Stage::Selection,
            format!(
                "return a route value from the route function in {file} on every path; to \
                 decline, return ravel.refuse {{ code = …, message = …, remedy = … }}; ravel never \
                 picks a route for a configuration script that abstains"
            ),
        ),
        "selection_threw" => (
            "selection_threw",
            Stage::Selection,
            format!(
                "fix the route function in {file} so that it returns a route value on every path; \
                 to decline, return ravel.refuse {{ code = …, message = …, remedy = … }} rather \
                 than raising an error"
            ),
        ),
        "selection_malformed" => (
            "selection_malformed",
            Stage::Selection,
            format!(
                "return a route table, a function or a refusal from the route function in {file}; \
                 a route holds exactly one of harness and program, and a chain holds at most 16 \
                 functions"
            ),
        ),
        "context_loader_failed" => (
            "context_loader_failed",
            Stage::Context,
            format!(
                "fix load_context in {file}, or supply what it requires; a loader that fails \
                 fails the whole selection, and nothing is selected without its context"
            ),
        ),
        "context_invalid" => (
            "context_invalid",
            Stage::Context,
            format!(
                "return plain data from load_context in {file}: tables with string keys or with \
                 the keys 1 to n, strings, finite numbers, booleans and ravel.null, nested at most \
                 100 levels; mark an empty table with ravel.array() or ravel.object()"
            ),
        ),
        // The worker writes the remedy of a decision, because it names the
        // outcome and the setting to change, or the part an adapter cannot write.
        "decision_failed" => (
            "decision_failed",
            Stage::Selection,
            failure.remedy.clone().unwrap_or_else(|| {
                format!("give the decision in {file} a fallback, or change the setting that the outcome names")
            }),
        ),
        "route_unsupported" => (
            "route_unsupported",
            Stage::Selection,
            failure.remedy.clone().unwrap_or_else(|| {
                format!("route the deciding model in {file} to a harness entry with an adapter")
            }),
        ),
        "script_limit" | "memory_limit" => return lua_limit_refusal(failure, file),
        _ => return script_refusal(failure, source, &inputs.limits, "the Lua worker"),
    };
    let refusal =
        Refusal::new(code, stage, EXIT_REFUSED, failure.message.clone(), remedy).source(file);
    match (failure.line, &failure.path) {
        (Some(line), _) => refusal.location(line.to_string()),
        (None, Some(path)) => refusal.location(path),
        (None, None) => refusal,
    }
}

/// The refusal for the instruction bound or the heap of the Lua worker.
fn lua_limit_refusal(failure: &ScriptFailure, file: &str) -> Refusal {
    let Some((name, unit, value)) = failure.bound.as_deref().and_then(crate::lua_worker::bound)
    else {
        return Refusal::new(
            "worker_failed",
            Stage::Worker,
            EXIT_WORKER,
            format!(
                "the Lua worker reported {} without a bound this front knows: {}",
                failure.code, failure.message
            ),
            "reinstall ravel, and start the session again",
        )
        .source(file);
    };
    let (code, advice): (&'static str, &str) = if failure.code == "memory_limit" {
        (
            "memory_limit",
            "make the configuration script hold less at one time; the worker ends at 1 GiB of heap",
        )
    } else {
        (
            "script_limit",
            "make the configuration script do less: it runs at most 100,000,000 Lua instructions, \
             and neither pcall nor a coroutine can raise or escape the bound",
        )
    };
    let refusal = Refusal::new(
        code,
        Stage::Evaluation,
        EXIT_REFUSED,
        failure.message.clone(),
        advice,
    )
    .source(file)
    .bound(Bound {
        name,
        unit,
        value,
        origin: Origin::Fixed,
    });
    match failure.line {
        Some(line) => refusal.location(line.to_string()),
        None => refusal,
    }
}

/// Judge and measure the context that `load_context` returned. A result with a
/// `status` is no context: it is the configuration script's refusal, or it is malformed. (rhai)
fn rhai_context(
    value: Value,
    sources: Vec<Measured>,
    inputs: &Inputs,
    source: &str,
) -> Result<Delivered, Refusal> {
    if let Some(fields) = value
        .as_object()
        .filter(|fields| fields.contains_key("status"))
    {
        return Err(config::loader_refused(fields, &inputs.kind, source));
    }
    context::deliver(value, sources, true, &inputs.limits, source)
}

/// The refusal for a failure the Rhai worker reported. The code and stage are
/// the worker's, and a position in the entry becomes `LINE:COLUMN`. (rhai)
fn script_refusal(failure: &ScriptFailure, source: &str, limits: &Limits, worker: &str) -> Refusal {
    let file = failure.file.as_deref().unwrap_or(source);
    let position = match (failure.line, failure.column) {
        (Some(line), Some(column)) => Some(format!("{line}:{column}")),
        (Some(line), None) => Some(line.to_string()),
        _ => None,
    };
    let (code, stage, remedy): (&'static str, Stage, String) = match failure.code.as_str() {
        "config_parse_failed" => (
            "config_parse_failed",
            Stage::Load,
            format!("fix the syntax error in {file}, at the line and column the location names"),
        ),
        "config_import_failed" => (
            "config_import_failed",
            Stage::Load,
            format!(
                "fix {file}, or the module it imports: a module is a regular UTF-8 file of at \
                 most 1 MiB, at most 64 modules load, none may import itself, and the top level \
                 of each must run to its end"
            ),
        ),
        "context_loader_failed" => (
            "context_loader_failed",
            Stage::Context,
            format!(
                "fix load_context in {file}, or supply what it requires; a loader that fails \
                 fails the whole selection, and nothing is selected without its context"
            ),
        ),
        "context_invalid" => (
            "context_invalid",
            Stage::Context,
            format!(
                "return plain data from load_context in {file}: maps, arrays, strings, finite \
                 numbers, booleans and `()`, nested at most 100 levels"
            ),
        ),
        "host_request_invalid" => {
            let stage = match failure.stage.as_str() {
                "load" => Stage::Load,
                "context" => Stage::Context,
                _ => Stage::Selection,
            };
            let refusal = Refusal::new(
                "host_request_invalid",
                stage,
                EXIT_REFUSED,
                failure.message.clone(),
                format!("correct the call in {file}, at the line and column the location names"),
            )
            .source(file);
            // The location names the function, the field and the line.
            return match (&failure.path, &position) {
                (Some(call), Some(position)) => refusal.location(format!("{call} at {position}")),
                (Some(call), None) => refusal.location(call),
                (None, Some(position)) => refusal.location(position),
                (None, None) => refusal,
            };
        }
        "source_too_large" => {
            let budget = limits.context.value;
            let name = failure.source.clone().unwrap_or_else(|| source.to_owned());
            let (limit, from, requested) = match failure.max_bytes {
                Some(max) if max > budget => (budget, limits.context.origin, Some(max)),
                Some(max) => (max, Origin::Set("max_bytes"), None),
                None => (limits.source.value, limits.source.origin, None),
            };
            let refusal = context::source_too_large(
                limits,
                &SourceBreach {
                    name,
                    limit,
                    from,
                    actual: failure.actual,
                    requested,
                },
                file,
            );
            return match &position {
                Some(position) => refusal.location(format!("ravel::read_text at {position}")),
                None => refusal,
            };
        }
        "too_many_sources" => {
            return context::too_many_sources(limits, failure.actual.unwrap_or(0), file);
        }
        "context_too_large" => {
            return context::context_too_large(limits, failure.actual.unwrap_or(0), file, true);
        }
        "harness_budget_exhausted" => {
            let refusal = Refusal::new(
                "harness_budget_exhausted",
                Stage::Evaluation,
                EXIT_REFUSED,
                failure.message.clone(),
                "raise budgets.harnessRuns in the owner settings, up to 16, or make the configuration script \
                 run fewer harnesses; a script reads what remains with ravel::remaining() and \
                 cannot raise the budget or catch this refusal",
            )
            .source(file)
            .bound(limits.budgets.bounds()[0]);
            return match (&failure.path, &position) {
                (Some(call), Some(position)) => refusal.location(format!("{call} at {position}")),
                (None, Some(position)) => refusal.location(position),
                _ => refusal,
            };
        }
        "harness_cleanup_failed" => {
            return Refusal::new(
                "harness_cleanup_failed",
                Stage::Evaluation,
                EXIT_WORKER,
                failure.message.clone(),
                "stop the named process and remove the named directory by hand, then retry; do \
                 not signal a process ID that may have been reused",
            )
            .source(file);
        }
        "worker_failed" => {
            return Refusal::new(
                "worker_failed",
                Stage::Worker,
                EXIT_WORKER,
                failure.message.clone(),
                "reinstall ravel, and start the session again",
            )
            .source(file);
        }
        "config_invalid" => (
            "config_invalid",
            Stage::Validation,
            format!(
                "define `export const SCHEMA_VERSION = {SCHEMA_VERSION};`, a nonblank \
                 `export const VERSION` and `fn select(request, context)` in {file}"
            ),
        ),
        "unsupported_version" => (
            "unsupported_version",
            Stage::Validation,
            format!(
                "set `export const SCHEMA_VERSION = {SCHEMA_VERSION};` in {file}, and read \
                 `request.originalPrompt` wherever the script analyses the task; \
                 `request.prompt` is the text to deliver to the harness. This release \
                 reads only {SCHEMA_VERSION}"
            ),
        ),
        "selection_threw" => (
            "selection_threw",
            Stage::Selection,
            format!(
                "fix select in {file} so that it returns a result on every path; to decline, \
                 return #{{ status: \"refused\", code, message, remedy }} rather than raising"
            ),
        ),
        "selection_malformed" => (
            "selection_malformed",
            Stage::Selection,
            config::shape(source),
        ),
        "script_limit" | "memory_limit" => return limit_refusal(failure, file),
        "message_too_large" => {
            return config::message_too_large(failure.actual, source, limits);
        }
        other => {
            return Refusal::new(
                "worker_failed",
                Stage::Worker,
                EXIT_WORKER,
                format!(
                    "{worker} reported the code {other}, which this front does not know: {}",
                    failure.message
                ),
                "reinstall ravel, and start the session again",
            )
            .source(file);
        }
    };
    let refusal =
        Refusal::new(code, stage, EXIT_REFUSED, failure.message.clone(), remedy).source(file);
    match (&position, &failure.path) {
        (Some(position), _) => refusal.location(position),
        (None, Some(path)) => refusal.location(path),
        (None, None) => refusal,
    }
}

/// The refusal for an engine limit or the worker heap: `script_limit` or
/// `memory_limit`, naming the bound. (rhai)
fn limit_refusal(failure: &ScriptFailure, file: &str) -> Refusal {
    let limit = failure.bound.as_deref().and_then(Limit::from_name);
    let (code, advice): (&'static str, &str) = if failure.code == "memory_limit" {
        (
            "memory_limit",
            "make the configuration script hold less at one time; the worker ends at 1 GiB of heap",
        )
    } else {
        (
            "script_limit",
            "make the configuration script do less: the engine limits are fixed, and a script cannot raise one",
        )
    };
    let Some(limit) = limit else {
        return Refusal::new(
            "worker_failed",
            Stage::Worker,
            EXIT_WORKER,
            format!(
                "the Rhai worker reported {} without a bound this front knows: {}",
                failure.code, failure.message
            ),
            "reinstall ravel, and start the session again",
        )
        .source(file);
    };
    let refusal = Refusal::new(
        code,
        Stage::Evaluation,
        EXIT_REFUSED,
        failure.message.clone(),
        advice,
    )
    .source(file)
    .bound(Bound {
        name: limit.name(),
        unit: limit.unit(),
        value: limit.value(),
        origin: Origin::Fixed,
    });
    match (failure.line, failure.column) {
        (Some(line), Some(column)) => refusal.location(format!("{line}:{column}")),
        (Some(line), None) => refusal.location(line.to_string()),
        _ => refusal,
    }
}

/// The request of the Rhai path: the fields of the caller, with the two that
/// the worker adds itself, `schemaVersion` and `limits`, left out. (rhai)
///
/// With delivery disabled, `prompt` holds the bytes of `originalPrompt` and
/// `skills` is null (`docs/specs/skill-discovery.md`, *Request and
/// configuration script*).
fn rhai_request(inputs: &Inputs, skills: Option<&Delivery>) -> Value {
    let mut request = Map::new();
    request.insert("kind".into(), inputs.kind.clone().into());
    request.insert("originalPrompt".into(), inputs.prompt.text.clone().into());
    let prompt = skills.map_or(&inputs.prompt.text, |skills| &skills.prompt);
    request.insert("prompt".into(), prompt.clone().into());
    request.insert("cwd".into(), inputs.cwd.to_string_lossy().into());
    let params: Map<String, Value> = inputs
        .params
        .iter()
        .map(|(name, value)| (name.clone(), value.clone().into()))
        .collect();
    request.insert("params".into(), params.into());
    if let Some(task_file) = &inputs.task_file {
        request.insert("taskFile".into(), task_file.clone().into());
    }
    if let Some(task_id) = &inputs.task_id {
        request.insert("taskId".into(), task_id.clone().into());
    }
    if let Some(context) = &inputs.context {
        request.insert("context".into(), context.value.clone());
    }
    request.insert(
        "skills".into(),
        skills.map_or(Value::Null, Delivery::request),
    );
    Value::Object(request)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::context::{CallerContext, Measured};
    use crate::inputs::{Prompt, PromptSource};

    #[test]
    fn the_request_carries_the_prompt_and_every_parameter_beside_the_caller_data() {
        let inputs = Inputs {
            kind: "impl".to_owned(),
            cwd: PathBuf::from("/work"),
            task_file: Some("/work/task.md".to_owned()),
            task_id: Some("T-1".to_owned()),
            params: [("repo", "/work"), ("session_name", "a b\n")]
                .map(|(name, value)| (name.to_owned(), value.to_owned()))
                .into(),
            prompt: Prompt {
                text: "the prompt text\n".to_owned(),
                source: PromptSource::File(PathBuf::from("/work/prompt.md")),
            },
            context: Some(CallerContext {
                value: serde_json::json!({ "schemaVersion": 1, "facts": {} }),
                measured: Measured {
                    name: "/work/context.json".to_owned(),
                    via: "--context".to_owned(),
                    bytes: 32,
                    sha256: "0".repeat(64),
                },
            }),
            limits: Limits::read(None, None, &crate::settings::Settings::default()).unwrap(),
            grants: crate::environment::Grants::default(),
            directory: crate::settings::Directory::default(),
        };
        let request = rhai_request(&inputs, None);
        assert_eq!(
            request,
            serde_json::json!({
                "kind": "impl", "originalPrompt": "the prompt text\n",
                "prompt": "the prompt text\n", "cwd": "/work",
                "params": { "repo": "/work", "session_name": "a b\n" },
                "taskFile": "/work/task.md", "taskId": "T-1",
                "context": { "schemaVersion": 1, "facts": {} }, "skills": null,
            })
        );
        let absent = Inputs {
            task_file: None,
            task_id: None,
            params: Default::default(),
            context: None,
            ..inputs
        };
        let request = super::rhai_request(&absent, None);
        // The order of keys is the order of insertion when a crate turns on
        // serde_json's `preserve_order`, so the keys are compared as a set.
        let mut keys = request.as_object().unwrap().keys().collect::<Vec<_>>();
        keys.sort();
        assert_eq!(
            keys,
            [
                "cwd",
                "kind",
                "originalPrompt",
                "params",
                "prompt",
                "skills"
            ]
        );
        assert_eq!(request["params"], serde_json::json!({}));
        assert_eq!(request["prompt"], "the prompt text\n");
        assert_eq!(request["originalPrompt"], request["prompt"]);
        assert_eq!(request["skills"], Value::Null);
    }
}
