//! `ravel inspect-config` beside a Rhai entry. Rhai keeps its 2.0 behaviour
//! and receives no new command, so the inspection command refuses and names
//! the command of the language.
//! docs/specs/skill-discovery.md, "Inspection under Lua".

#[path = "support/rhai.rs"]
mod support;

use support::rhai::rhai_script;
use support::{Sandbox, run, write};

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
