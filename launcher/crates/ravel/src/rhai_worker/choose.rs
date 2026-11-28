//! The Rhai path of the configuration evaluation: start the Rhai worker, judge
//! what it reports and resolve the program it selected
//! (`docs/specs/rhai-configuration.md`, *The Rhai worker*). The language
//! registry names [`evaluate_and_resolve`] as the evaluation of Rhai.

use serde_json::Value;

use crate::authority::ConfigEntry;
use crate::cancellation;
use crate::choice::{self, Choice};
use crate::config_worker::harness::RunSetup;
use crate::context::{self, Delivered, Measured};
use crate::inputs::Inputs;
use crate::limits::{Bound, Limits, Origin};
use crate::program;
use crate::refusal::{EXIT_REFUSED, EXIT_WORKER, Failure, Refusal, Stage};
use crate::skills::launch::Delivery;

use super::engine::SCHEMA_VERSION;
use super::front::{self, Admitted, Session};
use super::judge;
use super::{Limit, Reply, ScriptFailure};

/// How a report names the worker.
const WORKER: &str = "the Rhai worker";

/// Evaluate an entry in the Rhai worker, judge what it reports and resolve
/// the program it selected.
///
/// The worker reads no file, so the front reads the entry on its reader thread
/// and the source travels in the evaluate frame exactly as read. The context `select` receives is the caller's document
/// with its measurement attached, which only this side can measure.
pub fn evaluate_and_resolve(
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
    let program = front::executable()?;
    // The worker has no environment of its own. A grant is for `ravel::env`,
    // which reads the caller's environment.
    let launch = front::launch(&program, Vec::new());
    let mut judge =
        |value: Value, sources: Vec<Measured>| select_context(value, sources, &inputs, &source);
    // A refusal is part of the conversation, so retain it even when the later
    // worker reap or private-directory cleanup fails. Never resolve a program
    // until the supervisor has admitted the successful reply.
    let reply_judge = |reply: &Reply| match reply {
        Reply::Selection { result, .. } => {
            judge::judge_result(result.clone(), &inputs.kind, &source).map(|_| ())
        }
        Reply::Failure(failure) => Err(script_refusal(failure, &source, &inputs.limits)),
    };
    let evaluation = front::evaluate(
        &Admitted {
            name: &entry.path,
            unreadable: &unreadable,
        },
        &choice::caller_request(&inputs, skills.as_ref()),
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
            return Err(refuse(script_refusal(&failure, &source, &inputs.limits)));
        }
    };
    let command = judge::judge_result(result, &inputs.kind, &source).map_err(refuse)?;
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
        notice: None,
        executable,
        // What `load_context` returned, or else the caller's own document.
        context: evaluation.delivered.or(context),
        modules: evaluation.modules,
        reads: evaluation.reads,
        runs: evaluation.runs,
        skills,
        delivery: None,
        diagnostics,
        operational: evaluation.operational,
    })
}

/// Judge and measure the context that `load_context` returned. A result with a
/// `status` is no context: it is the configuration script's refusal, or it is malformed.
fn select_context(
    value: Value,
    sources: Vec<Measured>,
    inputs: &Inputs,
    source: &str,
) -> Result<Delivered, Refusal> {
    if let Some(fields) = value
        .as_object()
        .filter(|fields| fields.contains_key("status"))
    {
        return Err(judge::loader_refused(fields, &inputs.kind, source));
    }
    context::deliver(value, sources, true, &inputs.limits, source)
}

/// The refusal for a failure the Rhai worker reported. The code and stage are
/// the worker's, and a position in the entry becomes `LINE:COLUMN`.
fn script_refusal(failure: &ScriptFailure, source: &str, limits: &Limits) -> Refusal {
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
            judge::shape(source),
        ),
        "script_limit" | "memory_limit" => return limit_refusal(failure, file),
        _ => return choice::shared_refusal(failure, source, limits, WORKER),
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
/// `memory_limit`, naming the bound.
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
