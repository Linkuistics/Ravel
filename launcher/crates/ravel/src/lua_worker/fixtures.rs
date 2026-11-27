//! Private launch seam for process-isolated unit fixtures that drive the shared
//! supervision through the real Lua worker. Never compiled into the installed
//! executable.
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use serde_json::Value;

pub(crate) use crate::config_worker::fixtures::use_executable;

/// The line that the owner's configuration writes to the worker's standard
/// error. The Lua environment has no write to standard error, so the role
/// script writes it from the worker's own process before it runs the role.
const OWNER_STDERR: &str = "owner stderr";

/// Write `program`, a script that runs this test binary as the Lua worker.
///
/// Libtest owns `main` and cannot dispatch `argv[0]`. So the script runs the
/// ignored test `role_fixture`, which calls the same `serve` as the real role,
/// with exactly the environment that the supervisor supplies. The script is
/// the worker process: `exec` keeps its pid and its descriptors.
///
/// With `discard_diagnostics`, the role writes nothing to its output streams.
/// The native reader-fault rows close a pipe that they never created, and
/// libtest's banner would fail before the role sees its socket. Those rows
/// observe the ownership of the readers and the worker, not the output.
/// Otherwise the script first writes the owner's line to standard error.
pub(crate) fn install_role(program: &Path, discard_diagnostics: bool) {
    let (before, redirect) = if discard_diagnostics {
        (String::new(), " >/dev/null 2>&1")
    } else {
        (format!("printf '%s\\n' '{OWNER_STDERR}' >&2\n"), "")
    };
    fs::write(
        program,
        format!(
            "#!/bin/sh\n{before}exec '{}' --exact lua_worker::role::tests::role_fixture --ignored \
             --nocapture{redirect}\n",
            std::env::current_exe().unwrap().display()
        ),
    )
    .unwrap();
    fs::set_permissions(program, fs::Permissions::from_mode(0o755)).unwrap();
}

/// Require the owner's payload on each of its own diagnostic streams.
pub(crate) fn assert_owner_diagnostics(text: &str) {
    assert!(
        text.lines()
            .any(|line| line == "config stdout: owner stdout"),
        "owner stdout lost: {text}"
    );
    assert!(
        text.lines()
            .any(|line| line == format!("config stderr: {OWNER_STDERR}")),
        "owner stderr lost: {text}"
    );
}

/// A configuration chunk whose `version` is `version`, which runs `prelude` in
/// the load phase and routes `kind` through a function whose body is `body`.
/// The function runs in the evaluation phase, after the load phase.
pub(crate) fn entry(version: &str, prelude: &str, kind: &str, body: &str) -> String {
    format!(
        "{prelude}\nreturn {{\n  contract = 1,\n  version = {version:?},\n  kinds = {{\n    \
         [{kind:?}] = function(request, context)\n      {body}\n    end,\n  }},\n}}\n"
    )
}

/// The Lua expression of `selection`, a selection document of the shared
/// specification: a command route, or the owner's refusal.
pub(crate) fn route(selection: &Value) -> String {
    let mut fields = selection
        .as_object()
        .expect("a selection is an object")
        .clone();
    let status = fields.remove("status");
    let text = Value::Object(fields).to_string();
    assert!(!text.contains("]==]"), "the selection closes its string");
    match status.as_ref().and_then(Value::as_str) {
        Some("selected") => format!("ravel.json_parse([==[{text}]==])"),
        Some("refused") => format!("ravel.refuse(ravel.json_parse([==[{text}]==]))"),
        other => panic!("a selection has no status {other:?}"),
    }
}

/// A statement that holds the worker past any deadline without the instruction
/// bound. The matcher backtracks through every split of the subject inside one
/// C function, where the hook never runs, as `tests/lua_bounds.rs` shows. A
/// native call that does not yield ends with the kill that follows the close.
pub(crate) const UNYIELDING: &str =
    "string.find(string.rep(\"a\", 40), string.rep(\"a*\", 40) .. \"b\")";

/// The Lua body of a function that refuses as the owner.
pub(crate) const OWNER_REFUSAL: &str = "return ravel.refuse { code = \"owner_declined\", message \
     = \"owner original detail\", remedy = \"owner original remedy\" }";

/// The Lua body of a function that writes to its standard output until the
/// front stops the worker.
pub(crate) const ENDLESS_OUTPUT: &str = "while true do \
     print(\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\") end";

/// The hello of the Lua worker, for a fake worker that speaks the protocol.
pub(crate) fn hello() -> Value {
    serde_json::json!({
        "type": "hello",
        "protocol": crate::config_worker::PROTOCOL,
        "packageVersion": crate::worker::PACKAGE_VERSION,
        "buildId": crate::config_worker::BUILD_ID,
        "language": "lua",
        "luaVersion": super::LUA_VERSION,
        "mluaVersion": super::MLUA_VERSION,
    })
}
