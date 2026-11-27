//! The coexistence of the two configuration languages in one configuration
//! directory (`docs/specs/configuration-evaluation.md`, *Configuration entry
//! and discovery*). Both default entries conflict, and an explicit `.rhai`
//! entry still evaluates as Rhai.
//!
//! The conflict needs two evaluated languages, so this test belongs to the
//! Rhai module, which a later major removes with it.

#[path = "support/rhai.rs"]
mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use support::lua::{SETTINGS, config, refused};
use support::rhai::ROUTED;
use support::{Run, Sandbox, text};

fn sandbox() -> Sandbox {
    let sandbox = Sandbox::new();
    sandbox.settings(SETTINGS);
    sandbox
}

fn start(sandbox: &Sandbox, kind: &str, prompt: &str) -> Run {
    sandbox.run(&["--json", "--kind", kind, "--prompt", prompt])
}

#[test]
fn both_default_entries_conflict_before_either_is_opened() {
    let sandbox = sandbox();
    let lua = sandbox.personal_lua(&config("    impl = claude,", ""));
    let rhai = sandbox.personal_rhai(ROUTED);
    for path in [&lua, &rhai] {
        fs::set_permissions(path, fs::Permissions::from_mode(0o000)).unwrap();
    }
    let error = refused(&start(&sandbox, "impl", "p"), "config_conflict");
    let remedy = error["remedy"].as_str().unwrap();
    assert!(
        remedy.contains("config.lua") && remedy.contains("config.rhai"),
        "{error}"
    );
    for path in [&lua, &rhai] {
        fs::set_permissions(path, fs::Permissions::from_mode(0o644)).unwrap();
    }
    // An explicit entry names one file, so it never conflicts.
    let rhai_text = text(&rhai);
    let notice = sandbox
        .run(&[
            "--json", "--kind", "impl", "--prompt", "p", "--config", &rhai_text,
        ])
        .report();
    assert_eq!(notice["worker"]["rhaiVersion"], "1.27.0", "{notice}");
}
