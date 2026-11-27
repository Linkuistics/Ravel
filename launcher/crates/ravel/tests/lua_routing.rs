//! Lua routing through the real `ravel start-session`
//! (`docs/specs/lua-configuration.md` and `docs/specs/configuration-evaluation.md`,
//! *Configuration entry and discovery*).
//!
//! Everything runs in a sandbox home, with recording fakes for Claude Code,
//! Codex and Gemini CLI on a private `PATH`.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use serde_json::json;
use support::lua::{SETTINGS, config, refused};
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
fn a_harness_route_on_claude_code_builds_its_command_line_with_no_harness_run() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    sandbox.personal_lua(&config(
        r#"    impl = { claude, effort = "high", directories = { "/one", "/two" } },"#,
        "",
    ));
    let notice = start(&sandbox, "impl", "-starts with a dash").report();
    assert_eq!(
        claude.argv().unwrap(),
        [
            "--model",
            "m",
            "--effort",
            "high",
            "--add-dir",
            "/one",
            "--add-dir",
            "/two",
            "--",
            "-starts with a dash"
        ]
    );
    assert_eq!(notice["harnessRuns"], json!([]));
    assert_eq!(notice["selection"]["reason"], "kinds.impl");
    assert_eq!(
        notice["selection"]["args"]
            .as_array()
            .unwrap()
            .last()
            .unwrap(),
        "<prompt>"
    );
    assert_eq!(notice["worker"]["language"], "lua");
    assert_eq!(notice["worker"]["luaVersion"], "5.5.1");
    assert!(
        !notice.to_string().contains("starts with a dash"),
        "{notice}"
    );
}

#[test]
fn codex_and_gemini_cli_take_their_own_forms() {
    let sandbox = sandbox();
    let codex = sandbox.recording("codex");
    let gemini = sandbox.recording("gemini");
    sandbox.personal_lua(&config(
        r#"    review = { harness = "codex", provider = "openai", model = "g", effort = "xhigh",
               directories = { "/d" }, args = { "--sandbox", "workspace-write" } },
    draft = { harness = "gemini", provider = "google", model = "gm", directories = { "/d" } },"#,
        "",
    ));
    start(&sandbox, "review", "task").report();
    assert_eq!(
        codex.argv().unwrap(),
        [
            "--model",
            "g",
            "-c",
            "model_reasoning_effort=\"xhigh\"",
            "--add-dir",
            "/d",
            "--sandbox",
            "workspace-write",
            "--",
            "task"
        ]
    );
    let notice = start(&sandbox, "draft", "task").report();
    assert_eq!(
        gemini.argv().unwrap(),
        [
            "--model",
            "gm",
            "--include-directories=/d",
            "--prompt-interactive=task"
        ]
    );
    assert_eq!(notice["selection"]["effort"], json!(null));
}

#[test]
fn a_command_route_receives_the_prompt_in_each_place_and_the_notice_shows_none() {
    let sandbox = sandbox();
    let agent = sandbox.recording("plain-agent");
    sandbox.personal_lua(&config(
        r#"    impl = { program = "plain-agent", provider = "p", model = "m", effort = "e",
             args = { "--query=" .. ravel.prompt, "x" .. ravel.prompt .. "y", ravel.prompt } },"#,
        "",
    ));
    let notice = start(&sandbox, "impl", "the secret task").report();
    assert_eq!(
        agent.argv().unwrap(),
        [
            "--query=the secret task",
            "xthe secret tasky",
            "the secret task"
        ]
    );
    assert_eq!(
        notice["selection"]["args"],
        json!(["--query=<prompt>", "x<prompt>y", "<prompt>"])
    );
    assert!(!notice.to_string().contains("secret"), "{notice}");
}

#[test]
fn a_joined_prompt_argument_carries_the_prepared_prompt_with_skill_delivery() {
    let sandbox = sandbox();
    let agent = sandbox.recording("plain-agent");
    let source = sandbox.root.join("sources/pack");
    support::write(
        &source.join("s/alpha/SKILL.md"),
        "---\nname: alpha\n---\nAlpha.\n",
    );
    let mut settings: serde_json::Value = serde_json::from_str(SETTINGS).unwrap();
    settings["skills"] = json!({
        "schemaVersion": 1,
        "sources": [{ "id": "pack", "type": "local", "path": source, "roots": ["s"] }],
        "mandatory": [],
    });
    sandbox.settings(&settings.to_string());
    sandbox.personal_lua(&config(
        r#"    impl = { program = "plain-agent", provider = "p", model = "m", effort = "e",
             args = { "--query=" .. ravel.prompt, ravel.prompt } },"#,
        "",
    ));
    let notice = start(&sandbox, "impl", "original task").report();
    let argv = agent.argv().unwrap();
    assert_eq!(argv.len(), 2, "{argv:?}");
    let prepared = &argv[1];
    assert!(prepared.contains("BEGIN RAVEL CALLER TASK") && prepared.contains("original task"));
    assert_eq!(argv[0], format!("--query={prepared}"));
    assert_eq!(
        notice["selection"]["args"],
        json!(["--query=<prompt>", "<prompt>"])
    );
    assert!(!notice.to_string().contains("original task"), "{notice}");
}

#[test]
fn an_unlisted_kind_without_otherwise_is_not_routed() {
    let sandbox = sandbox();
    sandbox.personal_lua(&config("    impl = claude,", ""));
    let error = refused(&start(&sandbox, "review", "p"), "kind_not_routed");
    assert!(
        error["remedy"].as_str().unwrap().contains("\"review\""),
        "{error}"
    );
    assert!(
        error["remedy"].as_str().unwrap().contains("config.lua"),
        "{error}"
    );
}

#[test]
fn otherwise_routes_an_unlisted_kind_and_a_refusal_refuses_with_its_code() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    sandbox.personal_lua(&config(
        r#"    impl = claude,
    later = ravel.refuse { code = "not_yet", message = "not yet", remedy = "wait" },"#,
        "  otherwise = claude,\n",
    ));
    let notice = start(&sandbox, "anything", "p").report();
    assert_eq!(notice["selection"]["reason"], "otherwise");
    assert!(claude.argv().is_some());
    let error = refused(&start(&sandbox, "later", "p"), "config_refused");
    assert_eq!(error["configCode"], "not_yet");
}

#[test]
fn a_misspelt_field_in_another_kind_refuses_every_kind() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    sandbox.personal_lua(&config(
        r#"    impl = claude,
    review = { claude, efort = "high" },"#,
        "",
    ));
    let error = refused(&start(&sandbox, "impl", "p"), "config_invalid");
    let message = error["message"].as_str().unwrap();
    assert!(
        message.contains("kinds.review.efort") && message.contains("\"effort\""),
        "{error}"
    );
    assert_eq!(error["stage"], "load");
    assert_eq!(claude.argv(), None);
}

#[test]
fn a_misspelt_request_field_throws_with_its_line() {
    let sandbox = sandbox();
    sandbox.personal_lua(&config(
        "    impl = function(request)\n      return { claude, reason = request.knd }\n    end,",
        "",
    ));
    let error = refused(&start(&sandbox, "impl", "p"), "selection_threw");
    assert!(
        error["message"].as_str().unwrap().contains("`knd`"),
        "{error}"
    );
    assert_eq!(error["location"], "7", "{error}");
}

#[test]
fn colliding_bases_refuse_and_name_the_field() {
    let sandbox = sandbox();
    sandbox.personal_lua(&config(
        r#"    impl = { claude, { model = "other" } },"#,
        "",
    ));
    let error = refused(&start(&sandbox, "impl", "p"), "route_conflict");
    assert!(
        error["message"].as_str().unwrap().contains("\"model\""),
        "{error}"
    );
}

#[test]
fn a_route_function_returning_nil_abstains() {
    let sandbox = sandbox();
    sandbox.personal_lua(&config("    impl = function() return nil end,", ""));
    refused(&start(&sandbox, "impl", "p"), "selection_abstained");
}

#[test]
fn a_mixed_table_from_load_context_refuses_with_its_location() {
    let sandbox = sandbox();
    sandbox.personal_lua(&config(
        "    impl = claude,",
        "  load_context = function(request)\n    return { schemaVersion = 1, facts = { 1, 2, x = 3 } }\n  end,\n",
    ));
    let error = refused(&start(&sandbox, "impl", "p"), "context_invalid");
    let message = error["message"].as_str().unwrap();
    assert!(
        message.contains("context.facts") && message.contains("mix"),
        "{error}"
    );
}

#[test]
fn a_hole_in_args_refuses_with_its_location_on_every_run() {
    let sandbox = sandbox();
    sandbox.personal_lua(&config(
        r#"    impl = { program = "plain-agent", provider = "p", model = "m", effort = "e",
             args = { "a", nil, "c" } },"#,
        "",
    ));
    let first = refused(&start(&sandbox, "impl", "p"), "config_invalid");
    let second = refused(&start(&sandbox, "impl", "p"), "config_invalid");
    assert!(
        first["message"]
            .as_str()
            .unwrap()
            .contains("kinds.impl.args"),
        "{first}"
    );
    assert_eq!(first["message"], second["message"]);
}

#[test]
fn json_null_keeps_the_shape_of_an_array_through_the_context() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    sandbox.file("facts.json", "[1, null, 3]");
    sandbox.personal_lua(&config(
        r#"    impl = function(request, context)
      local count = 0
      for _ in pairs(context.facts.list) do count = count + 1 end
      return { claude, reason = "count " .. count }
    end,"#,
        "  load_context = function(request)\n    local read = ravel.read_json(\"facts.json\")\n    return { schemaVersion = 1, facts = { list = read.value } }\n  end,\n",
    ));
    let notice = start(&sandbox, "impl", "p").report();
    assert_eq!(notice["selection"]["reason"], "count 3");
    assert_eq!(
        notice["context"]["value"]["facts"]["list"],
        json!([1, null, 3]),
        "{notice}"
    );
    assert!(claude.argv().is_some());
}

#[test]
fn the_absent_libraries_are_undefined_globals() {
    for name in [
        "io",
        "os",
        "debug",
        "load",
        "package",
        "loadfile",
        "dofile",
        "collectgarbage",
    ] {
        let sandbox = sandbox();
        let claude = sandbox.recording("claude");
        sandbox.personal_lua(&format!(
            "local x = {name}\n{}",
            config("    impl = claude,", "")
        ));
        let error = refused(&start(&sandbox, "impl", "p"), "config_load_failed");
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .contains(&format!("undefined global `{name}`")),
            "{error}"
        );
        assert_eq!(error["location"], "1");
        assert_eq!(claude.argv(), None);
    }
    let sandbox = sandbox();
    sandbox.personal_lua(&format!(
        "local x = string.dump\nassert(x == nil)\n{}",
        config("    impl = claude,", "")
    ));
    sandbox.recording("claude");
    start(&sandbox, "impl", "p").report();
}

#[test]
fn a_binary_chunk_refuses_as_a_parse_failure() {
    let sandbox = sandbox();
    sandbox.personal_lua(&format!(
        "local routes = require \"compiled\"\n{}",
        config("    impl = claude,", "")
    ));
    fs::write(
        sandbox.home.join(".config/ravel/compiled.lua"),
        b"\x1bLua\x55\x00binary",
    )
    .unwrap();
    let error = refused(&start(&sandbox, "impl", "p"), "config_parse_failed");
    assert!(
        error["source"].as_str().unwrap().ends_with("compiled.lua"),
        "{error}"
    );
}

#[test]
fn a_nested_module_loads_once_and_the_notice_lists_it() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    support::write(
        &sandbox.home.join(".config/ravel/lib/routes.lua"),
        "print(\"loaded\")\nreturn { impl = { harness = \"claude\", provider = \"a\", model = \"from-module\" } }\n",
    );
    sandbox.personal_lua(
        "local routes = require \"lib.routes\"\nlocal again = require \"lib.routes\"\nassert(routes == again)\nreturn { contract = 1, version = \"v\", kinds = routes }\n",
    );
    let notice = start(&sandbox, "impl", "p").report();
    assert_eq!(claude.argv().unwrap()[1], "from-module");
    let modules = notice["config"]["modules"].as_array().unwrap();
    assert_eq!(modules.len(), 2, "{notice}");
    assert!(
        modules[1]["name"]
            .as_str()
            .unwrap()
            .ends_with("lib/routes.lua")
    );
    assert_eq!(modules[1]["sha256"].as_str().unwrap().len(), 64);
    assert_eq!(notice["diagnostics"]["stdout"], "loaded\n");
}

#[test]
fn a_module_cycle_refuses_although_the_script_catches_errors() {
    let sandbox = sandbox();
    support::write(
        &sandbox.home.join(".config/ravel/a.lua"),
        "return pcall(require, \"b\")\n",
    );
    support::write(
        &sandbox.home.join(".config/ravel/b.lua"),
        "return pcall(require, \"a\")\n",
    );
    sandbox.personal_lua(&format!(
        "pcall(require, \"a\")\n{}",
        config("    impl = claude,", "")
    ));
    let error = refused(&start(&sandbox, "impl", "p"), "config_import_failed");
    assert!(
        error["message"].as_str().unwrap().contains("cycle"),
        "{error}"
    );
}

#[test]
fn a_reserved_or_malformed_module_name_refuses() {
    for name in ["ravel.helpers", "../escape", "a..b"] {
        let sandbox = sandbox();
        sandbox.personal_lua(&format!(
            "pcall(require, {name:?})\n{}",
            config("    impl = claude,", "")
        ));
        refused(&start(&sandbox, "impl", "p"), "config_import_failed");
    }
}

#[test]
fn an_endless_loop_inside_pcall_breaches_the_instruction_bound() {
    let sandbox = sandbox();
    sandbox.personal_lua(&format!(
        "pcall(function()\n  while true do end\nend)\n{}",
        config("    impl = claude,", "")
    ));
    let error = refused(&start(&sandbox, "impl", "p"), "script_limit");
    assert_eq!(error["bound"]["name"], "instructions", "{error}");
    assert_eq!(error["location"], "2", "{error}");
}

#[test]
fn a_finaliser_refuses_in_the_load_phase() {
    let sandbox = sandbox();
    sandbox.personal_lua(&format!(
        "setmetatable({{}}, {{ __gc = function() while true do end end }})\n{}",
        config("    impl = claude,", "")
    ));
    let error = refused(&start(&sandbox, "impl", "p"), "config_load_failed");
    assert!(
        error["message"].as_str().unwrap().contains("__gc"),
        "{error}"
    );
    assert_eq!(error["location"], "1");
}

#[test]
fn a_wrong_contract_refuses_as_unsupported() {
    let sandbox = sandbox();
    sandbox.personal_lua("return { contract = 2, version = \"v\", kinds = {} }\n");
    refused(&start(&sandbox, "impl", "p"), "unsupported_version");
}

#[test]
fn gemini_cli_refuses_an_effort_and_a_directory_with_a_comma() {
    let sandbox = sandbox();
    let gemini = sandbox.recording("gemini");
    sandbox.personal_lua(&config(
        r#"    effort = { harness = "gemini", provider = "g", model = "m", effort = "low" },
    comma = { harness = "gemini", provider = "g", model = "m", directories = { "/work/team,private" } },"#,
        "",
    ));
    let error = refused(&start(&sandbox, "effort", "p"), "route_unsupported");
    assert!(
        error["remedy"].as_str().unwrap().contains("effort"),
        "{error}"
    );
    let error = refused(&start(&sandbox, "comma", "p"), "route_unsupported");
    assert!(
        error["remedy"]
            .as_str()
            .unwrap()
            .contains("/work/team,private"),
        "{error}"
    );
    assert_eq!(gemini.argv(), None);
}

#[test]
fn a_harness_route_needs_an_entry_with_an_adapter() {
    let sandbox = sandbox();
    sandbox.personal_lua(&config(
        r#"    bare = { harness = "plain", provider = "p", model = "m" },
    absent = { harness = "nowhere", provider = "p", model = "m" },"#,
        "",
    ));
    refused(&start(&sandbox, "bare", "p"), "route_unsupported");
    refused(&start(&sandbox, "absent", "p"), "route_unsupported");
}

#[test]
fn host_calls_read_measure_and_raise_data_failures_that_pcall_catches() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    sandbox.file("notes.txt", "hello");
    sandbox.personal_lua(&config(
        r#"    impl = function(request)
      local read = ravel.read_text("notes.txt")
      local ok, missing = pcall(ravel.read_text, "absent.txt")
      local path = ravel.path_resolve("/a/b", "../c")
      local encoded = ravel.json_encode({ b = 1, a = ravel.array() })
      return { claude, reason = table.concat({ read.text, missing.code, path, encoded, tostring(ravel.env("HOME") ~= nil), select(2, pcall(ravel.env, "UNGRANTED")).code }, " ") }
    end,"#,
        "",
    ));
    let notice = start(&sandbox, "impl", "p").report();
    assert_eq!(
        notice["selection"]["reason"],
        "hello source_missing /a/c {\"a\":[],\"b\":1} true env_not_granted"
    );
    let reads = notice["reads"].as_array().unwrap();
    assert_eq!(reads.len(), 1, "{notice}");
    assert_eq!(reads[0]["phase"], "selection");
    assert!(claude.argv().is_some());
}

#[test]
fn a_malformed_host_request_ends_the_evaluation_although_pcall_wraps_it() {
    let sandbox = sandbox();
    sandbox.personal_lua(&config(
        "    impl = function()\n      pcall(ravel.read_text, 42)\n      return claude\n    end,",
        "",
    ));
    let error = refused(&start(&sandbox, "impl", "p"), "host_request_invalid");
    assert!(
        error["location"]
            .as_str()
            .unwrap()
            .contains("ravel.read_text(path)"),
        "{error}"
    );
}

#[test]
fn a_harness_run_in_the_load_phase_ends_the_evaluation() {
    let sandbox = sandbox();
    sandbox.personal_lua(&format!(
        "pcall(ravel.run_harness, {{ harness = \"claude\", args = {{}} }})\n{}",
        config("    impl = claude,", "")
    ));
    refused(&start(&sandbox, "impl", "p"), "host_request_invalid");
}

#[test]
fn both_default_entries_conflict_before_either_is_opened() {
    let sandbox = sandbox();
    let lua = sandbox.personal_lua(&config("    impl = claude,", ""));
    let rhai = sandbox.personal_rhai(support::rhai::ROUTED);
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

#[test]
fn a_lone_retired_entry_names_config_lua_and_a_missing_one_names_it_too() {
    let sandbox = Sandbox::new();
    let missing = refused(&start(&sandbox, "impl", "p"), "config_missing");
    assert!(
        missing["message"].as_str().unwrap().contains("config.lua"),
        "{missing}"
    );
    support::write(&sandbox.home.join(".config/ravel/policy.ts"), "export {}");
    let retired = refused(&start(&sandbox, "impl", "p"), "config_format_retired");
    assert!(
        retired["remedy"].as_str().unwrap().contains("config.lua"),
        "{retired}"
    );
}

#[test]
fn an_explicit_lua_entry_is_evaluated_as_lua() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    let entry = sandbox.file("elsewhere/route.lua", &config("    impl = claude,", ""));
    let notice = sandbox
        .run(&[
            "--json",
            "--kind",
            "impl",
            "--prompt",
            "p",
            "--config",
            "elsewhere/route.lua",
        ])
        .report();
    assert_eq!(
        notice["config"]["path"],
        text(&fs::canonicalize(entry).unwrap())
    );
    assert!(claude.argv().is_some());
}

#[test]
fn a_loop_in_a_coroutine_or_a_close_handler_breaches_the_instruction_bound() {
    for (prelude, line) in [
        (
            "local co = coroutine.wrap(function()\n  while true do end\nend)\npcall(co)\n",
            "2",
        ),
        (
            "pcall(function()\n  local guard <close> = setmetatable({}, { __close = function()\n    while true do end\n  end })\n  error(\"boom\")\nend)\n",
            "3",
        ),
    ] {
        let sandbox = sandbox();
        sandbox.personal_lua(&format!("{prelude}{}", config("    impl = claude,", "")));
        let error = refused(&start(&sandbox, "impl", "p"), "script_limit");
        assert_eq!(error["bound"]["name"], "instructions", "{error}");
        assert_eq!(error["location"], line, "{error}");
    }
}

#[test]
fn memory_grown_inside_pcall_ends_at_the_heap_bound_and_the_cli_reports_it() {
    let sandbox = sandbox();
    sandbox.personal_lua(&format!(
        "local text = \"x\"\npcall(function()\n  while true do text = text .. text end\nend)\n{}",
        config("    impl = claude,", "")
    ));
    let error = refused(&start(&sandbox, "impl", "p"), "memory_limit");
    assert_eq!(error["bound"]["name"], "heap", "{error}");
}
