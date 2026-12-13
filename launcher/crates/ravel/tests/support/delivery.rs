//! Shared skill sources and the stand-in for Mini.
use super::support::{FRONT, Sandbox, write};
use std::fs;

pub fn skills(s: &Sandbox) {
    let root = s.home.join(".config/ravel/skills");
    write(&root.join("one/rules.md"), "Always use the purple ledger.");
    for name in ["one", "two"] {
        let guide = root.join(name).join("guide");
        write(
            &guide.join("SKILL.md"),
            &format!(
                "---\ndescription: Guide from {name}\nhooks:\n  prompt:\n    inject: resource.txt\n---\nPrivate body of {name}"
            ),
        );
        write(
            &guide.join("resource.txt"),
            &format!("resource from {name}"),
        );
    }
}

pub fn mini_script(s: &Sandbox) -> std::path::PathBuf {
    let node = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join("node"))
        .find(|path| path.is_file())
        .unwrap();
    s.file("mini.mjs", include_str!("mini.mjs"));
    s.file("callbacks.mjs", include_str!("callbacks.mjs"));
    node
}

pub fn mini(s: &Sandbox) {
    let node = mini_script(s);
    s.deciding(
        "oc",
        &format!(r#"{node:?} mini.mjs "$@" && exec {FRONT:?} end-session done"#),
    );
}

pub fn active_hooks(s: &Sandbox) {
    use std::os::unix::fs::PermissionsExt as _;
    skills(s);
    let rules = s.home.join(".config/ravel/skills/one/check");
    let events = [
        "session-start",
        "delegate-start",
        "prompt",
        "after-write",
        "question",
        "reply",
        "delegate-reply",
    ];
    let hooks: String = events
        .iter()
        .map(|event| format!("  {event}:\n    run: [check, {event}]\n"))
        .collect();
    write(
        &rules.join("SKILL.md"),
        &format!("---\nhooks:\n{hooks}---\nUse the purple ledger."),
    );
    let handler = rules.join("check");
    write(
        &handler,
        r#"#!/bin/sh
cat >> received
case "$1" in
  question) test -f allow || echo '{"block":"revise question"}' ;;
  reply)
    if test -f wait; then
      touch checking
      while test -f wait; do sleep 0.01; done
    fi
    echo '{"block":"revise reply"}' ;;
  delegate-reply) ;;
  *) printf '{"context":"extra-%s"}\n' "$1" ;;
esac
"#,
    );
    fs::set_permissions(handler, fs::Permissions::from_mode(0o755)).unwrap();
}
