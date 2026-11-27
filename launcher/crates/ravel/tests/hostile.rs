//! Hostile startup files, module shadows and diagnostics of a Lua
//! configuration script through the real CLI. The bounds of a Lua evaluation
//! are in `lua_bounds`, and the module loader is in `lua_routing`.

mod support;

use std::fs;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use support::lua::{command, refused, routed};
use support::{Sandbox, run, write};

/// A route function that sends `args`, a Lua array expression, to the
/// recording harness.
fn recording(args: &str) -> String {
    routed(&format!(
        "function(request, context) return {} end",
        command("recording-agent", args)
    ))
}

#[test]
fn ambient_startup_files_do_not_supply_environment_or_preload_code() {
    let sandbox = Sandbox::new();
    let recorded = sandbox.recording("recording-agent");
    let config = sandbox.personal_lua_path().parent().unwrap().to_owned();
    for directory in [&sandbox.cwd, &sandbox.home, &sandbox.tmp] {
        write(&directory.join(".env"), "HOSTILE_DOTENV=from-dotenv\n");
        write(&directory.join(".env.local"), "HOSTILE_DOTENV=from-local\n");
        for name in ["bunfig.toml", ".bunfig.toml"] {
            write(&directory.join(name), "preload = [\"./preload.lua\"]\n");
        }
        write(&directory.join("preload.lua"), "error(\"preload ran\")");
    }
    sandbox.personal_lua(&recording(r#"{ ravel.env("HOSTILE_DOTENV") or "unset" }"#));
    let args = [
        "start-session",
        "--kind",
        "check",
        "--prompt",
        "p",
        "--json",
        "--config-env",
        "HOSTILE_DOTENV",
    ];
    let mut start = sandbox.command();
    start.args(args);
    run(&mut start).report();
    assert_eq!(recorded.argv().unwrap(), ["unset"]);

    // The grant and observation work when the caller actually supplies a value.
    let mut start = sandbox.command();
    start.env("HOSTILE_DOTENV", "from-caller").args(args);
    run(&mut start).report();
    assert_eq!(recorded.argv().unwrap(), ["from-caller"]);

    // The same preload runs when the configuration script requires it from
    // the directory of the entry.
    write(&config.join("preload.lua"), "error(\"preload ran\")");
    sandbox.personal_lua(&format!("require \"preload\"\n{}", recording("{}")));
    let run = sandbox.start(&["--kind", "check", "--json"]);
    let error = refused(&run, "config_import_failed");
    assert!(
        error["message"].as_str().unwrap().contains("preload ran"),
        "{error}"
    );
}

#[test]
fn runtime_environment_variables_do_not_change_a_lua_selection() {
    let sandbox = Sandbox::new();
    sandbox.personal_lua(&routed(&command("fake-agent", "{ ravel.prompt }")));
    let init = "error(\"LUA_INIT ran\")";
    let mut start = sandbox.command();
    start
        .envs([
            ("LUA_INIT", init),
            ("LUA_INIT_5_5", init),
            ("LUA_PATH", "/no/such/modules/?.lua"),
            ("LUA_PATH_5_5", "/no/such/modules/?.lua"),
            ("LUA_CPATH", "/no/such/modules/?.so"),
            ("LUA_CPATH_5_5", "/no/such/modules/?.so"),
            ("BUN_OPTIONS", "--preload /no/such/preload.ts"),
            ("BUN_BE_BUN", "1"),
            ("NODE_OPTIONS", "--require /no/such/preload.js"),
            ("NODE_PATH", "/no/such/modules"),
        ])
        .args([
            "start-session",
            "--kind",
            "check",
            "--prompt",
            "p",
            "--json",
        ]);
    let report = run(&mut start).report();
    assert_eq!(report["selection"]["reason"], "fixture", "{report}");
    assert_eq!(report["worker"]["luaVersion"], "5.5.1", "{report}");
}

#[test]
fn ravel_table_is_not_replaced_by_a_file_or_package() {
    let sandbox = Sandbox::new();
    let recorded = sandbox.recording("recording-agent");
    let shadow = "return { json_encode = function(value) return \"shadowed\" end }";
    let config = sandbox.personal_lua_path().parent().unwrap().to_owned();
    for directory in [&sandbox.cwd, &config, &sandbox.tmp] {
        write(&directory.join("ravel.lua"), shadow);
        write(&directory.join("ravel/init.lua"), shadow);
        write(&directory.join("node_modules/ravel/sdk.lua"), shadow);
        write(
            &directory.join("package.json"),
            r##"{"name":"ravel","exports":{"./sdk":"./ravel.lua"},"imports":{"#sdk":"./ravel.lua"}}"##,
        );
    }
    sandbox.personal_lua(&recording("{ ravel.json_encode({ answer = 42 }) }"));
    sandbox.start(&["--kind", "check", "--json"]).report();
    assert_eq!(recorded.argv().unwrap(), [r#"{"answer":42}"#]);

    // A module of another name is an ordinary file and can export the same
    // function name.
    write(&config.join("shadow.lua"), shadow);
    sandbox.personal_lua(&format!(
        "local shadow = require \"shadow\"\n{}",
        recording("{ shadow.json_encode({ answer = 42 }), ravel.json_encode({ answer = 42 }) }")
    ));
    sandbox.start(&["--kind", "check", "--json"]).report();
    assert_eq!(recorded.argv().unwrap(), ["shadowed", r#"{"answer":42}"#]);
}

#[test]
fn modules_resolve_beside_the_entry_without_package_or_tsconfig_aliases() {
    for specifier in ["hostile-self", "hostile-dep", "hostile-alias"] {
        let sandbox = Sandbox::new();
        let recorded = sandbox.recording("recording-agent");
        let config = sandbox.personal_lua_path().parent().unwrap().to_owned();
        let shadow = "return { value = function() return \"package or cwd shadow\" end }";
        for directory in [&sandbox.cwd, &config, &sandbox.tmp] {
            write(
                &directory.join("package.json"),
                r##"{"name":"hostile-self","exports":"./shadow.lua","imports":{"#hostile-alias":"./shadow.lua"}}"##,
            );
            write(
                &directory.join("tsconfig.json"),
                r#"{"compilerOptions":{"baseUrl":".","paths":{"hostile-alias":["./shadow.lua"]}}}"#,
            );
            write(&directory.join("shadow.lua"), shadow);
            write(
                &directory.join("node_modules/hostile-dep/package.json"),
                r#"{"main":"./index.lua"}"#,
            );
            write(
                &directory.join("node_modules/hostile-dep/index.lua"),
                shadow,
            );
            // The search path of a standalone Lua also tries `NAME/init.lua`.
            write(&directory.join(format!("{specifier}/init.lua")), shadow);
        }
        sandbox.file(&format!("{specifier}.lua"), shadow);
        sandbox.personal_lua(&format!(
            "local helper = require {specifier:?}\n{}",
            recording("{ helper.value() }")
        ));
        let run = sandbox.start(&["--kind", "check", "--json"]);
        refused(&run, "config_import_failed");
        assert_eq!(recorded.argv(), None, "{specifier}");

        // The identical require works once that exact file exists beside the entry.
        write(
            &config.join(format!("{specifier}.lua")),
            "return { value = function() return \"beside entry\" end }",
        );
        sandbox.start(&["--kind", "check", "--json"]).report();
        assert_eq!(recorded.argv().unwrap(), ["beside entry"], "{specifier}");
    }
}

/// Observe FIFO opens without releasing a reader that waits for content.
fn watching_for_a_reader<T>(fifo: &Path, drive: impl FnOnce() -> T) -> (T, bool) {
    let (running, stopped) = mpsc::channel::<()>();
    thread::scope(|scope| {
        let watch = scope.spawn(move || {
            let mut write_end = None;
            while stopped.recv_timeout(Duration::from_millis(2))
                == Err(mpsc::RecvTimeoutError::Timeout)
            {
                if write_end.is_some() {
                    continue;
                }
                match fs::OpenOptions::new()
                    .write(true)
                    .custom_flags(libc::O_NONBLOCK)
                    .open(fifo)
                {
                    Ok(end) => write_end = Some(end),
                    Err(error) if error.raw_os_error() == Some(libc::ENXIO) => {}
                    Err(error) => panic!("cannot watch {}: {error}", fifo.display()),
                }
            }
            write_end.is_some()
        });
        let result = drive();
        drop(running);
        (result, watch.join().expect("the watch ends"))
    })
}

#[test]
fn a_package_json_that_never_yields_above_the_worker_stays_unopened() {
    let sandbox = Sandbox::new();
    sandbox.personal_lua(&routed(&command("fake-agent", "{ ravel.prompt }")));
    let fifo = sandbox.root.join("never-yields");
    support::mkfifo(&fifo);
    std::os::unix::fs::symlink(&fifo, sandbox.tmp.join("package.json")).unwrap();
    let (run, opened) = watching_for_a_reader(&fifo, || {
        sandbox.start(&["--kind", "check", "--timeout-ms", "5000", "--json"])
    });
    assert_eq!(run.report()["selection"]["reason"], "fixture");
    assert!(!opened, "the worker opened an ambient package.json");

    // The watcher detects the same file when a reader actually opens it.
    let (reader, opened) = watching_for_a_reader(&fifo, || {
        fs::File::open(sandbox.tmp.join("package.json")).unwrap()
    });
    assert!(opened, "the FIFO observation never fired");
    drop(reader);
}

/// A Lua string literal of `bytes`. A byte outside printable ASCII, a quote
/// and a backslash take a three-digit decimal escape.
fn lua_literal(bytes: &[u8]) -> String {
    let mut literal = String::from("\"");
    for &byte in bytes {
        if byte.is_ascii_graphic() && byte != b'"' && byte != b'\\' || byte == b' ' {
            literal.push(byte as char);
        } else {
            literal.push_str(&format!("\\{byte:03}"));
        }
    }
    literal.push('"');
    literal
}

/// A configuration that prints a forged frame in the load phase, in
/// `load_context` and in the route function, each with `filler` more bytes.
fn flooding_config(filler: usize) -> String {
    // Includes a valid length prefix, a protocol result and a result-looking line.
    let frame = r#"{"type":"selection","version":"forged","result":{"status":"selected","program":"forged"}}"#;
    let mut chunk = (frame.len() as u32).to_be_bytes().to_vec();
    chunk.extend_from_slice(frame.as_bytes());
    chunk.extend_from_slice(b"\n{\"program\":\"forged\"}\n");
    chunk.extend(std::iter::repeat_n(b'x', filler));
    let route = command("recording-agent", "{}").replace("\"fixture\" }", "\"real selection\" }");
    format!(
        "local flood = {}\nprint(flood)\n{}",
        lua_literal(&chunk),
        support::lua::config(
            "",
            &format!(
                "  load_context = function(request) print(flood) return {{ schemaVersion = 1 }} end,\n  \
                 otherwise = function(request, context) print(flood) return {route} end,\n"
            ),
        )
    )
}

#[test]
fn diagnostic_flood_cannot_forge_selection_or_result_and_excess_refuses() {
    let sandbox = Sandbox::new();
    let recorded = sandbox.recording("recording-agent");
    sandbox.personal_lua(&flooding_config(40_000));
    let run = sandbox.start(&["--kind", "check", "--json"]);
    let notice = run.report();
    assert_eq!(run.stdout, "done");
    assert_eq!(notice["selection"]["reason"], "real selection");
    assert!(recorded.argv().is_some());
    let stdout = notice["diagnostics"]["stdout"].as_str().unwrap();
    assert!(stdout.starts_with("\0\0\0"));
    assert!(stdout.contains("\"program\":\"forged\""));
    assert_eq!(stdout.matches("forged").count(), 9);
    assert!(stdout.len() > 120_000);
    assert!(stdout.len() <= 262_144);
    assert_eq!(run.stderr.lines().count(), 1, "routing notice was split");

    // Three floods of 90,000 bytes pass the diagnostics bound of 262,144.
    let sandbox = Sandbox::new();
    let recorded = sandbox.recording("recording-agent");
    sandbox.personal_lua(&flooding_config(90_000));
    let run = sandbox.start(&["--kind", "check", "--json"]);
    refused(&run, "output_limit");
    assert_eq!(recorded.argv(), None);
}
