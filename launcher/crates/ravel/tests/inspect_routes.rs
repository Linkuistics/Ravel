//! The sections of `ravel inspect-config` that come from the Lua
//! configuration itself, at the real CLI seam: Configuration, Harness
//! entries, Budgets and Kinds (`docs/specs/skill-discovery.md`, *`ravel
//! inspect-config`*, and `docs/specs/lua-configuration.md`, *Inspection of a
//! Lua configuration*).
//!
//! Each harness is a spy that records that it started, and each route
//! function raises an error when it is called. The inspection must succeed
//! while every spy stays unstarted, and it must write no cache object. Where
//! a launch would refuse, the inspection names the code, and a launch with
//! the same inputs is the control that refuses with it.

mod support;

use std::fs;

use serde_json::{Value, json};
use support::lua::{Recorded, SETTINGS, UNPARSED, config};
use support::{Run, Sandbox, run, write};

/// A sandbox whose settings name the harness entries, a budget of one
/// harness run and `skills` version 2 without the installed sources, with
/// the owner namespace `antony`.
fn sandbox() -> Sandbox {
    let sandbox = Sandbox::new();
    let mut settings: Value = serde_json::from_str(SETTINGS).unwrap();
    settings["skills"] = json!({ "schemaVersion": 2, "defaults": false, "sources": [] });
    settings["budgets"] = json!({ "harnessRuns": 1 });
    sandbox.settings(&settings.to_string());
    let skills = sandbox.home.join(".config/ravel/skills/antony");
    write(
        &skills.join("commit-style.md"),
        "---\ndescription: Write commit messages in the house style.\n---\nUse the imperative.\n",
    );
    write(
        &skills.join("release-check/SKILL.md"),
        "Check a release before it ships.\n",
    );
    sandbox
}

/// `ravel inspect-config` with `args`, inside the sandbox.
fn inspect(sandbox: &Sandbox, args: &[&str]) -> Run {
    let mut ravel = sandbox.command();
    ravel.arg("inspect-config").args(args);
    run(&mut ravel)
}

/// The `--json` report of an inspection that succeeded, and the checks that
/// every inspection meets: the spies stay unstarted and no cache exists.
fn report(sandbox: &Sandbox, args: &[&str], spies: &[&Recorded]) -> Value {
    let mut all = vec!["--json"];
    all.extend_from_slice(args);
    let result = inspect(sandbox, &all);
    assert_eq!(result.code, Some(0), "{}", result.stderr);
    unstarted(sandbox, spies);
    serde_json::from_str(&result.stdout)
        .unwrap_or_else(|error| panic!("{error}: {}", result.stdout))
}

fn unstarted(sandbox: &Sandbox, spies: &[&Recorded]) {
    for spy in spies {
        assert_eq!(spy.argv(), None, "static inspection started a harness");
    }
    assert!(
        !sandbox.home.join(".cache").exists(),
        "static inspection wrote under ~/.cache"
    );
}

/// The facts of the shown kind `name`, or of `otherwise` for `None`.
fn kind<'a>(report: &'a Value, name: Option<&str>) -> &'a Value {
    report["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .find(|kind| kind["kind"].as_str() == name)
        .unwrap_or_else(|| panic!("no kind {name:?} in {report:#}"))
}

/// A configuration whose route functions and loader raise an error when
/// they are called, beside a module, a read of the load phase and every
/// form of route value.
fn every_form() -> String {
    config(
        "    impl = { claude, effort = \"high\", directories = { \"/srv\" }, args = { \"--x\" }, \
         available = { \"antony:*\" }, bare_names = { \"antony\" } },\n\
         \x20   check = { program = \"checker\", args = { \"go\", ravel.prompt }, provider = \"local\", \
         model = \"small\", effort = \"low\", applied = {} },\n\
         \x20   quick = function(request) error(\"CALLED-ROUTE\") end,\n\
         \x20   stop = ravel.refuse { code = \"closed\", message = \"no checks today\", remedy = \"ask \
         tomorrow\" },\n\
         \x20   deep = ravel.decide { ask = { claude }, choose = { fast = { route = { claude, effort = \
         \"low\" }, when = \"a small task\" }, slow = { route = shared.slow, when = \"a large task\" } \
         }, sees = { \"kind\" }, fallback = \"fast\", timeoutMs = 2000 },",
        "  applied = { \"antony:commit-style\" },\n  otherwise = shared.slow,\n  load_context = \
         function() error(\"CALLED-LOADER\") end,\n",
    )
    .replacen(
        "return {",
        "local shared = require \"lib.shared\"\nlocal notes = ravel.read_text(\"notes.txt\")\n\
         print(\"printed at load\")\nreturn {",
        1,
    )
}

const SHARED: &str =
    "return { slow = { harness = \"codex\", provider = \"openai\", model = \"big\" } }\n";

#[test]
fn each_section_shows_in_order_without_a_function_call_or_a_harness_run() {
    let sandbox = sandbox();
    let spies = [
        sandbox.recording("claude"),
        sandbox.recording("codex"),
        sandbox.recording("checker"),
    ];
    let spies: Vec<&Recorded> = spies.iter().collect();
    let entry = sandbox.personal_lua(&every_form());
    let module = sandbox.home.join(".config/ravel/lib/shared.lua");
    write(&module, SHARED);
    let notes = sandbox.file("notes.txt", "read at load\n");

    let text = inspect(&sandbox, &[]);
    assert_eq!(text.code, Some(0), "{}", text.stderr);
    unstarted(&sandbox, &spies);
    let mut at = 0;
    for heading in [
        "Configuration\n",
        "\nHarness entries\n",
        "\nBudgets\n",
        "\nKinds\n",
        "\nNamespaces\n",
        "\nSkills\n",
        "\nInvalid entries\n",
    ] {
        let found = text.stdout[at..]
            .find(heading)
            .unwrap_or_else(|| panic!("{heading:?} after byte {at}: {}", text.stdout));
        at += found + heading.len();
    }
    // What the script prints goes to standard error.
    assert!(text.stderr.contains("printed at load"), "{}", text.stderr);
    assert!(!text.stdout.contains("printed at load"), "{}", text.stdout);
    assert!(!text.stdout.contains("CALLED"), "{}", text.stdout);

    let report = report(&sandbox, &[], &spies);
    let configuration = &report["configuration"];
    assert_eq!(configuration["entry"], entry.to_str().unwrap());
    assert_eq!(configuration["language"], "lua");
    assert_eq!(configuration["version"], "lua-seam-1");
    let digest = |path: &std::path::Path| {
        use sha2::Digest as _;
        format!("{:x}", sha2::Sha256::digest(fs::read(path).unwrap()))
    };
    assert_eq!(
        configuration["modules"],
        json!([
            {"name": entry, "bytes": fs::metadata(&entry).unwrap().len(), "sha256": digest(&entry)},
            {"name": module, "bytes": SHARED.len(), "sha256": digest(&module)},
        ])
    );
    assert_eq!(
        configuration["reads"],
        json!([{
            "via": "read_text", "phase": "load", "name": notes,
            "bytes": 13, "sha256": digest(&notes),
        }])
    );
    let harnesses = report["harnesses"].as_array().unwrap();
    let claude = harnesses
        .iter()
        .find(|entry| entry["name"] == "claude")
        .unwrap();
    assert_eq!(claude["adapter"], "claude-code");
    assert_eq!(claude["available"], true);
    assert_eq!(
        claude["resolved"],
        sandbox.bin.join("claude").to_str().unwrap()
    );
    let plain = harnesses
        .iter()
        .find(|entry| entry["name"] == "plain")
        .unwrap();
    assert_eq!(plain["adapter"], Value::Null);
    assert_eq!(plain["available"], false);
    assert_eq!(plain["reason"], "not_found");
    assert_eq!(
        report["budgets"],
        json!({
            "harnessRuns": {"runs": 1, "from": "settings.json"},
            "deadline": {"ms": 30000, "from": "default"},
        })
    );
    let shown: Vec<Option<&str>> = report["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|kind| kind["kind"].as_str())
        .collect();
    assert_eq!(
        shown,
        [
            Some("check"),
            Some("deep"),
            Some("impl"),
            Some("quick"),
            Some("stop"),
            None
        ]
    );
    for name in ["namespaces", "skills", "invalid"] {
        assert!(report[name].is_array(), "{name}: {report:#}");
    }
}

#[test]
fn each_route_value_shows_the_facts_of_its_form() {
    let sandbox = sandbox();
    let entry = sandbox.personal_lua(&every_form());
    write(&sandbox.home.join(".config/ravel/lib/shared.lua"), SHARED);
    sandbox.file("notes.txt", "read at load\n");
    let report = report(&sandbox, &[], &[]);

    // A route table: the merged route, the skill selection with the channel
    // of each part, and the limitations of the native delivery of Claude
    // Code.
    let implementation = kind(&report, Some("impl"));
    assert_eq!(implementation["form"], "route");
    assert_eq!(implementation["from"], "kinds.impl");
    assert_eq!(
        implementation["route"],
        json!({
            "harness": "claude", "adapter": "claude-code", "provider": "anthropic",
            "model": "m", "effort": "high", "directories": ["/srv"], "args": ["--x"],
            "reason": "kinds.impl", "accountWarnings": [],
        })
    );
    assert_eq!(
        implementation["skills"],
        json!({
            "applied": ["antony:commit-style"],
            "available": ["antony:*"],
            "bareNames": ["antony"],
            "delivers": {
                "applied": ["antony:commit-style"],
                "available": ["antony:release-check"],
                "bareNames": [
                    {"name": "commit-style", "id": "antony:commit-style"},
                    {"name": "release-check", "id": "antony:release-check"},
                ],
            },
            "channels": {
                "applied": "appended system-prompt file",
                "available": "session plugins",
                "bareNames": "appended system-prompt file",
            },
        })
    );
    assert_eq!(
        implementation["limitations"],
        json!([
            "hooks_turned_off",
            "native_skill_shadowing",
            "native_plugin_replaced",
            "workspace_trust_hooks",
            "skill_listing_budget",
            "resume_outside_ravel"
        ])
    );
    assert_eq!(implementation["fullSkillSupport"], Value::Null);
    assert_eq!(implementation["refusal"], Value::Null);

    // A command route shows the place of the prompt, and its own empty
    // selection replaces the default.
    let check = kind(&report, Some("check"));
    assert_eq!(check["route"]["program"], "checker");
    assert_eq!(check["route"]["args"], json!(["go", "<prompt>"]));
    assert_eq!(check["skills"]["applied"], json!([]));
    assert_eq!(check["skills"]["delivers"], Value::Null);
    assert_eq!(check["limitations"], json!([]));

    // A function: where it is defined, and the default selection.
    let quick = kind(&report, Some("quick"));
    assert_eq!(quick["form"], "function");
    let line = every_form()
        .lines()
        .position(|line| line.contains("CALLED-ROUTE"))
        .unwrap()
        + 1;
    assert_eq!(quick["defined"], format!("{}:{line}", entry.display()));
    assert_eq!(quick["skills"]["applied"], json!(["antony:commit-style"]));

    // A refusal: its code and its message.
    let stop = kind(&report, Some("stop"));
    assert_eq!(
        (&stop["form"], &stop["code"], &stop["message"]),
        (
            &json!("refusal"),
            &json!("closed"),
            &json!("no checks today")
        )
    );

    // A decision: the deciding model, the menu, sees, the fallback, the
    // deadline and the cost of one run.
    let deep = kind(&report, Some("deep"));
    assert_eq!(deep["form"], "decision");
    assert_eq!(deep["ask"]["harness"], "claude");
    assert_eq!(deep["ask"]["adapter"], "claude-code");
    assert_eq!(deep["sees"], json!(["kind"]));
    assert_eq!(deep["fallback"], "fast");
    assert_eq!(deep["timeoutMs"], 2000);
    assert_eq!(deep["cost"], json!({"harnessRuns": 1, "budget": 1}));
    assert_eq!(deep["warnings"][0]["code"], "decision_tools");
    assert_eq!(deep["refusal"], Value::Null);
    let menu: Vec<(&str, &str, &str)> = deep["menu"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            (
                entry["name"].as_str().unwrap(),
                entry["when"].as_str().unwrap(),
                entry["route"]["harness"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        menu,
        [
            ("fast", "a small task", "claude"),
            ("slow", "a large task", "codex")
        ]
    );
    assert_eq!(
        deep["menu"][0]["route"]["reason"],
        "kinds.deep, the menu entry fast, as the decision chooses it"
    );

    // otherwise comes last, from the module.
    let otherwise = kind(&report, None);
    assert_eq!(otherwise["from"], "otherwise");
    assert_eq!(otherwise["route"]["adapter"], "codex");

    let text = inspect(&sandbox, &[]).stdout;
    for line in [
        "\n  impl\n    harness entry: claude (adapter claude-code)\n    provider: anthropic\n",
        "    args: go, <prompt>\n",
        &format!(
            "    route: computed by the function at {}:{line}\n",
            entry.display()
        ),
        "    applied: antony:commit-style (the default of the configuration table, unless the \
         function returns its own fields)\n",
        "    route: the refusal closed: no checks today\n",
        "    route: a decision by the model m on the harness entry claude (adapter claude-code), \
         provider anthropic\n",
        "    cost: one harness run of budgets.harnessRuns 1\n",
        "      delivers antony:release-check, through the session plugins\n",
        "    limitations: hooks_turned_off, native_skill_shadowing, native_plugin_replaced, \
         workspace_trust_hooks, skill_listing_budget, resume_outside_ravel\n",
        "\n  otherwise\n",
        "\nBudgets\n  harnessRuns: 1 runs (settings.json)\n  whole deadline: 30000 ms (the default)\n",
    ] {
        assert!(text.contains(line), "{line:?} in {text}");
    }
}

/// A launch of `kind` with the sandbox's configuration, the control of a
/// refusal that inspection names.
fn launch(sandbox: &Sandbox, kind: &str) -> Value {
    let result = sandbox.start(&["--kind", kind, "--json"]);
    let document = result.refusal(3);
    document["error"].clone()
}

#[test]
fn a_kind_that_a_launch_would_refuse_shows_the_code_of_that_refusal() {
    let sandbox = sandbox();
    let spies = [
        sandbox.recording("claude"),
        sandbox.recording("codex"),
        sandbox.recording("plain-agent"),
    ];
    let skills = sandbox.home.join(".config/ravel/skills");
    write(
        &skills.join("antony/broken.md"),
        "---\ndescription: [\n---\n",
    );
    write(
        &skills.join("antony/hooked/SKILL.md"),
        "---\ndescription: d\nhooks:\n  session-start:\n    inject: a.md\n---\n",
    );
    write(&skills.join("antony/hooked/a.md"), "a\n");
    write(&skills.join("dup/one.md"), "One.\n");
    let team = sandbox.root.join("team");
    write(&team.join("two.md"), "Two.\n");
    let mut settings: Value = serde_json::from_str(SETTINGS).unwrap();
    settings["skills"] = json!({ "schemaVersion": 2, "defaults": false, "sources": [
        {"id": "dup", "type": "local", "path": team, "roots": ["."]},
    ]});
    sandbox.settings(&settings.to_string());
    sandbox.personal_lua(&config(
        "    missing = { claude, applied = { \"antony:absent\" } },\n\
         \x20   broken = { claude, available = { \"antony:broken\" } },\n\
         \x20   conflict = { claude, available = { \"dup:one\" } },\n\
         \x20   hooked = { program = \"plain-agent\", args = { ravel.prompt }, provider = \"p\", model = \"m\", effort = \"e\", reason = \"r\", applied = { \"antony:hooked\" } },\n\
         \x20   carried = { claude, applied = { \"antony:hooked\" } },\n\
         \x20   carried_codex = { harness = \"codex\", provider = \"openai\", model = \"m\", applied = { \"antony:hooked\" } },\n\
         \x20   unadapted = { harness = \"plain\", provider = \"p\", model = \"m\" },",
        "",
    ));

    let spies: Vec<&Recorded> = spies.iter().collect();
    let report = report(&sandbox, &[], &spies);
    for (name, code) in [
        ("missing", "skill_not_found"),
        ("broken", "skill_invalid"),
        ("conflict", "skill_namespace_conflict"),
        ("hooked", "skill_hook_unsupported"),
        ("unadapted", "route_unsupported"),
    ] {
        let facts = kind(&report, Some(name));
        assert_eq!(facts["refusal"]["code"], code, "{name}: {facts:#}");
        // The control: a launch of the same kind refuses with the same code.
        assert_eq!(launch(&sandbox, name)["code"], code, "{name}");
    }
    // The adapters claude-code and codex carry the handler, so those routes
    // give full skill support, on a condition. The refused command route
    // says that it does not.
    for name in ["carried", "carried_codex"] {
        let carried = kind(&report, Some(name));
        assert_eq!(carried["refusal"], Value::Null, "{carried:#}");
        assert_eq!(carried["fullSkillSupport"]["given"], true, "{carried:#}");
    }
    assert_eq!(
        kind(&report, Some("carried_codex"))["skills"]["channels"]["available"],
        "developer message"
    );
    let limits = kind(&report, Some("carried_codex"))["limitations"]
        .as_array()
        .unwrap();
    assert!(limits.contains(&json!("delegate_compaction")));
    for unrelated in [
        "pending_write_compaction",
        "parent_reply",
        "reply_compaction",
        "revised_question",
    ] {
        assert!(!limits.contains(&json!(unrelated)), "{limits:?}");
    }
    assert_eq!(
        kind(&report, Some("hooked"))["fullSkillSupport"]["given"],
        false
    );
    unstarted(&sandbox, &spies);
    let text = inspect(&sandbox, &[]).stdout;
    assert!(
        text.contains(
            "    refuses as skill_not_found: the skill selection names the skill \"antony:absent\""
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "    full skill support: yes, because the adapter claude-code carries every handler \
             of the applied skills, on the condition that Claude Code runs hooks"
        ),
        "{text}"
    );
}

#[test]
fn a_decision_warns_about_its_budget_and_its_deadline() {
    let sandbox = sandbox();
    let decision = |fields: &str| {
        config(
            &format!(
                "    deep = ravel.decide {{ ask = {{ claude }}, choose = {{ fast = {{ route = {{ \
                 claude }}, when = \"small\" }} }}{fields} }},"
            ),
            "",
        )
    };
    let mut settings: Value = serde_json::from_str(SETTINGS).unwrap();
    settings["skills"] = json!({ "schemaVersion": 2, "defaults": false });
    sandbox.settings(&settings.to_string());

    // No budget and no fallback: every launch refuses.
    sandbox.personal_lua(&decision(""));
    let deep = kind(&report(&sandbox, &[], &[]), Some("deep")).clone();
    assert_eq!(
        deep["warnings"][0]["code"], "decision_no_budget",
        "{deep:#}"
    );
    assert_eq!(deep["refusal"]["code"], "decision_failed");
    assert_eq!(launch(&sandbox, "deep")["code"], "decision_failed");

    // A fallback takes the refusal away, and the warning stays.
    sandbox.personal_lua(&decision(", fallback = \"fast\""));
    let deep = kind(&report(&sandbox, &[], &[]), Some("deep")).clone();
    assert_eq!(deep["warnings"][0]["code"], "decision_no_budget");
    assert_eq!(deep["refusal"], Value::Null);

    // With a budget, a timeoutMs over the deadline after the reserve warns.
    settings["budgets"] = json!({ "harnessRuns": 1 });
    sandbox.settings(&settings.to_string());
    sandbox.personal_lua(&decision(", fallback = \"fast\", timeoutMs = 600000"));
    let deep = kind(&report(&sandbox, &[], &[]), Some("deep")).clone();
    assert_eq!(deep["warnings"].as_array().unwrap().len(), 2, "{deep:#}");
    assert_eq!(deep["warnings"][0]["code"], "decision_short_deadline");
    let text = inspect(&sandbox, &[]).stdout;
    assert!(
        text.contains("    warning decision_short_deadline: "),
        "{text}"
    );
}

#[test]
fn kind_limits_the_kinds_and_the_skills_to_one_launch() {
    let sandbox = sandbox();
    write(
        &sandbox.home.join(".config/ravel/skills/other/tool.md"),
        "A tool.\n",
    );
    sandbox.personal_lua(&config(
        "    impl = { claude, applied = { \"antony:commit-style\" } },\n\
         \x20   docs = { claude, available = { \"other:*\" } },",
        "  otherwise = { claude, applied = {} },\n",
    ));
    let identifiers = |report: &Value| -> Vec<String> {
        report["skills"]
            .as_array()
            .unwrap()
            .iter()
            .map(|skill| skill["identifier"].as_str().unwrap().to_owned())
            .collect()
    };
    let all = report(&sandbox, &[], &[]);
    assert_eq!(all["kinds"].as_array().unwrap().len(), 3);
    assert_eq!(
        identifiers(&all),
        ["antony:commit-style", "antony:release-check", "other:tool"]
    );

    let one = report(&sandbox, &["--kind", "impl"], &[]);
    assert_eq!(one["kinds"].as_array().unwrap().len(), 1);
    assert_eq!(one["kinds"][0]["kind"], "impl");
    assert_eq!(identifiers(&one), ["antony:commit-style"]);
    // The namespaces stay whole.
    assert_eq!(one["namespaces"], all["namespaces"]);

    let pattern = report(&sandbox, &["--kind", "docs"], &[]);
    assert_eq!(identifiers(&pattern), ["other:tool"]);

    // A kind without its own entry takes otherwise, as a launch does.
    let unlisted = report(&sandbox, &["--kind", "review"], &[]);
    assert_eq!(unlisted["kinds"][0]["kind"], "review");
    assert_eq!(unlisted["kinds"][0]["from"], "otherwise");
    assert_eq!(identifiers(&unlisted), Vec::<String>::new());
    let text = inspect(&sandbox, &["--kind", "review"]).stdout;
    assert!(
        text.contains("\nKinds\n  review (from otherwise)\n"),
        "{text}"
    );

    // Without otherwise, the kind refuses as a launch refuses it.
    sandbox.personal_lua(&config("    impl = { claude },", ""));
    let unrouted = report(&sandbox, &["--kind", "review"], &[]);
    assert_eq!(unrouted["kinds"][0]["refusal"]["code"], "kind_not_routed");
    assert_eq!(launch(&sandbox, "review")["code"], "kind_not_routed");

    let empty = inspect(&sandbox, &["--kind", "", "--json"]).refusal(2);
    assert_eq!(empty["error"]["code"], "malformed_input");
}

#[test]
fn a_load_phase_that_fails_refuses_with_exit_three() {
    let sandbox = sandbox();
    let spy = sandbox.recording("claude");
    sandbox.personal_lua(UNPARSED);
    let refusal = inspect(&sandbox, &["--json"]).refusal(3);
    assert_eq!(refusal["error"]["code"], "config_parse_failed", "{refusal}");

    // A harness run in the load phase ends the evaluation, so inspection
    // never spends one.
    sandbox.personal_lua(&config("", "").replacen(
        "return {",
        "ravel.run_harness { harness = \"claude\", args = {} }\nreturn {",
        1,
    ));
    let refusal = inspect(&sandbox, &["--json"]).refusal(3);
    assert_eq!(
        refusal["error"]["code"], "host_request_invalid",
        "{refusal}"
    );
    unstarted(&sandbox, &[&spy]);
}
