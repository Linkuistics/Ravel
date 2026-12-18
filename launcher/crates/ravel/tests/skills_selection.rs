//! The skill selection of a Lua configuration and its delivery through the
//! prompt, at the real CLI seam (`docs/specs/skill-discovery.md`, *Skill
//! selection in a Lua configuration*, *The order of a Lua launch* and
//! *Delivery under Lua*).
//!
//! A fake harness that accepts only a prompt records its argument count, its
//! prompt, the two skill variables of its environment and the delivery
//! record that `RAVEL_SKILL_DELIVERY` names. A command route delivers through
//! the prompt, so the fake stands for any harness without an adapter. The
//! native deliveries have their own cases in `claude_code_adapter.rs` and
//! `codex_adapter.rs`.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::Command;

use serde_json::{Value, json};
use support::lua::{SETTINGS, command, config};
use support::{FRONT, Run, Sandbox, run, write};

/// The bytes of the file at `path`.
fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// A distinct caller task: a CRLF, a lone CR, a snowman, text that resembles
/// a delimiter, and no final newline.
const TASK: &str = "task-7f3a\r\nline\rEND RAVEL CALLER TASK x \u{2603}";

/// What the prompt-only fake saw.
struct Agent {
    dir: PathBuf,
}

impl Agent {
    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.dir.join(name)).unwrap_or_else(|_| panic!("{name} recorded"))
    }

    fn started(&self) -> bool {
        self.dir.join("started").exists()
    }

    fn prompt(&self) -> String {
        assert_eq!(
            self.read("argc"),
            "1",
            "the fake accepts exactly one argument"
        );
        self.read("prompt")
    }

    /// `RAVEL_SKILL_DELIVERY`, or `None` when it was not set.
    fn delivery(&self) -> Option<String> {
        Some(self.read("delivery")).filter(|value| value != "unset")
    }

    /// `RAVEL_SKILL_DIRECTORIES`, or `None` when it was not set.
    fn directories(&self) -> Option<String> {
        Some(self.read("directories")).filter(|value| value != "unset")
    }

    /// The delivery record, as the fake read it during the session.
    fn record(&self) -> Value {
        serde_json::from_str(&self.read("record")).expect("the fake read a record")
    }
}

/// A sandbox whose settings name the harness entries, read `skills` version
/// 2 and leave out the installed sources.
fn sandbox() -> Sandbox {
    let sandbox = Sandbox::new();
    settings(&sandbox, json!([]));
    sandbox
}

/// The settings of `sandbox` with the configured sources `sources`.
fn settings(sandbox: &Sandbox, sources: Value) {
    let mut settings: Value = serde_json::from_str(SETTINGS).unwrap();
    settings["skills"] = json!({ "schemaVersion": 2, "defaults": false, "sources": sources });
    sandbox.settings(&settings.to_string());
}

/// The prompt-only fake `prompt-agent` on the private `PATH`.
fn agent(sandbox: &Sandbox) -> Agent {
    let dir = sandbox.tmp.join("prompt-agent.record");
    fs::create_dir_all(&dir).unwrap();
    let script = sandbox.bin.join("prompt-agent");
    write(
        &script,
        &format!(
            "#!/bin/sh\nd={dir:?}\n: > \"$d/started\"\nprintf '%s' \"$#\" > \"$d/argc\"\n\
             printf '%s' \"$1\" > \"$d/prompt\"\n\
             printf '%s' \"${{RAVEL_SKILL_DELIVERY-unset}}\" > \"$d/delivery\"\n\
             printf '%s' \"${{RAVEL_SKILL_DIRECTORIES-unset}}\" > \"$d/directories\"\n\
             if [ -n \"${{RAVEL_SKILL_DELIVERY-}}\" ]; then cat \"$RAVEL_SKILL_DELIVERY\" > \
             \"$d/record\"; fi\nexec {FRONT:?} end-session done\n"
        ),
    );
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    Agent { dir }
}

/// The command route to the prompt-only fake, with the prepared prompt as its
/// one argument.
fn prompt_route() -> String {
    command("prompt-agent", "{ ravel.prompt }")
}

/// A configuration that routes `impl` to `route`, with the configuration
/// table's own `fields`.
fn routing(route: &str, fields: &str) -> String {
    config(&format!("    impl = {route},"), fields)
}

/// A skill file at `relative` in the owner skill directory.
fn owner(sandbox: &Sandbox, relative: &str, source: &str) -> PathBuf {
    let path = sandbox.home.join(".config/ravel/skills").join(relative);
    write(&path, source);
    path
}

/// `start-session --kind KIND --json --prompt PROMPT`, with `RAVEL_SKILL_*`
/// values that a stale enclosing session left behind.
fn launch(sandbox: &Sandbox, kind: &str, prompt: &str) -> Run {
    let mut launch = sandbox.command();
    launch
        .args([
            "start-session",
            "--kind",
            kind,
            "--json",
            "--prompt",
            prompt,
        ])
        .env("RAVEL_SKILL_DELIVERY", "/stale/delivery.json")
        .env("RAVEL_SKILL_DIRECTORIES", "/stale/directories.json");
    run(&mut launch)
}

/// The refusal of `run`, with `code` at the stage `skills` and exit 3.
fn refused(run: &Run, code: &str) -> Value {
    let document = run.refusal(3);
    let error = &document["error"];
    assert_eq!(error["code"], code, "{document}");
    assert_eq!(error["stage"], "skills", "{document}");
    error.clone()
}

/// The caller block at the end of a prepared prompt holds `task` exactly.
fn caller_block(prompt: &str, task: &str) {
    let at = prompt
        .find("\n\nCaller task\nBEGIN RAVEL CALLER TASK ")
        .expect("label");
    let block = &prompt[at + "\n\nCaller task\n".len()..];
    let nonce = &block["BEGIN RAVEL CALLER TASK ".len()..][..32];
    assert_eq!(
        block,
        format!("BEGIN RAVEL CALLER TASK {nonce}\n{task}\nEND RAVEL CALLER TASK {nonce}\n")
    );
}

/// The entries of the cache directory `name`, or none.
fn cache_entries(sandbox: &Sandbox, name: &str) -> Vec<String> {
    let dir = sandbox.home.join(".cache/ravel/skills/v1").join(name);
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The owner namespace `antony` with a file skill, a directory skill with a
/// resource, and a skill that no test selects.
fn antony(sandbox: &Sandbox) {
    owner(
        sandbox,
        "antony/commit-style.md",
        "---\ndescription: Write commit messages in the house style.\n---\nUse the imperative \
         mood in the subject line.\n",
    );
    owner(
        sandbox,
        "antony/release-check/SKILL.md",
        "Check a release before it ships.\n\nRead notes.md for the list.\n",
    );
    owner(
        sandbox,
        "antony/release-check/notes.md",
        "The release notes.\n",
    );
    owner(
        sandbox,
        "antony/unused.md",
        "A skill that no kind selects.\n",
    );
}

#[test]
fn an_empty_selection_delivers_the_original_prompt_byte_for_byte() {
    let sandbox = sandbox();
    antony(&sandbox);
    let agent = agent(&sandbox);
    for fields in [
        "",
        "  applied = {}, available = {},\n",
        "  bare_names = { \"antony\" },\n",
    ] {
        sandbox.personal_lua(&routing(&prompt_route(), fields));
        let notice = launch(&sandbox, "impl", TASK).report();
        assert_eq!(agent.prompt(), TASK, "{fields}");
        assert_eq!(agent.delivery(), None, "{fields}");
        assert_eq!(agent.directories(), None, "{fields}");
        assert_eq!(notice["skills"], Value::Null, "{fields}");
    }
    assert!(cache_entries(&sandbox, "deliveries").is_empty());
    assert!(cache_entries(&sandbox, "snapshots").is_empty());
}

#[test]
fn the_prompt_only_harness_receives_the_preamble_and_the_exact_task() {
    let sandbox = sandbox();
    antony(&sandbox);
    let agent = agent(&sandbox);
    sandbox.personal_lua(&routing(
        &prompt_route(),
        "  applied = { \"antony:commit-style\" },\n  available = { \"antony:release-check\" },\n  \
         bare_names = { \"antony\" },\n",
    ));
    let run = launch(&sandbox, "impl", TASK);
    let notice = run.report();
    let prompt = agent.prompt();
    let record = agent.record();
    let preamble = record["instructions"].as_str().unwrap();
    assert!(prompt.starts_with(preamble), "{prompt}");
    assert!(preamble.starts_with("Ravel skill delivery\n"), "{preamble}");
    caller_block(&prompt, TASK);
    for part in [
        "Applied skill 1: \"antony:commit-style\"",
        "Use the imperative mood in the subject line.",
        "- \"antony:release-check\": Check a release before it ships.",
        "- \"commit-style\" names \"antony:commit-style\".",
        "- \"release-check\" names \"antony:release-check\".",
        "RAVEL_SKILL_DELIVERY",
    ] {
        assert!(preamble.contains(part), "{part:?} in {preamble}");
    }
    // An available skill reaches the agent as its catalogue entry only.
    assert!(
        !preamble.contains("Read notes.md for the list."),
        "{preamble}"
    );
    assert!(!preamble.contains("unused"), "{preamble}");

    // The managed process sees the record and no stale value.
    let path = agent.delivery().expect("RAVEL_SKILL_DELIVERY");
    assert_eq!(agent.directories(), None);
    assert_eq!(notice["skills"]["deliveryPath"], path.as_str());
    assert!(path.ends_with("/delivery.json"), "{path}");
    let bytes = read(&path);
    assert!(
        !bytes.contains("task-7f3a"),
        "the record holds no caller byte"
    );
    assert_eq!(record["applied"][0]["id"], "antony:commit-style");
    assert_eq!(record["applied"][0]["directory"], Value::Null);
    assert_eq!(record["available"][0]["id"], "antony:release-check");
    assert_eq!(
        record["available"][0]["description"],
        "Check a release before it ships."
    );
    assert_eq!(
        record["bareNames"],
        json!([
            {"name": "commit-style", "id": "antony:commit-style"},
            {"name": "release-check", "id": "antony:release-check"},
        ])
    );
    assert_eq!(record["hooks"], json!([]));

    // The retained files are readable outside the working directory.
    let file = record["applied"][0]["file"].as_str().unwrap();
    assert!(
        file.contains("/.cache/ravel/skills/v1/snapshots/"),
        "{file}"
    );
    assert!(read(file).contains("imperative mood"));
    let directory = record["available"][0]["directory"].as_str().unwrap();
    assert_eq!(
        read(&format!("{directory}/notes.md")),
        "The release notes.\n"
    );

    // The notice describes the delivery, and no log shows a prompt or a body.
    let skills = &notice["skills"];
    assert_eq!(skills["sources"][0]["namespace"], "antony");
    assert_eq!(skills["sources"][0]["place"], "owner");
    assert_eq!(skills["sources"][0]["disposition"], "captured");
    assert_eq!(skills["applied"], json!(["antony:commit-style"]));
    assert_eq!(skills["available"], json!(["antony:release-check"]));
    assert_eq!(skills["channel"], "prompt");
    assert_eq!(skills["originalPrompt"]["bytes"], TASK.len());
    assert_eq!(skills["prompt"]["bytes"], prompt.len());
    assert_eq!(notice["selection"]["args"], json!(["<prompt>"]));
    for secret in ["task-7f3a", "imperative mood", "Ravel skill delivery"] {
        assert!(!run.stderr.contains(secret), "{secret} in {}", run.stderr);
    }
    let mut plain = sandbox.command();
    plain.args(["start-session", "--kind", "impl", "--prompt", TASK]);
    let plain = support::run(&mut plain);
    assert_eq!(plain.code, Some(0), "{}", plain.stderr);
    for secret in ["task-7f3a", "imperative mood", "Ravel skill delivery"] {
        assert!(
            !plain.stderr.contains(secret),
            "{secret} in {}",
            plain.stderr
        );
    }
}

#[test]
fn each_marker_places_its_text_and_a_route_without_a_marker_gets_none() {
    let sandbox = sandbox();
    antony(&sandbox);
    let recorded = sandbox.recording("plain-agent");
    let fields = "  applied = { \"antony:commit-style\" },\n";
    sandbox.personal_lua(&routing(
        &command(
            "plain-agent",
            "{ ravel.preamble, \"--task=\" .. ravel.original_prompt, ravel.prompt }",
        ),
        fields,
    ));
    let notice = launch(&sandbox, "impl", TASK).report();
    let argv = recorded.argv().unwrap();
    assert_eq!(argv.len(), 3, "{argv:?}");
    assert!(argv[0].starts_with("Ravel skill delivery\n"), "{argv:?}");
    assert!(!argv[0].contains("task-7f3a"), "the preamble holds no task");
    assert_eq!(argv[1], format!("--task={TASK}"));
    assert!(
        argv[2].starts_with(&argv[0]),
        "the prompt opens with the preamble"
    );
    caller_block(&argv[2], TASK);
    assert_eq!(
        notice["selection"]["args"],
        json!(["<preamble>", "--task=<original-prompt>", "<prompt>"])
    );
    assert!(!notice.to_string().contains("task-7f3a"), "{notice}");

    // A route without a marker receives no prompt and no skill text.
    let fixed = sandbox.recording("fixed-agent");
    sandbox.personal_lua(&routing(&command("fixed-agent", "{ \"fixed\" }"), fields));
    launch(&sandbox, "impl", TASK).report();
    assert_eq!(fixed.argv().unwrap(), ["fixed"]);

    // With an empty selection, the preamble is empty and the prompt is the
    // original.
    let empty = sandbox.recording("empty-agent");
    sandbox.personal_lua(&routing(
        &command(
            "empty-agent",
            "{ ravel.preamble, ravel.original_prompt, ravel.prompt }",
        ),
        "",
    ));
    launch(&sandbox, "impl", TASK).report();
    assert_eq!(empty.argv().unwrap(), ["", TASK, TASK]);
}

#[test]
fn a_harness_route_receives_the_prepared_prompt_through_its_adapter() {
    let sandbox = sandbox();
    antony(&sandbox);
    let claude = sandbox.recording("claude");
    sandbox.personal_lua(&routing(
        "claude",
        "  applied = { \"antony:commit-style\" },\n",
    ));
    let notice = launch(&sandbox, "impl", TASK).report();
    let argv = claude.argv().unwrap();
    assert_eq!(argv[..2], ["--model", "m"]);
    let prompt = argv.last().unwrap();
    assert_eq!(notice["selection"]["effort"], json!(null));
    assert!(prompt.starts_with("Ravel skill delivery\n"), "{argv:?}");
    assert!(prompt.contains("The system prompt holds"), "{prompt}");
    caller_block(prompt, TASK);
    assert_eq!(notice["skills"]["channel"], "claude-code");
}

#[test]
fn a_route_field_replaces_the_default_and_bases_that_both_set_it_conflict() {
    let sandbox = sandbox();
    antony(&sandbox);
    let agent = agent(&sandbox);
    let route = prompt_route();
    sandbox.personal_lua(&config(
        &format!(
            "    impl = {route},\n    empty = {{ {route}, applied = {{}} }},\n    \
             other = {{ {route}, applied = {{ \"antony:release-check\" }} }},\n    \
             computed = function(request) return {{ {route}, applied = {{ \"antony:unused\" }} \
             }} end,"
        ),
        "  applied = { \"antony:commit-style\" },\n",
    ));
    let applied = |kind: &str| -> Value {
        let notice = launch(&sandbox, kind, TASK).report();
        notice["skills"]["applied"].clone()
    };
    assert_eq!(applied("impl"), json!(["antony:commit-style"]));
    assert_eq!(applied("other"), json!(["antony:release-check"]));
    assert_eq!(applied("computed"), json!(["antony:unused"]));
    assert_eq!(applied("empty"), Value::Null);
    assert_eq!(agent.prompt(), TASK);

    sandbox.personal_lua(&config(
        "    impl = { { applied = { \"antony:unused\" } }, { applied = { \
         \"antony:commit-style\" } }, program = \"prompt-agent\", args = { ravel.prompt }, \
         provider = \"p\", model = \"m\", effort = \"e\" },",
        "",
    ));
    let document = launch(&sandbox, "impl", TASK).refusal(3);
    assert_eq!(document["error"]["code"], "route_conflict", "{document}");
    assert!(!agent.started() || agent.prompt() == TASK);
}

#[test]
fn applied_keeps_its_order_and_available_follows_identifier_order() {
    let sandbox = sandbox();
    let agent = agent(&sandbox);
    for name in ["zeta", "alpha", "mid"] {
        owner(
            &sandbox,
            &format!("a/{name}.md"),
            &format!("Skill {name}.\n"),
        );
    }
    owner(&sandbox, "b/one.md", "Skill one.\n");
    for name in ["y", "x"] {
        owner(
            &sandbox,
            &format!("c/{name}.md"),
            &format!("Skill {name}.\n"),
        );
    }
    sandbox.personal_lua(&routing(
        &prompt_route(),
        "  applied = { \"b:one\", \"a:*\", \"a:alpha\" },\n  available = { \"c:*\", \"a:*\" },\n",
    ));
    let notice = launch(&sandbox, "impl", "t").report();
    assert_eq!(
        notice["skills"]["applied"],
        json!(["b:one", "a:alpha", "a:mid", "a:zeta"])
    );
    assert_eq!(notice["skills"]["available"], json!(["c:x", "c:y"]));
    let record = agent.record();
    let ids: Vec<&str> = record["applied"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["b:one", "a:alpha", "a:mid", "a:zeta"]);
    let preamble = record["instructions"].as_str().unwrap();
    let one = preamble.find("Applied skill 1: \"b:one\"").unwrap();
    let four = preamble.find("Applied skill 4: \"a:zeta\"").unwrap();
    assert!(one < four);

    for (fields, at) in [
        ("  applied = { \"a:alpha\", \"a:alpha\" },\n", "applied[2]"),
        ("  available = { \"a:*\", \"a:*\" },\n", "available[2]"),
        ("  bare_names = { \"a\", \"a\" },\n", "bare_names[2]"),
        ("  applied = { \"a\" },\n", "applied[1]"),
        ("  applied = { \"a:Alpha\" },\n", "applied[1]"),
        ("  bare_names = { \"a:*\" },\n", "bare_names[1]"),
    ] {
        sandbox.personal_lua(&routing(&prompt_route(), fields));
        let document = launch(&sandbox, "impl", "t").refusal(3);
        assert_eq!(document["error"]["code"], "config_invalid", "{document}");
        assert!(
            document["error"]["message"].as_str().unwrap().contains(at),
            "{at}: {document}"
        );
    }
    // A repeat inside a route names the route's path.
    sandbox.personal_lua(&config(
        &format!(
            "    impl = {{ {}, applied = {{ \"a:mid\", \"a:mid\" }} }},",
            prompt_route()
        ),
        "",
    ));
    let document = launch(&sandbox, "impl", "t").refusal(3);
    assert!(
        document["error"]["message"]
            .as_str()
            .unwrap()
            .contains("kinds.impl.applied[2]"),
        "{document}"
    );
}

#[test]
fn references_that_name_nothing_or_an_invalid_skill_refuse_before_the_launch() {
    let sandbox = sandbox();
    let agent = agent(&sandbox);
    owner(&sandbox, "p/good.md", "Good.\n");
    owner(&sandbox, "p/same.md", "Same in p.\n");
    owner(&sandbox, "p/broken.md", "---\nname: other\n---\nBroken.\n");
    owner(&sandbox, "q/same.md", "Same in q.\n");
    let pack = sandbox.root.join("sources/pack");
    write(&pack.join("one.md"), "One.\n");
    owner(&sandbox, "pack/two.md", "Two.\n");
    settings(
        &sandbox,
        json!([{ "id": "pack", "type": "local", "path": pack, "roots": ["."] }]),
    );
    let cases = [
        (
            "  applied = { \"nowhere:*\" },\n",
            "skill_not_found",
            "nowhere",
        ),
        (
            "  applied = { \"p:absent\" },\n",
            "skill_not_found",
            "p:absent",
        ),
        ("  available = { \"p:*\" },\n", "skill_invalid", "p:broken"),
        (
            "  applied = { \"p:broken\" },\n",
            "skill_invalid",
            "differs from its bare name",
        ),
        (
            "  available = { \"p:good\", \"p:same\", \"q:*\" },\n  bare_names = { \"p\", \"q\" },\n",
            "skill_bare_name_conflict",
            "p:same and q:same",
        ),
        (
            "  applied = { \"pack:one\" },\n",
            "skill_namespace_conflict",
            "pack",
        ),
        (
            "  applied = { \"p:good\" },\n  bare_names = { \"pack\" },\n",
            "skill_namespace_conflict",
            "pack",
        ),
    ];
    for (fields, code, named) in cases {
        sandbox.personal_lua(&routing(&prompt_route(), fields));
        let error = refused(&launch(&sandbox, "impl", "t"), code);
        let message = error["message"].as_str().unwrap();
        assert!(message.contains(named), "{named}: {error}");
        assert!(!agent.started(), "{fields}: the harness launched");
    }
    let remedy = |fields: &str| -> String {
        sandbox.personal_lua(&routing(&prompt_route(), fields));
        refused(&launch(&sandbox, "impl", "t"), "skill_not_found")["remedy"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert!(remedy("  applied = { \"nowhere:x\" },\n").contains("inspect-config"));

    // The controls: the good skills named one by one launch, and so does
    // each namespace alone in the bare-name map.
    sandbox.personal_lua(&routing(
        &prompt_route(),
        "  available = { \"p:good\", \"p:same\", \"q:same\" },\n  bare_names = { \"q\" },\n",
    ));
    let notice = launch(&sandbox, "impl", "t").report();
    assert_eq!(
        notice["skills"]["bareNames"],
        json!([{"name": "same", "id": "q:same"}])
    );
}

#[test]
fn a_broken_source_that_no_reference_names_refuses_nothing_and_only_named_sources_are_captured() {
    let sandbox = sandbox();
    let agent = agent(&sandbox);
    owner(&sandbox, "mine/one.md", "One.\n");
    owner(&sandbox, "spare/two.md", "Two.\n");
    settings(
        &sandbox,
        json!([{ "id": "gone", "type": "local", "path": sandbox.root.join("absent"), "roots": ["."] }]),
    );
    sandbox.personal_lua(&routing(&prompt_route(), "  applied = { \"mine:one\" },\n"));
    let notice = launch(&sandbox, "impl", "t").report();
    assert_eq!(notice["skills"]["sources"].as_array().unwrap().len(), 1);
    assert_eq!(cache_entries(&sandbox, "snapshots").len(), 1);
    assert!(agent.started());

    sandbox.personal_lua(&routing(&prompt_route(), "  applied = { \"gone:*\" },\n"));
    refused(&launch(&sandbox, "impl", "t"), "skill_source_missing");
    assert_eq!(cache_entries(&sandbox, "snapshots").len(), 1);
}

#[test]
fn two_launches_of_one_selection_share_a_record_and_a_change_gives_a_new_one() {
    let sandbox = sandbox();
    let agent = agent(&sandbox);
    let skill = owner(&sandbox, "mine/one.md", "Version one.\n");
    sandbox.personal_lua(&routing(&prompt_route(), "  applied = { \"mine:one\" },\n"));
    launch(&sandbox, "impl", "first task").report();
    let first = agent.delivery().unwrap();
    launch(&sandbox, "impl", "second task").report();
    assert_eq!(
        agent.delivery().unwrap(),
        first,
        "one selection, one record"
    );
    assert_eq!(cache_entries(&sandbox, "deliveries").len(), 1);

    write(&skill, "Version two.\n");
    launch(&sandbox, "impl", "third task").report();
    let second = agent.delivery().unwrap();
    assert_ne!(second, first);
    // The earlier record and its snapshot keep their bytes for its session.
    let earlier: Value = serde_json::from_str(&read(&first)).unwrap();
    let file = earlier["applied"][0]["file"].as_str().unwrap();
    assert_eq!(read(file), "Version one.\n");
    assert!(agent.prompt().contains("Version two."));
}

#[test]
fn a_count_over_its_bound_refuses_and_the_bound_itself_passes() {
    let sandbox = sandbox();
    let agent = agent(&sandbox);
    for index in 0..65 {
        owner(
            &sandbox,
            &format!("many/s{index:02}.md"),
            &format!("Skill {index}.\n"),
        );
    }
    let names = |count: usize| -> String {
        (0..count)
            .map(|index| format!("\"many:s{index:02}\""))
            .collect::<Vec<_>>()
            .join(", ")
    };
    sandbox.personal_lua(&routing(
        &prompt_route(),
        &format!("  applied = {{ {} }},\n", names(64)),
    ));
    let notice = launch(&sandbox, "impl", "t").report();
    assert_eq!(notice["skills"]["applied"].as_array().unwrap().len(), 64);
    sandbox.personal_lua(&routing(&prompt_route(), "  applied = { \"many:*\" },\n"));
    let error = refused(&launch(&sandbox, "impl", "t"), "skill_limit_exceeded");
    assert!(
        error["message"].as_str().unwrap().contains("65 skills"),
        "{error}"
    );
    // The same 65 skills as available pass their own bound.
    sandbox.personal_lua(&routing(&prompt_route(), "  available = { \"many:*\" },\n"));
    launch(&sandbox, "impl", "t").report();
    assert_eq!(agent.record()["available"].as_array().unwrap().len(), 65);
}

#[test]
fn an_applied_skill_with_a_hook_refuses_on_a_route_without_handlers_and_launches_as_available() {
    let sandbox = sandbox();
    let agent = agent(&sandbox);
    let claude = sandbox.recording("claude");
    let codex = sandbox.recording("codex");
    owner(
        &sandbox,
        "mine/logged/SKILL.md",
        "---\ndescription: Log each delegate reply.\nhooks:\n  delegate-reply:\n    run: \
         [bin/log]\n---\nLog.\n",
    );
    let program = owner(&sandbox, "mine/logged/bin/log", "#!/bin/sh\nexit 0\n");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    sandbox.personal_lua(&routing(
        &prompt_route(),
        "  applied = { \"mine:logged\" },\n",
    ));
    let error = refused(&launch(&sandbox, "impl", "t"), "skill_hook_unsupported");
    let message = error["message"].as_str().unwrap();
    assert!(
        message.contains("mine:logged") && message.contains("delegate-reply"),
        "{error}"
    );
    assert!(message.contains("run bin/log"), "{error}");
    let remedy = error["remedy"].as_str().unwrap();
    assert!(!remedy.contains("available"), "{error}");
    assert!(remedy.contains("harness route"), "{error}");
    assert!(!agent.started());
    // The control: the adapters claude-code and codex carry the handler, so
    // the same selection launches there.
    sandbox.personal_lua(&routing("claude", "  applied = { \"mine:logged\" },\n"));
    launch(&sandbox, "impl", "t").report();
    assert!(claude.argv().is_some());
    sandbox.personal_lua(&routing(
        "{ harness = \"codex\", provider = \"openai\", model = \"m\" }",
        "  applied = { \"mine:logged\" },\n",
    ));
    launch(&sandbox, "impl", "t").report();
    assert!(codex.argv().is_some());
    sandbox.personal_lua(&routing(
        &prompt_route(),
        "  available = { \"mine:logged\" },\n",
    ));
    launch(&sandbox, "impl", "t").report();
    assert_eq!(agent.record()["hooks"], json!([]));
}

#[test]
fn the_worker_reads_no_skill_and_receives_only_the_original_prompt() {
    let sandbox = sandbox();
    owner(&sandbox, "mine/one.md", "One.\n");
    let agent = agent(&sandbox);
    let route = prompt_route();
    sandbox.personal_lua(&config(
        &format!(
            "    impl = function(request) local _ = request.skills return {route} end,\n    \
             task = function(request) return {{ {route}, applied = {{ \"mine:one\" }}, \
             reason = request.originalPrompt }} end,"
        ),
        "",
    ));
    let document = launch(&sandbox, "impl", "t").refusal(3);
    assert_eq!(document["error"]["code"], "selection_threw", "{document}");
    assert!(
        document["error"]["message"]
            .as_str()
            .unwrap()
            .contains("request has no field `skills`"),
        "{document}"
    );
    // The control: the function sees the original prompt, and the delivery
    // follows the evaluation.
    let notice = launch(&sandbox, "task", "the original").report();
    assert_eq!(notice["selection"]["reason"], "the original");
    assert_eq!(notice["skills"]["applied"], json!(["mine:one"]));
    caller_block(&agent.prompt(), "the original");
}

#[test]
fn version_1_settings_refuse_a_lua_launch_and_skills_resolve_refuses_beside_config_lua() {
    let sandbox = sandbox();
    sandbox.personal_lua(&routing(&prompt_route(), ""));
    let mut settings: Value = serde_json::from_str(SETTINGS).unwrap();
    settings["skills"] = json!({ "schemaVersion": 1, "sources": [], "mandatory": [] });
    sandbox.settings(&settings.to_string());
    let document = launch(&sandbox, "impl", "t").refusal(2);
    assert_eq!(document["error"]["code"], "settings_invalid", "{document}");
    assert_eq!(document["error"]["location"], "skills.schemaVersion");

    let resolve = |sandbox: &Sandbox| {
        let mut command: Command = sandbox.command();
        command.args(["skills", "resolve", "--json"]);
        run(&mut command)
    };
    let refused = resolve(&sandbox);
    assert_eq!(refused.code, Some(2), "{}", refused.stderr);
    assert!(
        refused.stderr.contains("command_language_unsupported"),
        "{}",
        refused.stderr
    );
    for command in ["inspect-config", "preview-session"] {
        assert!(
            refused.stderr.contains(command),
            "{command} in {}",
            refused.stderr
        );
    }
    // The control: without a configuration entry, the command resolves.
    fs::remove_file(sandbox.personal_lua_path()).unwrap();
    sandbox.settings(SETTINGS);
    let resolved = resolve(&sandbox);
    assert_eq!(resolved.code, Some(0), "{}", resolved.stderr);
}

fn trust_projects(sandbox: &Sandbox) {
    let mut settings: Value = serde_json::from_str(SETTINGS).unwrap();
    settings["trustedProjectRoots"] = json!([sandbox.root]);
    settings["skills"] = json!({"schemaVersion": 2, "defaults": false});
    sandbox.settings(&settings.to_string());
}

fn inspect_project(sandbox: &Sandbox) -> Value {
    let output = run(sandbox
        .command()
        .args(["inspect-config", "--json", "--kind", "impl"]));
    assert_eq!(output.code, Some(0), "{}", output.stderr);
    serde_json::from_str(&output.stdout).unwrap()
}

#[test]
fn project_skills_inherit_individually_and_shadow_only_bare_names() {
    let sandbox = sandbox();
    trust_projects(&sandbox);
    let agent = agent(&sandbox);
    owner(&sandbox, "team/style.md", "Owner style.");
    sandbox.personal_lua(&routing(
        &prompt_route(),
        "available = { 'team:*' }, bare_names = { 'team' },",
    ));
    write(
        &sandbox.root.join(".ravel/skills/style.md"),
        "Parent style.",
    );
    write(
        &sandbox.root.join(".ravel/skills/shared.md"),
        "Shared guidance.",
    );
    sandbox.file(".ravel/skills/style/SKILL.md", "Repo style.");
    sandbox.file(".ravel/skills/style/notes", "Local resource.");
    let inspection = inspect_project(&sandbox);
    let expected = json!(["project-1:style", "project-2:shared", "team:style"]);
    assert_eq!(
        inspection["kinds"][0]["skills"]["delivers"]["available"], expected,
        "{inspection}"
    );
    assert_eq!(inspection["skills"].as_array().unwrap().len(), 3);
    assert!(!sandbox.home.join(".cache").exists());
    let notice = launch(&sandbox, "impl", TASK).report();
    assert_eq!(notice["skills"]["available"], expected);
    assert_eq!(notice["skills"]["sources"][0]["place"], "project");
    let record = agent.record();
    assert_eq!(
        record["bareNames"],
        json!([
            {"name":"shared","id":"project-2:shared"},
            {"name":"style","id":"project-1:style"}
        ])
    );
    let dir = record["available"][0]["directory"].as_str().unwrap();
    assert_eq!(read(&format!("{dir}/notes")), "Local resource.");
    assert!(!agent.prompt().contains("Parent style."));
    assert!(agent.prompt().contains("Repo style."));
}

#[test]
fn project_configuration_replaces_the_route_and_explicit_config_wins() {
    let sandbox = sandbox();
    let personal = sandbox.personal_lua(&routing(&prompt_route(), ""));
    let agent = agent(&sandbox);
    let claude = sandbox.recording("claude");
    let parent = sandbox.root.join(".ravel/config.lua");
    write(&parent, &config("impl = claude,", ""));
    sandbox.file(".ravel/skills/local.md", "From the checkout.");
    sandbox.file(".ravel/settings.json", "invalid");
    trust_projects(&sandbox);
    assert_eq!(
        inspect_project(&sandbox)["configuration"]["entry"],
        json!(parent)
    );
    launch(&sandbox, "impl", TASK).report();
    assert!(
        claude
            .argv()
            .unwrap()
            .windows(2)
            .any(|args| args == ["--model", "m"])
    );
    let local = sandbox.file(".ravel/config.lua", &routing(&prompt_route(), ""));
    assert_eq!(
        inspect_project(&sandbox)["configuration"]["entry"],
        json!(local)
    );
    launch(&sandbox, "impl", TASK).report();
    assert!(agent.prompt().contains("From the checkout."));
    let preview = run(sandbox.command().args([
        "preview-session",
        "--json",
        "--kind",
        "impl",
        "--prompt",
        TASK,
    ]));
    assert_eq!(preview.code, Some(0), "{}", preview.stderr);
    assert!(
        preview.stdout.contains(local.to_str().unwrap()),
        "{}",
        preview.stdout
    );
    write(&local, "invalid Lua");
    assert_ne!(launch(&sandbox, "impl", TASK).code, Some(0));
    sandbox
        .start(&[
            "--json",
            "--kind",
            "impl",
            "--config",
            personal.to_str().unwrap(),
        ])
        .report();
}

#[test]
fn project_trust_checks_above_a_trusted_root_and_rejects_linked_metadata() {
    let sandbox = sandbox();
    sandbox.settings(&json!({"trustedProjectRoots":[sandbox.cwd]}).to_string());
    sandbox.personal_lua(&routing(&prompt_route(), ""));
    let agent = agent(&sandbox);
    write(&sandbox.root.join(".ravel/config.lua"), "invalid Lua");
    write(&sandbox.root.join(".ravel/skills/foreign.md"), "Outside.");
    sandbox.file(".ravel/config.lua", "also invalid");
    let refusal = launch(&sandbox, "impl", TASK).refusal(3);
    assert_eq!(refusal["error"]["code"], "project_untrusted");
    assert_eq!(
        refusal["error"]["source"],
        json!(sandbox.root.join(".ravel"))
    );
    assert!(!agent.started());
    fs::rename(sandbox.cwd.join(".ravel"), sandbox.cwd.join("saved")).unwrap();
    std::os::unix::fs::symlink(sandbox.root.join(".ravel"), sandbox.cwd.join(".ravel")).unwrap();
    assert_eq!(
        launch(&sandbox, "impl", TASK).refusal(3)["error"]["code"],
        "config_unreadable"
    );
}

#[test]
fn project_untrusted_stops_inspection_preview_and_launch_before_evaluation() {
    let sandbox = sandbox();
    let agent = agent(&sandbox);
    let personal = sandbox.personal_lua("invalid Lua");
    let project = sandbox.cwd.join(".ravel");
    fs::create_dir(&project).unwrap();
    for cmd in ["inspect-config", "preview-session", "start-session"] {
        let mut command = sandbox.command();
        command.args([cmd, "--json", "--kind", "impl"]);
        if cmd != "inspect-config" {
            command.args(["--prompt", TASK]);
        }
        for explicit in [false, true] {
            if explicit {
                command.arg("--config").arg(&personal);
            }
            let refusal = run(&mut command).refusal(3);
            let error = &refusal["error"];
            assert_eq!(error["code"], "project_untrusted", "{cmd}: {error}");
            assert_eq!(error["stage"], "authority");
            assert_eq!(error["source"], json!(project));
            assert!(
                error["message"]
                    .as_str()
                    .unwrap()
                    .contains(project.to_str().unwrap())
            );
            assert!(
                error["remedy"]
                    .as_str()
                    .unwrap()
                    .contains("trustedProjectRoots")
            );
        }
    }
    assert!(!agent.started());
    assert!(!sandbox.home.join(".cache").exists());
}

#[test]
fn project_untrusted_reports_the_nearest_directory_even_without_a_personal_script() {
    let sandbox = Sandbox::new();
    write(&sandbox.root.join(".ravel/skills/team.md"), "Team guide.");
    sandbox.file(".ravel/config.lua", "invalid Lua");
    let result = sandbox.start(&["--kind", "impl"]);
    assert_eq!(result.code, Some(3));
    assert!(
        result
            .stderr
            .contains(sandbox.cwd.join(".ravel").to_str().unwrap()),
        "{}",
        result.stderr
    );
    assert!(result.stderr.contains("trustedProjectRoots"));
    assert!(result.stderr.contains("settings.json"));
    sandbox.settings(&json!({"trustedProjectRoots":[sandbox.root.join("other")]}).to_string());
    assert_eq!(
        launch(&sandbox, "impl", TASK).refusal(3)["error"]["code"],
        "project_untrusted"
    );
}

#[test]
fn project_config_can_supply_the_only_lua_entry() {
    let sandbox = sandbox();
    trust_projects(&sandbox);
    let agent = agent(&sandbox);
    let path = sandbox.file(".ravel/config.lua", &routing(&prompt_route(), ""));
    assert_eq!(
        inspect_project(&sandbox)["configuration"]["entry"],
        json!(path)
    );
    launch(&sandbox, "impl", TASK).report();
    assert_eq!(agent.prompt(), TASK);
}

#[test]
fn project_hooks_stay_inactive_and_an_invalid_nearer_skill_does_not_fall_back() {
    let sandbox = sandbox();
    trust_projects(&sandbox);
    let agent = agent(&sandbox);
    sandbox.personal_lua(&routing(&prompt_route(), ""));
    write(&sandbox.root.join(".ravel/skills/logged.md"), "Fallback.");
    sandbox.file(".ravel/skills/logged/SKILL.md",
        "---\ndescription: Log each delegate reply.\nhooks:\n  delegate-reply:\n    run: [bin/log]\n---\nLog.\n");
    let program = sandbox.file(".ravel/skills/logged/bin/log", "#!/bin/sh\nexit 1\n");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    let launch_notice = launch(&sandbox, "impl", TASK).report();
    assert_eq!(
        launch_notice["skills"]["sources"].as_array().unwrap().len(),
        1
    );
    assert_eq!(agent.record()["hooks"], json!([]));
    assert_eq!(agent.record()["applied"], json!([]));
    sandbox.file(".ravel/skills/logged.md", "Duplicate.");
    refused(&launch(&sandbox, "impl", TASK), "skill_invalid");
}

#[test]
fn project_links_cannot_import_a_configuration_or_capture_a_sibling_file() {
    use std::os::unix::fs::symlink;
    let sandbox = sandbox();
    trust_projects(&sandbox);
    sandbox.personal_lua(&routing(&prompt_route(), ""));
    let project = sandbox.cwd.join(".ravel");
    fs::create_dir(&project).unwrap();
    symlink(sandbox.personal_lua_path(), project.join("config.lua")).unwrap();
    assert_eq!(
        launch(&sandbox, "impl", TASK).refusal(3)["error"]["code"],
        "config_unreadable"
    );
    fs::remove_file(project.join("config.lua")).unwrap();
    symlink(&sandbox.home, project.join("skills")).unwrap();
    assert_eq!(
        launch(&sandbox, "impl", TASK).refusal(3)["error"]["code"],
        "config_unreadable"
    );
    fs::remove_file(project.join("skills")).unwrap();
    sandbox.file(".ravel/config.lua", &routing(&prompt_route(), ""));
    sandbox.file(".ravel/skills/normal.md", "Valid.");
    symlink("../config.lua", project.join("skills/leak")).unwrap();
    refused(&launch(&sandbox, "impl", TASK), "skill_resource_invalid");
}

#[test]
fn project_trust_requires_absolute_roots() {
    let sandbox = sandbox();
    sandbox.personal_lua(&routing(&prompt_route(), ""));
    for roots in [json!("."), json!(["../work"]), json!(["/work/../"])] {
        sandbox.settings(&json!({"trustedProjectRoots":roots}).to_string());
        assert_eq!(
            launch(&sandbox, "impl", TASK).refusal(2)["error"]["code"],
            "settings_invalid"
        );
    }
}
