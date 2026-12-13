//! Read owner authority and inputs, evaluate the configuration script, validate its selection and resolve its program.

use std::path::Path;

use serde_json::{Map, Value};

use crate::authority::{self, ConfigEntry};
use crate::cancellation;
use crate::cli::SelectionArgs;
use crate::config::{self, Command};
use crate::config_worker::front as shared_front;
use crate::config_worker::front::{Admitted, Identity, Session};
use crate::config_worker::harness::{RunRecord, RunSetup};
use crate::config_worker::{Module, Read, Reply, ScriptFailure};
use crate::context::{self, Delivered, Measured, SourceBreach};
use crate::inputs::Inputs;
use crate::limits::{Bound, Limits, Origin};
use crate::program::{self, Executable};
use crate::refusal::{Diagnostics, EXIT_REFUSED, EXIT_WORKER, Failure, Refusal, Stage};
use crate::selection::{self, Texts};
use crate::settings::Settings;
use crate::skills::delivery::{self, Route, SkillDelivery};
use crate::skills::launch::Delivery;

#[derive(Debug)]
pub struct Choice {
    pub version: String,
    pub worker: Identity,
    pub elapsed: std::time::Duration,
    pub inputs: Inputs,
    pub entry: ConfigEntry,
    /// The command `select` returned, exactly.
    pub command: Command,
    /// The members of a version-3 routing notice, or `None` for a language
    /// whose notice keeps version 2 of Ravel 2.0.0.
    pub notice: Option<Version3>,
    /// The file its program resolved to.
    pub executable: Executable,
    /// The context selection saw, when there was one: a loader's result, or
    /// the caller's document, measured.
    pub context: Option<Delivered>,
    /// The entry first, then each module it imported, as measured.
    pub modules: Vec<Module>,
    /// Every measured read, with the phase that made it.
    pub reads: Vec<Read>,
    /// Every harness run, in order.
    pub runs: Vec<RunRecord>,
    /// The prepared directory delivery of a launch whose language keeps it,
    /// or `None` with
    /// delivery disabled.
    pub skills: Option<Delivery>,
    /// The skill delivery of a Lua launch, or `None` with an empty skill
    /// selection.
    pub delivery: Option<SkillDelivery>,
    pub diagnostics: Diagnostics,
    pub operational: Vec<String>,
}

/// What a version-3 routing notice adds to version 2
/// (`docs/specs/configuration-evaluation.md`, *Diagnostics, notices and results*).
#[derive(Debug)]
pub struct Version3 {
    pub directories: crate::adapters::opencode::Directories,
    /// `config.language`.
    pub language: &'static str,
    /// The members added to `selection`: the form of the route, and for a
    /// harness route its entry and its adapter.
    pub form: Map<String, Value>,
    /// `decision`: the kind, the outcome and the chosen name of a model-chosen
    /// route, or JSON `null`.
    pub decision: Value,
}

/// Resolve owner authority and inputs without evaluating any configuration script code.
pub struct Prepared {
    pub inputs: Inputs,
    pub entry: ConfigEntry,
    /// The prepared skill delivery, or `None` with delivery disabled.
    pub skills: Option<Delivery>,
}

/// Read the settings, the caller inputs and the entry. For an entry whose
/// language keeps the directory delivery, then resolve the skill sources and prepare the prompt, so that a skill refusal
/// comes before the worker and the result channel
/// (docs/specs/skill-discovery.md, "Ownership and order"). A Lua launch
/// resolves its skills after the evaluation instead
/// (docs/specs/skill-discovery.md, "The order of a Lua launch").
pub fn prepare(args: &SelectionArgs) -> Result<Prepared, Failure> {
    let home = std::env::var_os("HOME");
    // The language of the entry decides the version of `skills`, so the entry
    // comes first. When the entry refuses, the settings and the inputs still
    // refuse before it, in the order of Ravel 2.0.0.
    let found = std::env::current_dir()
        .ok()
        .map(|cwd| authority::resolve(args.config.as_deref(), &cwd, home.as_deref()));
    let lua = matches!(&found, Some(Ok(entry)) if entry.engine.reads_skill_form);
    let settings = if lua {
        Settings::read_lua(home.as_deref())?
    } else {
        Settings::read(home.as_deref())?
    };
    let inputs = Inputs::read(args, &settings)?;
    let entry = match found {
        Some(found) => found?,
        None => authority::resolve(args.config.as_deref(), &inputs.cwd, home.as_deref())?,
    };
    if lua {
        return Ok(Prepared {
            inputs,
            entry,
            skills: None,
        });
    }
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
    let evaluated = (entry.engine.choose)(inputs, entry, skills, setup);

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

/// Evaluate an entry of Lua in the Lua worker, judge its selection and resolve
/// the program (`docs/specs/lua-configuration.md`). The worker sends a route in
/// the command form with prompt places, in the harness form, or a refusal. The
/// prompt to deliver goes into the places, or through the adapter.
pub(crate) fn evaluate_and_resolve_lua(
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
    // A Lua launch delivers its skills after the evaluation, so the worker
    // and the first judgement see only the original prompt.
    debug_assert!(skills.is_none(), "a Lua launch resolves no directories");
    let original = inputs.prompt.text.clone();
    let plain = Texts::plain(&original);
    let mut judge =
        |value: Value, sources: Vec<Measured>| lua_context(value, sources, &inputs, &source);
    let reply_judge = |reply: &Reply| match reply {
        Reply::Selection { result, .. } => {
            selection::judge(result, &inputs.kind, &source, &inputs.directory, &plain).map(|_| ())
        }
        Reply::Failure(failure) => Err(lua_refusal(failure, &source, &inputs.kind, &inputs.limits)),
    };
    let evaluation = shared_front::evaluate(
        language,
        &Admitted {
            name: &entry.path,
            unreadable: &unreadable,
        },
        &lua_request(&inputs),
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
            return Err(refuse(lua_refusal(
                &failure,
                &source,
                &inputs.kind,
                &inputs.limits,
            )));
        }
    };
    let judged = selection::judge(&result, &inputs.kind, &source, &inputs.directory, &plain)
        .map_err(refuse)?;
    // After the evaluation: list the namespaces, check the skill selection,
    // capture what it names and build the delivery. Then place the prepared
    // prompt (docs/specs/skill-discovery.md, "The order of a Lua launch").
    let route = match (
        judged.form.get("harness").and_then(Value::as_str),
        judged.form.get("adapter").and_then(Value::as_str),
    ) {
        (Some(entry), Some(adapter)) => Route::Harness { entry, adapter },
        _ => Route::Command,
    };
    let home = std::env::var_os("HOME");
    let config_dir = Path::new(&entry.path)
        .parent()
        .expect("a canonical configuration entry has a parent");
    let delivered = delivery::deliver(
        home.as_deref().map(Path::new),
        &inputs.lua_skills,
        config_dir,
        &judged.skills,
        route,
        &original,
    )
    .map_err(refuse)?;
    let judged = match &delivered {
        None => judged,
        Some(delivered) => selection::judge(
            &result,
            &inputs.kind,
            &source,
            &inputs.directory,
            &Texts {
                prompt: &delivered.prompt,
                original: &original,
                preamble: &delivered.preamble,
                options: &delivered.options,
                shown_options: &delivered.shown_options,
            },
        )
        .map_err(refuse)?,
    };
    let (command, decision, form) = (judged.command, judged.decision, judged.form);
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
        notice: Some(Version3 {
            directories: judged.directories,
            language: "lua",
            form,
            decision,
        }),
        executable,
        context: evaluation.delivered.or(context),
        modules: evaluation.modules,
        reads: evaluation.reads,
        runs: evaluation.runs,
        skills: None,
        delivery: delivered,
        diagnostics,
        operational: evaluation.operational,
    })
}

/// The request of a Lua evaluation. It has no `prompt`, no `skills` and no
/// `schemaVersion`: Ravel places the prompt and delivers the skills after the
/// evaluation, and the configuration table declares its contract. The worker
/// adds `limits` from its own copy of the bounds.
fn lua_request(inputs: &Inputs) -> Value {
    let mut request = caller_request(inputs, None);
    if let Some(fields) = request.as_object_mut() {
        fields.remove("prompt");
        fields.remove("skills");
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
/// remedies, and a position becomes `LINE`. `kind` is the kind of the
/// request, which only `kind_not_routed` names.
pub(crate) fn lua_refusal(
    failure: &ScriptFailure,
    source: &str,
    kind: &str,
    limits: &Limits,
) -> Refusal {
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
                "add the kind {kind:?} to kinds in {file}, or give the configuration table an otherwise"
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
        _ => return shared_refusal(failure, source, limits, "the Lua worker"),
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

/// The refusal for a failure that the worker of any language reports: a host
/// call, a measured read, a budget, the worker itself or a code this front does
/// not know. A position in the entry becomes `LINE:COLUMN`.
pub(crate) fn shared_refusal(
    failure: &ScriptFailure,
    source: &str,
    limits: &Limits,
    worker: &str,
) -> Refusal {
    let file = failure.file.as_deref().unwrap_or(source);
    let position = match (failure.line, failure.column) {
        (Some(line), Some(column)) => Some(format!("{line}:{column}")),
        (Some(line), None) => Some(line.to_string()),
        _ => None,
    };
    match failure.code.as_str() {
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
            match (&failure.path, &position) {
                (Some(call), Some(position)) => refusal.location(format!("{call} at {position}")),
                (Some(call), None) => refusal.location(call),
                (None, Some(position)) => refusal.location(position),
                (None, None) => refusal,
            }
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
            match &position {
                Some(position) => refusal.location(format!("ravel::read_text at {position}")),
                None => refusal,
            }
        }
        "too_many_sources" => context::too_many_sources(limits, failure.actual.unwrap_or(0), file),
        "context_too_large" => {
            context::context_too_large(limits, failure.actual.unwrap_or(0), file, true)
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
            match (&failure.path, &position) {
                (Some(call), Some(position)) => refusal.location(format!("{call} at {position}")),
                (None, Some(position)) => refusal.location(position),
                _ => refusal,
            }
        }
        "harness_cleanup_failed" => Refusal::new(
            "harness_cleanup_failed",
            Stage::Evaluation,
            EXIT_WORKER,
            failure.message.clone(),
            "stop the named process and remove the named directory by hand, then retry; do \
                 not signal a process ID that may have been reused",
        )
        .source(file),
        "worker_failed" => Refusal::new(
            "worker_failed",
            Stage::Worker,
            EXIT_WORKER,
            failure.message.clone(),
            "reinstall ravel, and start the session again",
        )
        .source(file),
        "message_too_large" => config::message_too_large(failure.actual, source, limits),
        other => Refusal::new(
            "worker_failed",
            Stage::Worker,
            EXIT_WORKER,
            format!(
                "{worker} reported the code {other}, which this front does not know: {}",
                failure.message
            ),
            "reinstall ravel, and start the session again",
        )
        .source(file),
    }
}

/// The request of an evaluation: the fields of the caller, with the two that
/// the worker adds itself, `schemaVersion` and `limits`, left out. The request
/// of a Lua evaluation also leaves out `prompt`.
///
/// With delivery disabled, `prompt` holds the bytes of `originalPrompt` and
/// `skills` is null (`docs/specs/skill-discovery.md`, *Request and
/// configuration script*).
pub(crate) fn caller_request(inputs: &Inputs, skills: Option<&Delivery>) -> Value {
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
            lua_skills: Default::default(),
        };
        let request = caller_request(&inputs, None);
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
        let request = super::caller_request(&absent, None);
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
