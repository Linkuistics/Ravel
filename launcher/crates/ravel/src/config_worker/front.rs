//! The front side: launch the role of a configuration language through
//! `worker::supervise` and have it evaluate one entry.
//!
//! The API is small on purpose. [`evaluate`] takes the entry source, the request,
//! the [`Language`] of the worker and the launch description, and returns what
//! the judge needs: the [`Reply`](super::Reply), the identity of the worker, the
//! modules and reads it measured and the supervision reports. `choice` builds
//! the request and judges the reply.
//!
//! After the handshake the conversation moves to a Tokio current-thread runtime
//! (`serve`), which answers the host calls of the worker. The runtime is built
//! here and retired here, so none exists once the worker is stopped.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::harness::{RunRecord, RunSetup};
use super::host::{Host, Surroundings};
use super::reader::Reader;
use super::serve::{Judge, Served, Setup, serve};
use super::{BUILD_ID, Bounds, Module, PROTOCOL, Read, Reply};
use crate::context::{Delivered, Measured};
use crate::environment::Grants;
use crate::limits::Limits;
use crate::refusal::{Diagnostics, EXIT_WORKER, Failure, Refusal, Stage};
use crate::settings::Directory;
use crate::worker::{Bounded, Conversation, Launch, broken_for, receive_for, supervise};

const PACKAGE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The largest hello: a few short fields.
const HELLO_BYTES: usize = 4096;

/// What the front needs to know of a configuration language to launch its
/// worker and check its hello. The language registry holds one per evaluated
/// language.
#[derive(Clone, Copy, Debug)]
pub struct Language {
    /// How a report names the worker, such as "the Lua worker".
    pub worker: &'static str,
    /// The `arg0` that marks the role.
    pub arg0: &'static str,
    /// The remedy for a worker that cannot run or is not this front's pair. The
    /// worker is the front's own binary, so a mismatch means the file changed
    /// under the running process.
    pub rebuild: &'static str,
    /// The fields of the hello that name the language runtime: the field, the
    /// label a report gives it, and the value this front needs.
    pub runtime: &'static [(&'static str, &'static str, &'static str)],
    /// How a report names a string of the language, such as "a Lua string at
    /// the boundary".
    pub string: &'static str,
    /// The extension a module path takes when its import names none.
    pub module_extension: &'static str,
    /// Whether discovery reports the adapter of each harness entry.
    pub adapters: bool,
}

/// What the worker reported about itself in its hello.
#[derive(Debug)]
pub struct Identity {
    pub path: PathBuf,
    pub package_version: String,
    pub build_id: String,
    /// The runtime fields of the hello, as [`Language::runtime`] names them.
    pub runtime: Vec<(&'static str, String)>,
}

impl Identity {
    /// The `worker` object of the routing notice.
    pub fn to_json(&self) -> Value {
        let mut worker = serde_json::json!({
            "path": self.path, "version": self.package_version, "buildId": self.build_id,
        });
        for (field, value) in &self.runtime {
            worker[*field] = Value::from(value.as_str());
        }
        worker
    }
}

/// An entry the worker evaluated, and what supervising it left behind.
#[derive(Debug)]
pub struct Evaluated {
    pub worker: Identity,
    /// What the worker reported. Judging it is the caller's.
    pub reply: Reply,
    pub diagnostics: Diagnostics,
    pub operational: Vec<String>,
    /// From starting the worker to its reply.
    pub elapsed: Duration,
    /// The entry first, then each module in the order of its first import.
    pub modules: Vec<Module>,
    /// Every measured read that succeeded, in order.
    pub reads: Vec<Read>,
    /// Every harness run, in order, whether or not it started.
    pub runs: Vec<RunRecord>,
    /// The context a loader returned, as it was judged and measured.
    pub delivered: Option<Delivered>,
}

/// What the front knows about the evaluation beyond the entry and the request,
/// and what it needs to answer the host calls of the worker.
pub struct Session<'a> {
    /// The caller's working directory, which a relative read resolves against.
    pub cwd: &'a Path,
    /// The names of the caller's environment that `ravel::env` may read.
    pub grants: &'a Grants,
    /// The owner's harness entries, which discovery reports.
    pub directory: &'a Directory,
    /// The caller's `--context` document, which counts as a source.
    pub caller: Option<&'a Measured>,
    /// How a harness run is launched.
    pub setup: &'a RunSetup,
    /// Judges and measures the context that `load_context` returns.
    pub judge: &'a mut Judge<'a>,
    /// Judge the final reply before teardown can supersede its original refusal.
    /// Successful selection still requires the supervisor's admission receipt.
    pub reply_judge: &'a dyn Fn(&Reply) -> Result<(), Refusal>,
}

/// The program that is Ravel's own binary, as the role must be launched.
///
/// On Linux it is `/proc/self/exe`, which names the running image even after
/// the file was replaced. On macOS there is no such name, so it is the
/// canonical path of the executable, which names the file now at that path.
pub fn executable(language: &Language) -> Result<PathBuf, Refusal> {
    #[cfg(test)]
    if let Some(program) = super::fixtures::executable() {
        return Ok(program);
    }
    #[cfg(target_os = "linux")]
    {
        // Only the macOS lookup can fail, so only its refusal names the worker.
        let _ = language;
        Ok(PathBuf::from("/proc/self/exe"))
    }
    #[cfg(not(target_os = "linux"))]
    {
        std::env::current_exe()
            .and_then(std::fs::canonicalize)
            .map_err(|error| {
                Refusal::new(
                    "worker_missing",
                    Stage::Worker,
                    EXIT_WORKER,
                    format!(
                        "cannot find the ravel executable to launch {}: {error}",
                        language.worker
                    ),
                    language.rebuild,
                )
            })
    }
}

/// How to launch the role of `language` from `program`, with the whole
/// environment it gets.
pub fn launch<'a>(
    language: &Language,
    program: &'a Path,
    environment: Vec<(OsString, OsString)>,
) -> Launch<'a> {
    Launch {
        program,
        arg0: Some(OsStr::new(language.arg0)),
        environment,
        rebuild: language.rebuild,
        worker: language.worker,
    }
}

/// The entry the front admitted, which it reads itself.
pub struct Admitted<'a> {
    /// The canonical path of the entry, exactly as the failures name it.
    pub name: &'a str,
    /// The refusal for an entry that cannot be read, from what is wrong with it.
    pub unreadable: &'a dyn Fn(&str) -> Refusal,
}

/// Start the role, have it evaluate `entry` for `request`, and tear it down.
/// The reader thread reads the entry once the worker has started, so the whole
/// deadline covers it.
///
/// `request` holds `kind`, `prompt`, `cwd` and `params`, and may hold `taskFile`,
/// `taskId` and `context`. The worker adds `schemaVersion` and `limits` itself,
/// from its own copy of the bounds. `select_context` is the second argument of
/// `select`: the caller's document with its measurement attached. Without one,
/// `select` receives `request.context`. The whole evaluation counts from the start
/// of the worker, within the selection bound of `limits`.
pub fn evaluate(
    language: &Language,
    entry: &Admitted<'_>,
    request: &Value,
    select_context: Option<&Value>,
    launch: Launch<'_>,
    limits: &Limits,
    session: Session<'_>,
) -> Result<Evaluated, Failure> {
    run(
        language,
        entry,
        (request, select_context, false),
        launch,
        limits,
        session,
    )
}

/// Start the role, have it run the load phase of `entry` only, and tear it
/// down. The worker checks the configuration table and describes each route
/// value in an inspection document, which arrives as the result of the reply.
/// It calls no function of the table, so it receives no request and
/// no context (`docs/specs/lua-configuration.md`, *Inspection of a Lua
/// configuration*).
pub fn inspect(
    language: &Language,
    entry: &Admitted<'_>,
    launch: Launch<'_>,
    limits: &Limits,
    session: Session<'_>,
) -> Result<Evaluated, Failure> {
    let request = Value::Object(serde_json::Map::new());
    run(
        language,
        entry,
        (&request, None, true),
        launch,
        limits,
        session,
    )
}

fn run(
    language: &Language,
    entry: &Admitted<'_>,
    (request, select_context, inspect): (&Value, Option<&Value>, bool),
    launch: Launch<'_>,
    limits: &Limits,
    session: Session<'_>,
) -> Result<Evaluated, Failure> {
    let program = launch.program.to_owned();
    let bounds = Bounds::from_limits(limits);
    let supervised = supervise(launch, entry.name, limits, |channel, started| {
        converse(
            (language, &program),
            channel,
            entry,
            (request, select_context, inspect),
            &bounds,
            started,
            session,
        )
    })?;
    let (worker, served, elapsed) = supervised.decided;
    Ok(Evaluated {
        worker,
        reply: served.reply,
        diagnostics: supervised.diagnostics,
        operational: supervised.operational,
        elapsed,
        modules: served.modules,
        reads: served.reads,
        runs: served.runs,
        delivered: served.delivered,
    })
}

fn converse(
    (language, program): (&Language, &Path),
    mut channel: Bounded<'_>,
    entry: &Admitted<'_>,
    (request, select_context, inspect): (&Value, Option<&Value>, bool),
    bounds: &Bounds,
    started: Instant,
    session: Session<'_>,
) -> Result<(Identity, Served, Duration), Conversation> {
    let rebuild = language.rebuild;
    let hello = receive_for(
        &mut channel,
        language.worker,
        program,
        rebuild,
        false,
        HELLO_BYTES,
    )?;
    let identity = verify_hello(language, &hello, program).map_err(Conversation::Broken)?;

    let (stream, deadline, overflow) = channel.parts();
    let failed = |what: &str, error: &dyn std::fmt::Display| {
        broken_for(
            program,
            rebuild,
            format!("cannot start serving {}: {what}: {error}", language.worker),
        )
    };
    // The runtime takes the descriptor over in nonblocking mode, from a copy, so
    // that the supervision still holds the end it closes.
    let stream = stream
        .try_clone()
        .and_then(|copy| copy.set_nonblocking(true).map(|()| copy))
        .map_err(|error| failed("the channel", &error))?;
    let reader = Reader::start().map_err(|error| failed("the reader thread", &error))?;
    let Session {
        cwd,
        grants,
        directory,
        caller,
        setup,
        judge,
        reply_judge,
    } = session;
    let host = Host::new(
        reader,
        *bounds,
        deadline,
        Surroundings {
            cwd: cwd.to_owned(),
            grants: grants.clone(),
            directory: directory.clone(),
            caller: caller.cloned(),
            setup: setup.clone(),
            string: language.string,
            module_extension: language.module_extension,
            adapters: language.adapters,
        },
    );
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .map_err(|error| failed("the runtime", &error))?;
    let served = runtime.block_on(serve(
        stream,
        (deadline, overflow),
        Setup {
            program,
            worker: language.worker,
            rebuild,
            entry: entry.name,
            unreadable: entry.unreadable,
            request,
            select_context,
            bounds,
            inspect,
        },
        host,
        judge,
    ));
    // Every task is finished here, and the copy of the channel is closed.
    retire(runtime);
    let served = served?;
    reply_judge(&served.reply).map_err(Conversation::Refused)?;
    Ok((identity, served, started.elapsed()))
}

/// Drop `runtime` without waiting for a blocking task. Dropping it waits for
/// every one, with no limit, and the resolver of the HTTP client looks a host up
/// with `getaddrinfo` in a blocking task
/// (hyper-util 0.1.21, `client/legacy/connect/dns.rs`, `GaiResolver::call`). A
/// lookup that stalls would hold the Ravel CLI after a stop, when the call that
/// asked for it is long gone. The task cannot be stopped, so the thread is left
/// to the exit of the process.
///
/// <https://docs.rs/tokio/1/tokio/runtime/struct.Runtime.html#method.shutdown_background>
///
/// A task of the runtime itself is dropped at once either way. On the path to a
/// launch no blocking task exists, because no host call is in progress.
fn retire(runtime: tokio::runtime::Runtime) {
    runtime.shutdown_background();
}

pub(crate) fn verify_hello(
    language: &Language,
    hello: &Value,
    program: &Path,
) -> Result<Identity, Refusal> {
    let text = |field: &str| hello.get(field).and_then(Value::as_str).unwrap_or("absent");
    if hello.get("type").and_then(Value::as_str) != Some("hello") {
        return Err(Refusal::new(
            "protocol_error",
            Stage::Worker,
            EXIT_WORKER,
            format!(
                "{}'s first frame is not a hello: {}",
                language.worker,
                shown(hello)
            ),
            language.rebuild,
        )
        .source(program.to_string_lossy()));
    }
    let protocol = hello.get("protocol").and_then(Value::as_u64);
    let runtime_matches = language
        .runtime
        .iter()
        .all(|(field, _, value)| text(field) == *value);
    if protocol != Some(PROTOCOL)
        || text("packageVersion") != PACKAGE_VERSION
        || text("buildId") != BUILD_ID
        || !runtime_matches
    {
        let protocol = protocol.map_or_else(|| "absent".to_owned(), |p| p.to_string());
        let reported: String = language
            .runtime
            .iter()
            .map(|(field, label, _)| format!(", {label} {}", text(field)))
            .collect();
        let needed: String = language
            .runtime
            .iter()
            .map(|(_, label, value)| format!(", {label} {value}"))
            .collect();
        return Err(Refusal::new(
            "worker_identity_mismatch",
            Stage::Worker,
            EXIT_WORKER,
            format!(
                "{} {} is not this front's pair: it reports protocol {protocol}, \
                 package {}, build {}{reported}; this front needs protocol {PROTOCOL}, package \
                 {PACKAGE_VERSION}, build {BUILD_ID}{needed}",
                language.worker,
                program.display(),
                text("packageVersion"),
                text("buildId"),
            ),
            language.rebuild,
        )
        .source(program.to_string_lossy()));
    }
    Ok(Identity {
        path: program.to_owned(),
        package_version: PACKAGE_VERSION.to_owned(),
        build_id: BUILD_ID.to_owned(),
        runtime: language
            .runtime
            .iter()
            .map(|(field, _, value)| (*field, (*value).to_owned()))
            .collect(),
    })
}

/// A frame, abbreviated for an error message.
pub(super) fn shown(frame: &Value) -> String {
    let text = frame.to_string();
    match text.char_indices().nth(400) {
        Some((at, _)) => format!("{}… ({} bytes)", &text[..at], text.len()),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A runtime whose blocking pool is busy for `hold`, as `getaddrinfo` can be.
    fn busy_runtime(hold: Duration) -> tokio::runtime::Runtime {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let started = std::sync::Arc::new(std::sync::Barrier::new(2));
        let signal = std::sync::Arc::clone(&started);
        runtime.spawn_blocking(move || {
            signal.wait();
            std::thread::sleep(hold);
        });
        started.wait();
        runtime
    }

    #[test]
    fn retiring_the_runtime_does_not_wait_for_a_blocking_task() {
        let hold = Duration::from_millis(1500);

        // The control: dropping the runtime waits for the task, so this test
        // shows the wait that `retire` avoids.
        let runtime = busy_runtime(hold);
        let began = Instant::now();
        drop(runtime);
        assert!(
            began.elapsed() >= Duration::from_millis(1000),
            "a plain drop took {:?}",
            began.elapsed()
        );

        let runtime = busy_runtime(hold);
        let began = Instant::now();
        retire(runtime);
        assert!(
            began.elapsed() < Duration::from_millis(500),
            "retire took {:?}",
            began.elapsed()
        );
    }
}
