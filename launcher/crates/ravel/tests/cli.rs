//! Actual command boundary: temporary Lua configuration scripts and fixture
//! processes only.
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

mod support;
use support::lua;

/// A route body that never returns. `string.find` backtracks through every
/// split of the subject, and the instruction hook never runs inside the C
/// function, so only the deadline or a signal ends the worker.
const NEVER_RETURNS: &str =
    "    string.find(string.rep(\"a\", 40), string.rep(\"a*\", 40) .. \"b\")";

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for path in ["home", "work", "tmp"] {
            fs::create_dir(root.join(path)).unwrap();
        }
        Self { _dir: dir, root }
    }
    fn front() -> PathBuf {
        PathBuf::from(option_env!("CARGO_BIN_EXE_ravel").unwrap_or("target/debug/ravel"))
    }
    fn command(&self) -> Command {
        let mut command = Command::new(Self::front());
        command
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("TMPDIR", self.root.join("tmp"))
            .env("PATH", "/usr/bin:/bin")
            .current_dir(self.root.join("work"));
        command
    }
    fn start(&self, config: &str, prompt: &str) -> Output {
        let path = self.root.join("policy.lua");
        fs::write(&path, config).unwrap();
        self.command()
            .args(["start-session", "--kind", "check", "--config"])
            .arg(path)
            .args(["--prompt", prompt])
            .output()
            .unwrap()
    }
    fn selecting(&self, script: &str, result: &str) -> String {
        self.selecting_with(script, &format!("{result:?}"), "", "")
    }

    /// A route to `/bin/sh` with `script`, the front, `result` and the prompt
    /// as its arguments. `result` is a Lua expression. `body` runs in the route
    /// function before it returns, and `extra` adds fields to the configuration
    /// table.
    fn selecting_with(&self, script: &str, result: &str, body: &str, extra: &str) -> String {
        let front = format!("{:?}", Self::front().to_str().unwrap());
        format!(
            r#"return {{
  contract = 1,
  version = "cli-test",
  kinds = {{}},
{extra}  otherwise = function(request, context)
{body}
    return {{ program = "/bin/sh",
      args = {{ "-c", {script:?}, "fixture", {front}, {result}, ravel.prompt }},
      provider = "fixture", model = "fixture", effort = "fixture", reason = "command seam" }}
  end,
}}
"#
        )
    }

    fn allow_barrier(&self) {
        let config = self.root.join("home/.config/ravel");
        fs::create_dir_all(&config).unwrap();
        fs::write(
            config.join("settings.json"),
            r#"{"harnesses":{"barrier":{"program":"/bin/sh"}},"budgets":{"harnessRuns":1}}"#,
        )
        .unwrap();
    }

    // The controller changes permissions after the route function begins,
    // then releases it. This preserves the fault boundary without ambient I/O
    // in Lua. Lua has no sleep, so the function waits about 20 ms between two
    // reads of the release file, on the clock of `ravel.remaining`. Its 256
    // measured reads then wait for several seconds.
    fn cleanup_fault(&self, closed_stdout: bool, setup: impl FnOnce()) -> Output {
        let release = self.root.join("work/release");
        fs::write(&release, "wait").unwrap();
        self.allow_barrier();
        let source = self.selecting_with(
            "exit 91",
            "\"unused\"",
            r#"    local barrier = ravel.run_harness { harness = "barrier", args = { "-c", ": > setup-ready" } }
    if barrier.status ~= "exited" or barrier.exitCode ~= 0 then error("barrier failed") end
    while ravel.read_text("release").text ~= "ready" do
      local start = ravel.remaining().ms
      repeat until start - ravel.remaining().ms >= 20
    end"#,
            "",
        );
        let config = self.root.join("owner/policy.lua");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, source).unwrap();
        let diagnostics = self.root.join("diagnostics");
        let mut command = self.command();
        command
            .args([
                "start-session",
                "--kind",
                "check",
                "--prompt",
                "caller",
                "--config",
            ])
            .arg(config)
            .stdout(std::process::Stdio::piped())
            .stderr(fs::File::create(&diagnostics).unwrap());
        if closed_stdout {
            command.stdout(fs::File::open("/dev/null").unwrap());
        }
        let mut child = command.spawn().unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        // The barrier run allocates its result channel in TMPDIR before it
        // starts. Wait until the run has removed that channel, so that the
        // fault below meets only the worker's own private directory.
        let settled = || {
            self.root.join("work/setup-ready").exists()
                && !fs::read_dir(self.root.join("tmp")).unwrap().any(|entry| {
                    entry
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .starts_with("ravel-session-")
                })
        };
        while !settled() {
            if child.try_wait().unwrap().is_some() || std::time::Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!(
                    "selection did not reach the fault barrier: {}",
                    fs::read_to_string(&diagnostics).unwrap()
                );
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        setup();
        fs::write(&release, "ready").unwrap();
        let mut output = child.wait_with_output().unwrap();
        output.stderr = fs::read(diagnostics).unwrap();
        output
    }
}

#[test]
fn every_start_session_option_prints_a_description() {
    let fixture = Fixture::new();
    let help = fixture
        .command()
        .args(["start-session", "--help"])
        .output()
        .unwrap();
    assert!(help.status.success());
    let text = String::from_utf8(help.stdout).unwrap();
    let options: Vec<&str> = text
        .lines()
        .skip_while(|line| *line != "Options:")
        .skip(1)
        .take_while(|line| !line.is_empty())
        .collect();
    assert!(options.len() > 10, "no option list found in: {text}");
    for line in options {
        // clap pads the flag column with two or more spaces, then the description.
        let described = line
            .trim_start()
            .split_once("  ")
            .is_some_and(|(_, description)| !description.trim().is_empty());
        assert!(described, "no description printed for: {line:?}");
    }
}

#[test]
fn two_verbs_help_version_and_no_compatibility_commands() {
    let fixture = Fixture::new();
    let help = fixture.command().arg("--help").output().unwrap();
    assert!(help.status.success());
    let text = String::from_utf8(help.stdout).unwrap();
    assert!(text.contains("start-session") && text.contains("end-session"));
    for verb in ["run", "exit", "inspect", "init", "record", "help"] {
        assert!(
            !fixture
                .command()
                .arg(verb)
                .output()
                .unwrap()
                .status
                .success(),
            "{verb}"
        );
    }
    let version = fixture.command().arg("--version").output().unwrap();
    assert_eq!(
        version.stdout,
        format!("ravel {}\n", env!("CARGO_PKG_VERSION")).into_bytes()
    );
}

#[test]
fn routed_result_is_exact_prompt_is_unchanged_and_child_stdout_is_separate() {
    for result in ["ordinary", "", "first\nsecond\n", "--help", "résultat 🪶"] {
        let fixture = Fixture::new();
        let script =
            r#"printf 'child output\n'; printf '%s' "$3" >&2; "$1" end-session -- "$2"; exit 7"#;
        let config = fixture.selecting(script, result);
        let prompt = "unaltered\n prompt 🪶 --help\n";
        let output = fixture.start(&config, prompt);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, result.as_bytes());
        let diagnostics = String::from_utf8(output.stderr).unwrap();
        assert!(diagnostics.contains("child output\n") && diagnostics.contains(prompt));
        assert_eq!(fs::read_dir(fixture.root.join("tmp")).unwrap().count(), 0);
    }
}

#[test]
fn refused_config_never_launches_and_unreported_exit_is_failure() {
    let fixture = Fixture::new();
    let refused = fixture.start(
        &lua::routed(
            r#"function(request, context)
    return ravel.refuse { code = "no_route", message = "no route", remedy = "choose a route" }
  end"#,
        ),
        "caller",
    );
    assert_eq!(refused.status.code(), Some(3));
    assert!(refused.stdout.is_empty());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("no_route"));
    let exit = fixture.start(&fixture.selecting("exit 0", "unused"), "caller");
    assert_eq!(exit.status.code(), Some(1));
    assert!(exit.stdout.is_empty());
    assert!(String::from_utf8_lossy(&exit.stderr).contains("without a result"));
}

#[test]
fn end_requires_one_result_and_live_inherited_context() {
    let fixture = Fixture::new();
    for args in [
        vec!["end-session"],
        vec!["end-session", "one", "two"],
        vec!["end-session", "value"],
    ] {
        let output = fixture.command().args(args).output().unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
    let output = fixture
        .command()
        .args(["end-session", "value"])
        .env("RAVEL_EXIT_FILE", fixture.root.join("lost/result"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn context_reads_params_choice_and_environment_grants_reach_config() {
    let fixture = Fixture::new();
    let file = fixture.root.join("work/data.json");
    fs::write(file, r#"{"answer":"from context"}"#).unwrap();
    fs::write(fixture.root.join("work/.ravel-choice"), "careful").unwrap();
    // The Lua contract has no write to standard error, so only the standard
    // output of the configuration is checked here.
    let config = fixture.selecting_with(
        r#""$1" end-session "$2""#,
        "context.facts.answer",
        r#"    for _, name in ipairs({ "RAVEL_EXIT_FILE", "HARNESS_DISPATCH_EXIT_FILE", "UNGRANTED" }) do
      local ok, failure = pcall(ravel.env, name)
      if ok or failure.code ~= "env_not_granted" then error("unexpected environment grant: " .. name) end
    end
    if ravel.env("TOKEN") ~= "granted" then error("no granted token") end
    local choice = ravel.read_text(".ravel-choice")
    if choice.text ~= "careful" then error("choice was not read") end
    if context.measured[1].via ~= "read_json" or context.measured[1].bytes ~= 25 then error("read not measured") end
    if request.params.profile ~= "exact\ntext" then error("parameters changed") end
    print("policy stdout")"#,
        r#"  load_context = function(request)
    local read = ravel.read_json("data.json")
    return { schemaVersion = 1, facts = read.value, sources = { read.source } }
  end,
"#,
    );
    let path = fixture.root.join("policy.lua");
    fs::write(&path, config).unwrap();
    let output = fixture
        .command()
        .args([
            "start-session",
            "--kind",
            "check",
            "--prompt",
            "same",
            "--config",
        ])
        .arg(path)
        .args(["--config-env", "TOKEN", "--param", "profile=exact\ntext"])
        .env("TOKEN", "granted")
        .env("UNGRANTED", "private")
        .env(
            "HARNESS_DISPATCH_EXIT_FILE",
            fixture.root.join("old-never-created"),
        )
        .env("RAVEL_EXIT_FILE", fixture.root.join("new-never-created"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"from context");
    let diagnostics = String::from_utf8(output.stderr).unwrap();
    assert!(diagnostics.contains("policy stdout"), "{diagnostics}");
    assert!(!fixture.root.join("old-never-created").exists());
    assert!(!fixture.root.join("new-never-created").exists());
}

#[test]
fn settings_bounds_and_discarded_storage_refuse_without_launching() {
    let fixture = Fixture::new();
    let config = fixture.root.join("home/.config/ravel");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("settings.json"), r#"{"contextBytes": 1}"#).unwrap();
    let source = fixture.selecting_with(
        "exit 0",
        "\"unused\"",
        "",
        "  load_context = function(request) return { schemaVersion = 1, facts = ravel.object() } end,\n",
    );
    let output = fixture.start(&source, "caller");
    assert_eq!(output.status.code(), Some(3));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("context_too_large"));
    fs::write(
        config.join("settings.json"),
        format!(r#"{{"stateDir":{:?}}}"#, fixture.root.join("records")),
    )
    .unwrap();
    let output = fixture.start(&source, "caller");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("settings_invalid"));
    assert!(!fixture.root.join("records").exists());
    fs::remove_file(config.join("settings.json")).unwrap();
    for name in [
        "RAVEL_EXIT_FILE",
        "HARNESS_DISPATCH_EXIT_FILE",
        "LD_PRELOAD",
    ] {
        let path = fixture.root.join("policy.lua");
        let output = fixture
            .command()
            .args([
                "start-session",
                "--kind",
                "check",
                "--prompt",
                "caller",
                "--config",
            ])
            .arg(path)
            .args(["--config-env", name])
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(2),
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn await_file(path: &std::path::Path) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !path.exists() {
        assert!(
            std::time::Instant::now() < deadline,
            "fixture never became ready: {}",
            path.display()
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[test]
fn cancellation_during_selection_launches_nothing_and_during_session_reaps_group() {
    use std::os::unix::process::ExitStatusExt as _;
    use std::process::Stdio;
    for selection in [true, false] {
        let fixture = Fixture::new();
        let marker = fixture.root.join("ready");
        let path = fixture.root.join("policy.lua");
        let config = if selection {
            fixture.allow_barrier();
            let ready = format!("echo ready > {marker:?}");
            fixture.selecting_with(
                "exit 0",
                "\"unused\"",
                &format!(
                    r#"    local barrier = ravel.run_harness {{ harness = "barrier", args = {{ "-c", {ready:?} }} }}
    if barrier.status ~= "exited" or barrier.exitCode ~= 0 then error("barrier failed") end
{NEVER_RETURNS}"#
                ),
                "",
            )
        } else {
            fixture.selecting(
                &format!("echo $$ > {marker:?}; while :; do sleep 1; done"),
                "unused",
            )
        };
        fs::write(&path, config).unwrap();
        let front = fixture
            .command()
            .args([
                "start-session",
                "--kind",
                "check",
                "--prompt",
                "caller",
                "--config",
            ])
            .arg(path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // Both markers are written by code reached from the active phase:
        // the barrier harness called by select, or the managed shell itself.
        await_file(&marker);
        let worker = if selection {
            Some(lua::worker_of(front.id()))
        } else {
            None
        };
        // SAFETY: signal only the PID of this fixture's live child.
        assert_eq!(unsafe { libc::kill(front.id() as i32, libc::SIGTERM) }, 0);
        let output = front.wait_with_output().unwrap();
        assert_eq!(output.status.signal(), Some(libc::SIGTERM));
        assert!(output.stdout.is_empty());
        assert_eq!(fs::read_dir(fixture.root.join("tmp")).unwrap().count(), 0);
        if let Some(worker) = worker {
            assert!(
                support::gone(worker),
                "selection worker survived cancellation"
            );
        }
        if !selection {
            let child: i32 = fs::read_to_string(marker).unwrap().trim().parse().unwrap();
            // SAFETY: signal zero checks whether the fixture process/group remains.
            assert_eq!(unsafe { libc::kill(child, 0) }, -1);
            assert_eq!(unsafe { libc::kill(-child, 0) }, -1);
        }
    }
}

#[test]
fn nested_command_context_is_isolated_and_first_result_wins() {
    let fixture = Fixture::new();
    let inner = fixture.root.join("inner.lua");
    let inner_config = fixture.selecting(
        r#""$1" end-session inner; "$1" end-session ignored"#,
        "unused",
    );
    fs::write(&inner, inner_config).unwrap();
    let script = r#"original=$RAVEL_EXIT_FILE; result=$("$1" start-session --kind check --config "$2" --prompt nested) || exit 91; [ "$original" = "$RAVEL_EXIT_FILE" ] || exit 92; "$1" end-session "$result|outer""#;
    let output = fixture.start(&fixture.selecting(script, inner.to_str().unwrap()), "outer");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"inner|outer");
    assert_eq!(fs::read_dir(fixture.root.join("tmp")).unwrap().count(), 0);
}

/// docs/specs/session-execution.md, "No confinement", and the row "Removed
/// confinement flags" of docs/specs/skill-discovery.md.
#[test]
fn withdrawn_confinement_flags_refuse_before_settings_and_a_prompt_word_is_caller_data() {
    let fixture = Fixture::new();
    // Settings that refuse when they are read, and an entry that refuses when
    // a worker evaluates it: the refusal must come before both.
    let settings = fixture.root.join("home/.config/ravel/settings.json");
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    fs::write(&settings, "{").unwrap();
    let config = fixture.root.join("policy.lua");
    fs::write(&config, lua::UNPARSED).unwrap();
    let launch = |flags: &[&str], json: bool| {
        let mut command = fixture.command();
        command
            .args(["start-session", "--kind", "check", "--prompt", "caller"])
            .arg("--config")
            .arg(&config)
            .args(flags);
        if json {
            command.arg("--json");
        }
        command.output().unwrap()
    };
    for (flags, input) in [
        (&["--confine"][..], "--confine"),
        (&["--runtime-read", "/bin/sh"][..], "--runtime-read"),
        (&["--runtime-read=/bin/sh"][..], "--runtime-read"),
        (&["--runtime-read"][..], "--runtime-read"),
        (&["--confine", "--runtime-read", "/bin/sh"][..], "--confine"),
        (
            &["--runtime-read", "/bin/sh", "--confine"][..],
            "--runtime-read",
        ),
        (&["--confine", "--confine"][..], "--confine"),
    ] {
        let output = launch(flags, true);
        assert_eq!(output.status.code(), Some(2), "{flags:?}");
        assert!(output.stdout.is_empty(), "{flags:?}");
        let document: serde_json::Value =
            serde_json::from_slice(&output.stderr).unwrap_or_else(|error| {
                panic!(
                    "{flags:?}: {error}: {}",
                    String::from_utf8_lossy(&output.stderr)
                )
            });
        let error = &document["error"];
        assert_eq!(error["code"], "confinement_withdrawn", "{flags:?}: {error}");
        assert_eq!(error["stage"], "cli", "{flags:?}: {error}");
        assert_eq!(error["exit"], 2, "{flags:?}: {error}");
        assert_eq!(error["input"], input, "{flags:?}: {error}");
        let remedy = error["remedy"].as_str().unwrap();
        for part in ["--confine", "--runtime-read", "sandbox", "Ravel 1.1"] {
            assert!(remedy.contains(part), "{flags:?}: {remedy}");
        }

        let text = launch(flags, false);
        assert_eq!(text.status.code(), Some(2), "{flags:?}");
        let text = String::from_utf8(text.stderr).unwrap();
        assert!(text.contains("confinement_withdrawn"), "{flags:?}: {text}");
        assert!(
            text.contains(&format!("input: {input}")),
            "{flags:?}: {text}"
        );
    }
    // No settings read, cache work, worker or result channel.
    assert!(!fixture.root.join("home/.cache").exists());
    assert_eq!(fs::read_dir(fixture.root.join("tmp")).unwrap().count(), 0);

    // The firing control: without the flags the same command reads the
    // settings, which refuse.
    let control = launch(&[], true);
    assert_eq!(control.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&control.stderr).contains("settings_invalid"),
        "{}",
        String::from_utf8_lossy(&control.stderr)
    );

    // A word that clap takes as the value of --prompt is caller data, and the
    // session launches with it as its prompt.
    fs::remove_file(&settings).unwrap();
    fs::write(
        fixture.root.join("selecting.lua"),
        fixture.selecting(r#""$1" end-session -- "$3""#, "unused"),
    )
    .unwrap();
    let output = fixture
        .command()
        .args(["start-session", "--kind", "check", "--config"])
        .arg(fixture.root.join("selecting.lua"))
        .args(["--prompt", "--confine"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"--confine");
}

#[test]
fn selection_deadline_stops_real_worker() {
    let fixture = Fixture::new();
    let config = fixture.root.join("policy.lua");
    fs::write(
        &config,
        fixture.selecting_with("exit 0", "\"unused\"", NEVER_RETURNS, ""),
    )
    .unwrap();
    let output = fixture
        .command()
        .args([
            "start-session",
            "--kind",
            "check",
            "--prompt",
            "caller",
            "--timeout-ms",
            "1000",
            "--config",
        ])
        .arg(config)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(124));
    assert!(output.stdout.is_empty());
    assert_eq!(fs::read_dir(fixture.root.join("tmp")).unwrap().count(), 0);
}

#[test]
fn unwritable_result_stdout_refuses_before_launch() {
    let fixture = Fixture::new();
    let output = fixture.cleanup_fault(true, || {});
    assert_eq!(output.status.code(), Some(5));
    let diagnostics = String::from_utf8(output.stderr).unwrap();
    assert!(diagnostics.contains("output_unavailable"), "{diagnostics}");
    assert!(!diagnostics.contains("starting provider"), "{diagnostics}");
    assert!(output.stdout.is_empty());
    assert_eq!(fs::read_dir(fixture.root.join("tmp")).unwrap().count(), 0);
}

#[test]
fn worker_private_cleanup_failure_blocks_admission() {
    use std::os::unix::fs::PermissionsExt as _;
    let fixture = Fixture::new();
    let output = fixture.cleanup_fault(false, || {
        fs::set_permissions(fixture.root.join("tmp"), fs::Permissions::from_mode(0o500)).unwrap();
    });
    // Uninjected fixture ownership removes physical debris after checking the
    // failed product cleanup; it does not replace that reported outcome.
    fs::set_permissions(fixture.root.join("tmp"), fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(output.status.code(), Some(5));
    assert!(output.stdout.is_empty());
    let text = String::from_utf8(output.stderr).unwrap();
    for report in [
        "worker_failed",
        "pid",
        "remove private directory",
        "ravel-worker.",
        "Permission denied",
        "retrying",
    ] {
        assert!(text.contains(report), "missing {report}: {text}");
    }
    assert!(!text.contains("starting provider"));
}

#[test]
#[ignore = "private CLI PTY subprocess"]
fn terminal_recovery_cli_role() {
    use std::os::unix::fs::PermissionsExt as _;
    if std::env::var_os("C4_CLI_ROLE").is_none() {
        return;
    }
    let tty = unsafe { libc::open(c"/dev/tty".as_ptr(), libc::O_RDWR | libc::O_CLOEXEC) };
    assert!(tty >= 0);
    let mut saved: libc::termios = unsafe { std::mem::zeroed() };
    assert_eq!(unsafe { libc::tcgetattr(tty, &mut saved) }, 0);
    let own = unsafe { libc::getpgrp() };
    for (name, interpreter, expected) in [
        ("missing", "/ravel-c4-no-interpreter", 127),
        ("denied", "private", 126),
    ] {
        let fixture = Fixture::new();
        let interpreter = if interpreter == "private" {
            let path = fixture.root.join("interpreter");
            fs::write(&path, "unexecutable interpreter").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
            path
        } else {
            PathBuf::from(interpreter)
        };
        let script = fixture.root.join("executable");
        fs::write(&script, format!("#!{}\n", interpreter.display())).unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
        let config = format!(
            r#"return {{ contract = 1, version = "C4-cli", kinds = {{}},
  otherwise = {{ program = {:?}, args = {{}}, provider = "fixture", model = "fixture", effort = "fixture", reason = "C4 real failed exec" }} }}"#,
            script.to_str().unwrap()
        );
        let output = fixture.start(&config, "C4 no model service");
        let foreground = unsafe { libc::tcgetpgrp(tty) };
        let mut after: libc::termios = unsafe { std::mem::zeroed() };
        let read_modes = unsafe { libc::tcgetattr(tty, &mut after) };
        // Independent fixture cleanup, including a broken subject's lost terminal.
        unsafe {
            let previous = libc::signal(libc::SIGTTOU, libc::SIG_IGN);
            assert_eq!(libc::tcsetpgrp(tty, own), 0);
            assert_eq!(libc::tcsetattr(tty, libc::TCSANOW, &saved), 0);
            assert_ne!(libc::signal(libc::SIGTTOU, previous), libc::SIG_ERR);
        }
        assert_eq!(read_modes, 0);
        assert_eq!(
            output.status.code(),
            Some(expected),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("cannot spawn"));
        assert_eq!(
            foreground, own,
            "public CLI failed exec did not recover foreground"
        );
        assert_eq!(after.c_lflag & !libc::PENDIN, saved.c_lflag & !libc::PENDIN);
        assert_eq!(fs::read_dir(fixture.root.join("tmp")).unwrap().count(), 0);
        eprintln!(
            "C4 public CLI {name}: real Lua configuration script, failed exec {expected}, empty stdout, foreground/modes restored, private directory removed"
        );
    }
    assert_eq!(unsafe { libc::close(tty) }, 0);
}

#[test]
fn terminal_recovery_public_cli_failed_exec() {
    use std::io::Read as _;
    use std::os::fd::{AsRawFd as _, FromRawFd as _};
    use std::os::unix::process::CommandExt as _;
    use std::process::Stdio;
    use std::time::{Duration, Instant};
    let (mut master, mut slave) = (-1, -1);
    assert_eq!(
        unsafe {
            libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        },
        0
    );
    let (mut master, slave) =
        unsafe { (fs::File::from_raw_fd(master), fs::File::from_raw_fd(slave)) };
    for fd in [master.as_raw_fd(), slave.as_raw_fd()] {
        assert_eq!(
            unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) },
            0
        );
    }
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "terminal_recovery_cli_role",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("C4_CLI_ROLE", "1")
        .stdin(slave.try_clone().unwrap())
        .stdout(slave.try_clone().unwrap())
        .stderr(Stdio::from(slave));
    // SAFETY: this child becomes the session leader of only this fresh PTY.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = command.spawn().unwrap();
    drop(command);
    let flags = unsafe { libc::fcntl(master.as_raw_fd(), libc::F_GETFL) };
    assert_eq!(
        unsafe { libc::fcntl(master.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK) },
        0
    );
    let until = Instant::now() + Duration::from_secs(20);
    let mut output = Vec::new();
    let status = loop {
        let mut buffer = [0; 4096];
        while let Ok(n) = master.read(&mut buffer) {
            if n == 0 {
                break;
            }
            output.extend_from_slice(&buffer[..n]);
        }
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= until {
            unsafe {
                libc::kill(-(child.id() as i32), libc::SIGKILL);
            }
            let _ = child.wait();
            panic!(
                "C4 public CLI PTY timed out: {}",
                String::from_utf8_lossy(&output)
            );
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let mut buffer = [0; 4096];
    while let Ok(n) = master.read(&mut buffer) {
        if n == 0 {
            break;
        }
        output.extend_from_slice(&buffer[..n]);
    }
    eprintln!("{}", String::from_utf8_lossy(&output));
    assert!(
        status.success(),
        "C4 public CLI: {status:?}: {}",
        String::from_utf8_lossy(&output)
    );
}
