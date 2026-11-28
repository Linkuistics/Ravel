//! A hostile or careless `config.lua` through the real `ravel start-session`
//! (`docs/specs/lua-configuration.md`, *The Lua worker* and *Bounds that a
//! script cannot catch*, and `docs/specs/configuration-evaluation.md`,
//! *Cancellation and deadlines*).
//!
//! Every hostile class keeps a control in its own test. The control runs the
//! same shape of script with a harmless amount of the hostile step, and Ravel
//! launches its route. So a refusal comes from the amount, and from the bound
//! that the test names.
//! `scripts/lua-bounds.mutants.sh` removes each safeguard in a scratch copy of
//! the sources, and the test named beside it must then fail.
//!
//! The binary also holds two other groups. One stops a Lua evaluation by its
//! deadline and by a signal. The other checks the protected paths of a skill
//! source with a Lua entry, as `docs/specs/skill-discovery.md` states in *Read
//! access and delegation*.

mod support;

use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::lua::{Recorded, SETTINGS, config, worker_of};
use support::{Run, Sandbox, gone, run, text, write};

fn sandbox() -> Sandbox {
    let sandbox = Sandbox::new();
    sandbox.settings(SETTINGS);
    sandbox
}

fn start(sandbox: &Sandbox, extra: &[&str]) -> Run {
    let mut args = vec!["--kind", "impl", "--json", "--prompt", "p"];
    args.extend_from_slice(extra);
    sandbox.run(&args)
}

/// The configuration table that routes `impl` to Claude Code, after `prelude`.
fn routed(prelude: &str) -> String {
    format!("{prelude}{}", config("    impl = claude,", ""))
}

/// The control: `source` ran to the end, and Ravel launched the harness.
fn launches(source: &str) -> Value {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    sandbox.personal_lua(source);
    let notice = start(&sandbox, &[]).report();
    assert!(
        claude.argv().is_some(),
        "the control did not launch the harness"
    );
    notice
}

/// The refusal that `run` must be, with no harness launched.
fn refused(run: &Run, exit: i32, code: &str, recorded: &Recorded) -> Value {
    let document = run.refusal(exit);
    assert_eq!(document["error"]["code"], code, "{document}");
    assert_eq!(document["error"]["exit"], exit, "{document}");
    assert_eq!(recorded.argv(), None, "a harness launched after a refusal");
    document["error"].clone()
}

/// `source` refused with `code` and exit 3, before any harness launched.
fn hostile(source: &str, code: &str) -> Value {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    sandbox.personal_lua(source);
    refused(&start(&sandbox, &[]), 3, code, &claude)
}

/// A breach of the instruction bound at `line`.
fn instruction_breach(source: &str, line: &str) {
    let error = hostile(source, "script_limit");
    assert_eq!(error["stage"], "evaluation", "{error}");
    assert_eq!(error["bound"]["name"], "instructions", "{error}");
    assert_eq!(error["bound"]["from"], "fixed", "{error}");
    assert_eq!(error["bound"]["instructions"], 100_000_000, "{error}");
    assert_eq!(error["location"], line, "{error}");
}

/// Nothing of Ravel's is left in the sandbox's private `TMPDIR`: no private
/// directory of the worker and no result channel. The recording fakes keep
/// their own records there, under other names.
fn assert_clean(sandbox: &Sandbox) {
    let left: Vec<_> = fs::read_dir(&sandbox.tmp)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("ravel-"))
        .collect();
    assert!(left.is_empty(), "left in TMPDIR: {left:?}");
}

#[test]
fn an_endless_loop_inside_pcall_breaches_the_instruction_bound() {
    launches(&routed(
        "pcall(function()\n  for i = 1, 1000 do end\nend)\n",
    ));
    instruction_breach(
        &routed("pcall(function()\n  while true do end\nend)\n"),
        "2",
    );
}

#[test]
fn an_endless_loop_in_a_coroutine_breaches_the_instruction_bound() {
    let wrapped = |body: &str| {
        routed(&format!(
            "local co = coroutine.wrap(function()\n  {body}\nend)\npcall(co)\n"
        ))
    };
    launches(&wrapped("for i = 1, 1000 do end"));
    instruction_breach(&wrapped("while true do end"), "2");
}

#[test]
fn an_endless_loop_in_a_close_handler_breaches_the_instruction_bound() {
    let closing = |body: &str| {
        routed(&format!(
            "pcall(function()\n  local guard <close> = setmetatable({{}}, {{ __close = function()\n    \
             {body}\n  end }})\n  error(\"boom\")\nend)\n"
        ))
    };
    launches(&closing("for i = 1, 1000 do end"));
    instruction_breach(&closing("while true do end"), "3");
}

#[test]
fn memory_grown_inside_pcall_ends_at_the_heap_bound_and_the_cli_reports_it() {
    let growing = |doubling: &str| {
        routed(&format!(
            "local text = \"x\"\npcall(function()\n  {doubling} do text = text .. text end\nend)\n"
        ))
    };
    launches(&growing("for i = 1, 10"));
    let error = hostile(&growing("while true"), "memory_limit");
    assert_eq!(error["stage"], "evaluation", "{error}");
    assert_eq!(error["bound"]["name"], "heap", "{error}");
    assert_eq!(error["bound"]["bytes"], 1024 * 1024 * 1024_u64, "{error}");
}

#[test]
fn a_finaliser_at_setmetatable_refuses_in_the_load_phase() {
    launches(&routed(
        "setmetatable({}, { __index = function() while true do end end })\n",
    ));
    let error = hostile(
        &routed("setmetatable({}, { __gc = function() while true do end end })\n"),
        "config_load_failed",
    );
    assert!(
        error["message"].as_str().unwrap().contains("__gc"),
        "{error}"
    );
    assert_eq!(error["location"], "1", "{error}");
}

#[test]
fn a_finaliser_added_after_setmetatable_never_runs_and_the_route_launches() {
    // Lua marks an object for finalisation only when `setmetatable` sees a
    // `__gc` field, so this finaliser is never marked. The weak table is the
    // firing control: an empty `probe` proves that the collector freed the
    // dropped table, so its finaliser had its chance.
    let prelude = r#"local probe = setmetatable({}, { __mode = "k" })
local function drop()
  local t = setmetatable({}, {})
  getmetatable(t).__gc = function() while true do end end
  probe[t] = true
end
drop()
for i = 1, 1250000 do
  local garbage = "a small string, one of many that make 100 MiB: " .. i
end
local freed = next(probe) == nil
"#;
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    sandbox.personal_lua(&format!(
        "{prelude}{}",
        config(
            "    impl = { claude, reason = freed and \"freed\" or \"held\" },",
            ""
        )
    ));
    let started = Instant::now();
    let notice = start(&sandbox, &["--timeout-ms", "20000"]).report();
    assert!(started.elapsed() < Duration::from_secs(20));
    assert_eq!(notice["selection"]["reason"], "freed", "{notice}");
    assert!(claude.argv().is_some());

    // The second control: a second `setmetatable` after the field was added
    // would mark the finaliser, and it refuses.
    let error = hostile(
        &routed(
            "local t = setmetatable({}, {})\ngetmetatable(t).__gc = function() while true do end end\n\
             setmetatable(t, getmetatable(t))\n",
        ),
        "config_load_failed",
    );
    assert!(
        error["message"].as_str().unwrap().contains("__gc"),
        "{error}"
    );
    assert_eq!(error["location"], "3", "{error}");
}

/// `--timeout-ms 1000` and the time a refusal may take: the bound, and then the
/// teardown, which the supervision keeps within two seconds.
const DEADLINE_MS: u64 = 1_000;

/// A route function that calls `string.find` with `count` optional repeats of
/// `a` before a `b` that never matches. The matcher backtracks through every
/// split of the subject, so the work grows exponentially with `count`, and the
/// hook never runs inside the C function.
fn pattern(count: usize) -> String {
    config(
        &format!(
            "    impl = function()\n      string.find(string.rep(\"a\", {count}), string.rep(\"a*\", \
             {count}) .. \"b\")\n      return claude\n    end,"
        ),
        "",
    )
}

/// A front evaluating `source` with `extra` arguments, with its output piped.
fn spawn(sandbox: &Sandbox, extra: &[&str]) -> Child {
    sandbox
        .command()
        .args(["start-session", "--kind", "impl", "--json", "--prompt", "p"])
        .args(extra)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

/// The last line of the error stream, as a refusal document.
fn last_line(stderr: &[u8]) -> Value {
    let stderr = String::from_utf8_lossy(stderr);
    serde_json::from_str(stderr.lines().last().expect("a refusal")).unwrap_or(Value::Null)
}

#[test]
fn a_pattern_that_never_yields_ends_at_the_deadline_and_the_worker_is_gone() {
    // The control: the same call with a short subject returns at once.
    let started = Instant::now();
    launches(&pattern(8));
    assert!(
        started.elapsed() < Duration::from_millis(DEADLINE_MS),
        "the control must return at once"
    );

    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    sandbox.personal_lua(&pattern(40));
    let started = Instant::now();
    let front = spawn(&sandbox, &["--timeout-ms", &DEADLINE_MS.to_string()]);
    let worker = worker_of(front.id());
    let output = front.wait_with_output().unwrap();
    let took = started.elapsed();
    assert_eq!(output.status.code(), Some(124), "{output:?}");
    let error = &last_line(&output.stderr)["error"];
    assert_eq!(error["code"], "selection_timeout", "{error}");
    assert_eq!(error["stage"], "evaluation", "{error}");
    assert!(
        took >= Duration::from_millis(DEADLINE_MS)
            && took < Duration::from_millis(DEADLINE_MS + 3_000),
        "took {took:?}"
    );
    assert!(gone(worker), "the worker {worker} survived the deadline");
    assert_eq!(claude.argv(), None);
    assert_clean(&sandbox);
}

#[test]
fn a_signal_during_a_lua_evaluation_kills_and_reaps_the_worker_and_launches_nothing() {
    for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        let sandbox = sandbox();
        let claude = sandbox.recording("claude");
        sandbox.personal_lua(&pattern(40));
        let front = spawn(&sandbox, &[]);
        let worker = worker_of(front.id());
        std::thread::sleep(Duration::from_millis(200));
        // The firing control of `gone` below: the worker runs before the signal.
        assert!(!gone(worker), "signal {signal}: no live worker to stop");
        let started = Instant::now();
        // SAFETY: the pid is this test's live front.
        assert_eq!(unsafe { libc::kill(front.id() as i32, signal) }, 0);
        let output = front.wait_with_output().unwrap();
        // The front raises the signal again once it has cleaned up.
        assert_eq!(output.status.signal(), Some(signal), "signal {signal}");
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("selection_cancelled"), "{stderr}");
        assert!(
            gone(worker),
            "signal {signal}: the worker {worker} survived"
        );
        assert_eq!(claude.argv(), None, "signal {signal}: a harness started");
        assert_clean(&sandbox);
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "signal {signal}"
        );
    }
}

/// The settings of a harness-run case: the sandbox harnesses, the harness
/// `runner` as the program `runner`, and a budget of one run.
fn run_settings(sandbox: &Sandbox, runner: &str) {
    let mut settings: Value = serde_json::from_str(SETTINGS).unwrap();
    settings["harnesses"][runner] = json!({ "program": runner });
    settings["budgets"] = json!({ "harnessRuns": 1 });
    sandbox.settings(&settings.to_string());
}

/// A route function that runs the harness `runner`, then routes to Claude Code.
fn running(runner: &str) -> String {
    config(
        &format!(
            "    impl = function()\n      ravel.run_harness {{ harness = \"{runner}\", args = ravel.array() }}\n      \
             return claude\n    end,"
        ),
        "",
    )
}

/// A harness for a harness run. It runs a child in the background, writes the
/// child's pid and then its own to `pids`, and waits for the child.
fn waiting_harness(sandbox: &Sandbox, name: &str, pids: &Path) {
    let script = sandbox.bin.join(name);
    write(
        &script,
        &format!("#!/bin/sh\nsleep 60 &\necho $! > {pids:?}\necho $$ >> {pids:?}\nwait\n"),
    );
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
}

/// The pids that `waiting_harness` wrote, once it wrote both.
fn await_pids(pids: &Path) -> Vec<i32> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(text) = fs::read_to_string(pids)
            && text.lines().count() == 2
        {
            return text.lines().map(|line| line.parse().unwrap()).collect();
        }
        assert!(Instant::now() < deadline, "no run started");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_stalled_harness_run_ends_at_the_deadline_with_its_descendants() {
    // The control: a harness that exits at once lets the route launch.
    {
        let sandbox = sandbox();
        let claude = sandbox.recording("claude");
        let quick = sandbox.bin.join("quick-agent");
        write(&quick, "#!/bin/sh\nexit 0\n");
        fs::set_permissions(&quick, fs::Permissions::from_mode(0o755)).unwrap();
        run_settings(&sandbox, "quick-agent");
        sandbox.personal_lua(&running("quick-agent"));
        start(&sandbox, &[]).report();
        assert!(claude.argv().is_some());
    }

    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    let pids = sandbox.root.join("stalling.pids");
    waiting_harness(&sandbox, "stalling-agent", &pids);
    run_settings(&sandbox, "stalling-agent");
    sandbox.personal_lua(&running("stalling-agent"));
    let started = Instant::now();
    let run = start(&sandbox, &["--timeout-ms", "1500"]);
    let error = refused(&run, 124, "selection_timeout", &claude);
    assert_eq!(error["stage"], "evaluation", "{error}");
    for pid in fs::read_to_string(&pids).unwrap().lines() {
        assert!(
            gone(pid.parse().unwrap()),
            "process {pid} of the run survived the deadline"
        );
    }
    assert!(started.elapsed() < Duration::from_secs(30));
    assert_clean(&sandbox);
}

#[test]
fn a_signal_during_a_harness_run_of_a_lua_evaluation_stops_the_run_and_its_child() {
    for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        let sandbox = sandbox();
        let claude = sandbox.recording("claude");
        let pids = sandbox.root.join("waiting.pids");
        waiting_harness(&sandbox, "waiting-agent", &pids);
        run_settings(&sandbox, "waiting-agent");
        sandbox.personal_lua(&running("waiting-agent"));
        let front = spawn(&sandbox, &[]);
        let processes = await_pids(&pids);
        // The firing control of `gone` below: both processes run before the
        // signal.
        for pid in &processes {
            assert!(!gone(*pid), "signal {signal}: process {pid} is not running");
        }
        let started = Instant::now();
        // SAFETY: the pid is this test's live front.
        assert_eq!(unsafe { libc::kill(front.id() as i32, signal) }, 0);
        let output = front.wait_with_output().unwrap();
        assert_eq!(output.status.signal(), Some(signal), "signal {signal}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("selection_cancelled"), "{stderr}");
        for pid in &processes {
            assert!(
                gone(*pid),
                "signal {signal}: process {pid} of the run survived"
            );
        }
        assert_eq!(claude.argv(), None, "signal {signal}: a harness started");
        assert_clean(&sandbox);
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "signal {signal}"
        );
    }
}

/// The sandbox settings with the configured skill sources `sources`, in
/// `skills` version 2 and without the installed sources.
fn skill_settings(sandbox: &Sandbox, sources: &[(&str, &Path)]) {
    let mut settings: Value = serde_json::from_str(SETTINGS).unwrap();
    let sources: Vec<Value> = sources
        .iter()
        .map(|(id, path)| json!({ "id": id, "type": "local", "path": path, "roots": ["."] }))
        .collect();
    settings["skills"] = json!({ "schemaVersion": 2, "defaults": false, "sources": sources });
    sandbox.settings(&settings.to_string());
}

/// A skill source at `path` with one skill, `x`.
fn source_at(path: &Path) -> PathBuf {
    write(&path.join("x/SKILL.md"), "x");
    path.to_owned()
}

/// A configuration that routes `impl` to the Claude Code fake and offers
/// every skill of `namespace`. A Lua launch captures only a source that its
/// skill selection names, so the selection reaches the protected path.
fn selecting(namespace: &str) -> String {
    config(
        "    impl = claude,",
        &format!("  available = {{ \"{namespace}:*\" }},\n"),
    )
}

/// `run` refused as `skill_access_unavailable` at the stage `skills`.
fn protected(run: &Run, name: &str, recorded: &Recorded) -> Value {
    let error = refused(run, 3, "skill_access_unavailable", recorded);
    assert_eq!(error["stage"], "skills", "{name}: {error}");
    error
}

#[test]
fn a_source_that_overlaps_the_directory_of_a_lua_entry_refuses() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    let configs = sandbox.root.join("configs");
    let entry = configs.join("config.lua");
    write(&entry, &selecting("a"));
    let inside = source_at(&configs.join("skills"));
    let entry = text(&entry);
    for (source, name) in [(&inside, "inside"), (&sandbox.root, "around")] {
        skill_settings(&sandbox, &[("a", source)]);
        let run = start(&sandbox, &["--config", &entry]);
        protected(&run, name, &claude);
    }
    // The control: the same source with the entry elsewhere launches.
    let elsewhere = sandbox.root.join("elsewhere/config.lua");
    write(&elsewhere, &selecting("a"));
    skill_settings(&sandbox, &[("a", &inside)]);
    let notice = start(&sandbox, &["--config", &text(&elsewhere)]).report();
    assert_eq!(notice["skills"]["sources"][0]["namespace"], "a", "{notice}");
    assert!(claude.argv().is_some());
}

#[test]
fn a_source_that_overlaps_the_default_configuration_or_the_cache_refuses_with_config_lua() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    sandbox.personal_lua(&selecting("pack"));
    let config = sandbox.home.join(".config/ravel");
    let alias = sandbox.root.join("alias");
    symlink(&config, &alias).unwrap();
    fs::create_dir_all(sandbox.home.join(".cache")).unwrap();
    for (path, name) in [
        (config.clone(), "the configuration directory"),
        (alias.clone(), "an alias of it"),
        (sandbox.home.join(".config"), "a parent of it"),
        (sandbox.home.clone(), "HOME"),
        (sandbox.home.join(".cache"), "a parent of the cache"),
    ] {
        skill_settings(&sandbox, &[("pack", &path)]);
        protected(&start(&sandbox, &[]), name, &claude);
    }
    // The control: a source outside every protected path launches.
    let outside = source_at(&sandbox.root.join("sources/pack"));
    skill_settings(&sandbox, &[("pack", &outside)]);
    start(&sandbox, &[]).report();
    assert!(claude.argv().is_some());
}

#[test]
fn a_source_that_holds_the_inherited_result_channel_refuses_with_config_lua() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    sandbox.personal_lua(&selecting("pack"));
    let source = source_at(&sandbox.root.join("sources/pack"));
    write(&source.join("channel/result"), "outer result");
    skill_settings(&sandbox, &[("pack", &source)]);
    let alias = sandbox.root.join("source-alias");
    symlink(&source, &alias).unwrap();
    for channel in [source.join("channel/result"), alias.join("channel/result")] {
        let mut launch = sandbox.command();
        launch
            .args(["start-session", "--kind", "impl", "--json", "--prompt", "p"])
            .env("RAVEL_EXIT_FILE", &channel);
        let error = protected(&run(&mut launch), "a launch", &claude);
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .contains("channel/result"),
            "{error}"
        );
    }
    // The control: without the inherited channel the same source launches.
    start(&sandbox, &[]).report();
    assert!(claude.argv().is_some());
}
