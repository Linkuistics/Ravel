//! `ravel inspect-config` beside a Rhai entry. Rhai keeps its 2.0 behaviour
//! and receives no new command, so the inspection command refuses and names
//! the command of the language.
//! docs/specs/skill-discovery.md, "Inspection under Lua".

#[path = "support/rhai.rs"]
mod support;

use support::rhai::rhai_script;
use support::{Sandbox, run, write};

#[test]
fn preview_session_refuses_a_rhai_entry_before_its_settings_and_runs_nothing() {
    let sandbox = Sandbox::new();
    // A script that would launch the spy if a launch evaluated it.
    let spy = sandbox.bin.join("spy-agent");
    write(
        &spy,
        &format!("#!/bin/sh\n: > {:?}\n", sandbox.root.join("spy.started")),
    );
    std::fs::set_permissions(&spy, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    write(
        &sandbox.home.join(".config/ravel/config.rhai"),
        &rhai_script(
            r#"fn select(request, context) {
  #{ status: "selected", program: "spy-agent", args: [], provider: "p", model: "m", effort: "e", reason: "r" }
}"#,
        ),
    );
    // A version-1 settings file is right for Rhai. The refusal of the
    // command comes first, so it names the command to use.
    write(
        &sandbox.home.join(".config/ravel/settings.json"),
        r#"{"skills": {"schemaVersion": 1, "sources": []}}"#,
    );
    for json in [true, false] {
        let mut command = sandbox.command();
        command.args(["preview-session", "--kind", "impl", "--prompt", "t"]);
        if json {
            command.arg("--json");
        }
        let run = run(&mut command);
        assert_eq!(run.code, Some(2), "{}", run.stderr);
        assert!(run.stdout.is_empty(), "{}", run.stdout);
        assert!(
            run.stderr.contains("command_language_unsupported"),
            "{}",
            run.stderr
        );
        assert!(
            run.stderr.contains("ravel skills resolve"),
            "{}",
            run.stderr
        );
        if json {
            let refusal: serde_json::Value =
                serde_json::from_str(run.stderr.lines().last().unwrap()).unwrap();
            assert_eq!(refusal["error"]["stage"], "cli", "{refusal}");
        }
    }
    assert!(!sandbox.root.join("spy.started").exists());
    assert!(!sandbox.home.join(".cache").exists(), "no cache object");
    // The control: start-session evaluates the same entry and launches the
    // spy, which ends without a result.
    let mut command = sandbox.command();
    command.args(["start-session", "--kind", "impl", "--prompt", "t"]);
    let launched = run(&mut command);
    assert_eq!(launched.code, Some(1), "{}", launched.stderr);
    assert!(sandbox.root.join("spy.started").exists());
}

#[test]
fn inspect_config_refuses_a_rhai_entry_before_its_settings() {
    let sandbox = Sandbox::new();
    write(
        &sandbox.home.join(".config/ravel/config.rhai"),
        // The command evaluates nothing, so the script needs no select.
        &rhai_script(""),
    );
    // A version-1 settings file is right for Rhai. The refusal of the
    // command comes first, so it names the command to use.
    write(
        &sandbox.home.join(".config/ravel/settings.json"),
        r#"{"skills": {"schemaVersion": 1, "sources": []}}"#,
    );
    for args in [vec!["--json"], vec!["--config", "named.rhai", "--json"]] {
        if args.contains(&"named.rhai") {
            sandbox.file("named.rhai", &rhai_script(""));
        }
        let mut command = sandbox.command();
        command.arg("inspect-config").args(&args);
        let refusal = run(&mut command).refusal(2);
        assert_eq!(refusal["error"]["code"], "command_language_unsupported");
        assert_eq!(refusal["error"]["stage"], "cli");
        assert!(
            refusal["error"]["remedy"]
                .as_str()
                .unwrap()
                .contains("ravel skills resolve"),
            "{refusal}"
        );
        assert!(
            refusal["error"]["message"]
                .as_str()
                .unwrap()
                .contains("is rhai"),
            "{refusal}"
        );
    }
}
