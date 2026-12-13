//! The event `question`, the blocks and the texts of a turn, at the real CLI
//! seam (`docs/specs/skill-discovery.md`, *Blocks*, *The question event*,
//! *The texts of a turn* and *Hooks on each harness*).
//!
//! Each route is a harness entry of the supported adapters, with a fake
//! harness program on the private `PATH`, or a command route. The cases run
//! `ravel skills hook` with recorded native payloads and transcript fixtures
//! of each harness. Each handler of the fixture skills records the hook object
//! that it receives, and some handlers write a block.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use support::lua::{SETTINGS, command, config, refused};
use support::{FRONT, Run, Sandbox, run, write};

const CLAUDE: &str = "harness = \"claude\", provider = \"anthropic\", model = \"m\"";
const CODEX: &str = "harness = \"codex\", provider = \"openai\", model = \"m\"";

/// Ravel's line before the messages of a blocked question.
const QUESTION_LINE: &str = "Ravel: an applied skill blocked this question.";
/// Ravel's line before the messages of a blocked reply.
const REPLY_LINE: &str = "Ravel: an applied skill held the end of this turn.";

/// The adapters of the supported harnesses, with the kind that routes
/// to each.
const ADAPTERS: [(&str, &str); 2] = [("claude-code", "claude"), ("codex", "codex")];

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn executable(path: &Path, source: &str) {
    write(path, source);
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

/// A sandbox whose settings name the harness entries, read `skills` version
/// 2 and leave out the installed sources.
fn sandbox() -> Sandbox {
    let sandbox = Sandbox::new();
    let mut settings: Value = serde_json::from_str(SETTINGS).unwrap();
    settings["skills"] = json!({ "schemaVersion": 2, "defaults": false, "sources": [] });
    sandbox.settings(&settings.to_string());
    sandbox
}

/// `start-session --kind KIND --json --prompt task`.
fn launch(sandbox: &Sandbox, kind: &str) -> Run {
    let mut launch = sandbox.command();
    launch.args([
        "start-session",
        "--kind",
        kind,
        "--json",
        "--prompt",
        "task",
    ]);
    run(&mut launch)
}

/// `preview-session --kind KIND --json --prompt task`.
fn preview(sandbox: &Sandbox, kind: &str) -> Value {
    let mut preview = sandbox.command();
    preview.args([
        "preview-session",
        "--kind",
        kind,
        "--json",
        "--prompt",
        "task",
    ]);
    let run = run(&mut preview);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    serde_json::from_str(&run.stdout).unwrap()
}

/// The routes of the supported adapters and a command route, each with the
/// skills in `applied`, a Lua array expression.
fn routes(sandbox: &Sandbox, applied: &str) {
    sandbox.personal_lua(&config(
        &format!(
            "    claude = {{ {CLAUDE} }},\n    codex = {{ {CODEX} }},\n    plain = {},",
            command("plain-agent", "{ ravel.prompt }")
        ),
        &format!("  applied = {applied},\n"),
    ));
}

/// The record of a launch of `kind`.
fn record(sandbox: &Sandbox, kind: &str) -> String {
    launch(sandbox, kind).report()["skills"]["deliveryPath"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// `ravel skills hook` for the record at `record`, with `payload` on standard
/// input. It always exits 0.
fn hook(sandbox: &Sandbox, record: &str, adapter: &str, event: &str, payload: &Value) -> String {
    let mut hook = sandbox.command();
    hook.args([
        "skills",
        "hook",
        "--delivery",
        record,
        "--adapter",
        adapter,
        "--event",
        event,
    ]);
    let input = sandbox.tmp.join("payload.json");
    write(&input, &payload.to_string());
    hook.stdin(fs::File::open(&input).unwrap());
    let run = run(&mut hook);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert!(run.stderr.is_empty(), "{}", run.stderr);
    run.stdout
}

/// The owner skill `antony:NAME` with the given `hooks` body. Its program
/// `bin/hook` records the hook object of each event in `log` as
/// `NAME-EVENT.json`, and then runs `body`.
fn skill(sandbox: &Sandbox, log: &Path, name: &str, hooks: &str, body: &str) {
    let skill = sandbox
        .home
        .join(format!(".config/ravel/skills/antony/{name}"));
    write(
        &skill.join("SKILL.md"),
        &format!("---\ndescription: The skill {name}.\nhooks:\n{hooks}---\nBody of {name}.\n"),
    );
    fs::create_dir_all(log).unwrap();
    executable(
        &skill.join("bin/hook"),
        &format!("#!/bin/sh\ncat > {log:?}/{name}-\"$1\".json\n{body}\n"),
    );
}

/// Empty the log directory of the handlers.
fn reset(log: &Path) {
    let _ = fs::remove_dir_all(log);
    fs::create_dir_all(log).unwrap();
}

/// The hook object that the handler of `name` received for `event`.
fn object(log: &Path, name: &str, event: &str) -> Value {
    serde_json::from_str(&read(&log.join(format!("{name}-{event}.json")))).unwrap()
}

#[test]
fn a_question_handler_declares_the_question_tool_alone_and_refuses_a_command_route() {
    let sandbox = sandbox();
    let log = sandbox.tmp.join("log");
    skill(
        &sandbox,
        &log,
        "ask",
        "  question:\n    run: [bin/hook, question]\n",
        "exit 0",
    );
    routes(&sandbox, "{ \"antony:ask\" }");
    let claude = sandbox.recording("claude");
    let codex = sandbox.recording("codex");
    let ravel = fs::canonicalize(FRONT).unwrap();

    // Claude Code: PreToolUse with the matcher of AskUserQuestion, and
    // Ravel's own SubagentStart hook. No other hook of a skill exists, so no
    // other tool reaches the handler.
    let record = record(&sandbox, "claude");
    let argv = claude.argv().unwrap();
    let at = argv.iter().position(|arg| arg == "--settings").unwrap();
    let settings: Value = serde_json::from_str(&argv[at + 1]).unwrap();
    let mut natives: Vec<&String> = settings["hooks"].as_object().unwrap().keys().collect();
    natives.sort_unstable();
    assert_eq!(natives, ["PreToolUse", "SubagentStart"]);
    assert_eq!(
        settings["hooks"]["PreToolUse"],
        json!([{"matcher": "AskUserQuestion", "hooks": [{
            "type": "command",
            "command": ravel,
            "args": ["skills", "hook", "--delivery", record, "--adapter", "claude-code",
                     "--event", "question"],
            "timeout": 15,
        }]}])
    );

    // Codex: PreToolUse with the matcher of request_user_input, its own trust
    // entry, and Ravel's own SubagentStart hook.
    record_of(&sandbox, "codex");
    let argv = codex.argv().unwrap();
    let hooks: Vec<&String> = argv
        .iter()
        .filter(|arg| arg.starts_with("hooks."))
        .collect();
    assert_eq!(hooks.len(), 3, "{hooks:?}");
    assert!(
        hooks[0].starts_with("hooks.SubagentStart=[{hooks=[{type=\"command\""),
        "{hooks:?}"
    );
    assert!(
        hooks[1].starts_with("hooks.PreToolUse=[{matcher=\"request_user_input\",hooks=[{"),
        "{hooks:?}"
    );
    assert!(
        hooks[1].contains("--adapter codex --event question\""),
        "{hooks:?}"
    );
    assert!(
        hooks[2].starts_with("hooks.state={")
            && hooks[2].contains(
                "\"/<session-flags>/config.toml:pre_tool_use:0:0\"={trusted_hash=\"sha256:"
            )
            && hooks[2].contains("\"/<session-flags>/config.toml:subagent_start:0:0\""),
        "{hooks:?}"
    );

    // The preview marks the hook that can block, with its matcher.
    let shown = preview(&sandbox, "claude");
    assert_eq!(
        shown["delivery"]["hooks"][1],
        json!({"event": "question", "native": "PreToolUse", "matcher": "AskUserQuestion",
               "skills": ["antony:ask"], "blocks": true})
    );

    // A command route carries no handler, so it refuses before any launch.
    // The remedy names a harness route and never offers available.
    let plain = sandbox.recording("plain-agent");
    let error = refused(&launch(&sandbox, "plain"), "skill_hook_unsupported");
    let message = error["message"].as_str().unwrap();
    assert!(
        message.contains("antony:ask") && message.contains("question"),
        "{error}"
    );
    assert!(
        !error["remedy"].as_str().unwrap().contains("available"),
        "{error}"
    );
    assert!(plain.argv().is_none());
}

/// A launch of `kind` that reports, for a route whose record the case does
/// not need.
fn record_of(sandbox: &Sandbox, kind: &str) {
    launch(sandbox, kind).report();
}

/// A recorded payload of the question tool of `adapter`, with two questions.
fn question_payload(adapter: &str) -> Value {
    let first = json!({"label": "Yes", "description": "Go ahead"});
    let mut input = json!({"questions": [
        {"header": "Scope", "question": "Which scope?", "options": [first, {"label": "No"}]},
        {"question": "Why?", "header": "Reason"}
    ]});
    let tool = match adapter {
        "claude-code" => {
            input["questions"][0]["multiSelect"] = json!(false);
            input["questions"][0]["options"][0]["preview"] = json!("A view");
            "AskUserQuestion"
        }
        "codex" => {
            input["questions"][0]["id"] = json!("q1");
            "request_user_input"
        }
        _ => panic!("unknown adapter {adapter}"),
    };
    json!({"session_id": "s1", "tool_name": tool, "tool_input": input,
           "hook_event_name": "PreToolUse"})
}

#[test]
fn a_block_of_each_harness_joins_the_messages_after_ravels_line() {
    let sandbox = sandbox();
    let log = sandbox.tmp.join("log");
    // `a-pass` writes nothing. `b-deny` and `d-deny` block. `c-fail` writes a
    // block and exits 1, `e-slow` passes its timeout and `f-noisy` writes
    // another member: none of these three blocks.
    let both = |extra: &str| {
        format!(
            "  question:\n    run: [bin/hook, question]{extra}\n  reply:\n    run: [bin/hook, \
             reply]{extra}\n"
        )
    };
    skill(&sandbox, &log, "a-pass", &both(""), "exit 0");
    skill(
        &sandbox,
        &log,
        "b-deny",
        &both(""),
        "printf '{\"block\":\"First %s.\"}' \"$1\"",
    );
    skill(
        &sandbox,
        &log,
        "c-fail",
        &both(""),
        "printf '{\"block\":\"never\"}'\nexit 1",
    );
    skill(
        &sandbox,
        &log,
        "d-deny",
        &both(""),
        "printf '{\"block\":\"Second.\"}'",
    );
    skill(
        &sandbox,
        &log,
        "e-slow",
        &both("\n    timeoutMs: 1000"),
        "sleep 30\nprintf '{\"block\":\"late\"}'",
    );
    skill(
        &sandbox,
        &log,
        "f-noisy",
        &both(""),
        "printf '{\"block\":\"x\",\"more\":1}'",
    );
    // A block from a delegate-reply handler must have no effect.
    skill(
        &sandbox,
        &log,
        "g-delegate",
        "  delegate-reply:\n    run: [bin/hook, delegate-reply]\n",
        "printf '{\"block\":\"never\"}'",
    );
    let six = "\"antony:a-pass\", \"antony:b-deny\", \"antony:c-fail\", \"antony:d-deny\", \
               \"antony:e-slow\", \"antony:f-noisy\"";
    routes(&sandbox, &format!("{{ {six}, \"antony:g-delegate\" }}"));
    sandbox.recording("claude");
    sandbox.recording("codex");
    let names = ["a-pass", "b-deny", "c-fail", "d-deny", "e-slow", "f-noisy"];

    for (adapter, kind) in ADAPTERS {
        let record = record(&sandbox, kind);
        reset(&log);

        // The question: every handler runs with the questions in the form's
        // shape, and the native denial joins the two blocks in the order of
        // applied.
        let started = std::time::Instant::now();
        let out = hook(
            &sandbox,
            &record,
            adapter,
            "question",
            &question_payload(adapter),
        );
        assert!(
            started.elapsed().as_secs() < 10,
            "the slow handler was stopped"
        );
        let message =
            format!("{QUESTION_LINE}\n\nantony:b-deny\nFirst question.\n\nantony:d-deny\nSecond.");
        let denial: Value = serde_json::from_str(&out).unwrap();
        let expected = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse",
                   "permissionDecision": "deny", "permissionDecisionReason": message}});
        assert_eq!(denial, expected, "{adapter}");
        for name in names {
            let seen = object(&log, name, "question");
            assert_eq!(seen["event"], "question", "{adapter} {name}");
            assert_eq!(seen["texts"], Value::Null, "{adapter} {name}");
            assert_eq!(seen["afterBlock"], Value::Null, "{adapter} {name}");
        }
        let questions = &object(&log, "a-pass", "question")["questions"];
        let preview = if adapter == "claude-code" {
            json!("A view")
        } else {
            Value::Null
        };
        assert_eq!(
            questions,
            &json!([
                {"header": "Scope", "question": "Which scope?", "options": [
                    {"label": "Yes", "description": "Go ahead", "preview": preview},
                    {"label": "No", "description": null, "preview": null}]},
                {"header": "Reason", "question": "Why?", "options": []}
            ]),
            "{adapter}"
        );

        // A payload of another tool never reaches a handler of question.
        reset(&log);
        let mut other = question_payload(adapter);
        other["tool_name"] = json!("Bash");
        assert_eq!(hook(&sandbox, &record, adapter, "question", &other), "");
        assert_eq!(fs::read_dir(&log).unwrap().count(), 0, "{adapter}");

        // The reply: the native block of the adapter. Each handler receives
        // afterBlock false and the texts of the turn.
        let path = transcript(&sandbox, adapter, &turn(adapter, &[]));
        let reply = reply_payload(&path, false);
        let out = hook(&sandbox, &record, adapter, "reply", &reply);
        let message =
            format!("{REPLY_LINE}\n\nantony:b-deny\nFirst reply.\n\nantony:d-deny\nSecond.");
        let block: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(
            block,
            json!({"decision": "block", "reason": message}),
            "{adapter}"
        );
        for name in names {
            let seen = object(&log, name, "reply");
            assert_eq!(seen["afterBlock"], false, "{adapter} {name}");
            assert_eq!(seen["reply"], "Done.", "{adapter} {name}");
            assert_eq!(
                seen["texts"],
                json!(["First, a look.", "Done."]),
                "{adapter} {name}"
            );
        }

        // After a block, each handler runs with afterBlock true, and Ravel
        // writes no block.
        reset(&log);
        let mut again = reply.clone();
        again["stop_hook_active"] = json!(true);
        assert_eq!(hook(&sandbox, &record, adapter, "reply", &again), "");
        for name in names {
            assert_eq!(
                object(&log, name, "reply")["afterBlock"],
                true,
                "{adapter} {name}"
            );
        }

        // delegate-reply writes nothing, although its handlers write a block.
        let out = hook(
            &sandbox,
            &record,
            adapter,
            "delegate-reply",
            &json!({"agent_id": "d1", "last_assistant_message": "ok"}),
        );
        assert_eq!(out, "", "{adapter}");
        assert!(log.join("g-delegate-delegate-reply.json").exists());
    }
}

/// The human's prompt of the turn in each fixture.
const PROMPT: &str = "Do the work.";
/// The turn of the Codex fixtures.
const TURN: &str = "turn-1";

/// A transcript of `adapter` with an earlier turn, the prompt, a thinking
/// block, a text before a tool call, its result and a last text. Then each
/// step of `after`: `block` records a block of the reply, `text:WORDS` a
/// text and `tool` a tool call with its result.
fn turn(adapter: &str, after: &[&str]) -> Vec<Value> {
    let mut lines = Vec::new();
    let mut steps = vec![
        "earlier",
        "prompt",
        "thinking",
        "text:First, a look.",
        "tool",
        "text:Done.",
    ];
    steps.extend_from_slice(after);
    for (index, step) in steps.iter().enumerate() {
        let id = format!("id-{index}");
        let entry: Vec<Value> = match (adapter, *step) {
            ("claude-code", "earlier") => vec![
                json!({"type": "user", "message": {"role": "user", "content": "Earlier."}}),
                json!({"type": "assistant", "message": {"id": "m0", "role": "assistant",
                       "content": [{"type": "text", "text": "Earlier answer."}]}}),
            ],
            ("claude-code", "prompt") => vec![json!({"type": "user", "promptSource": "user",
                "message": {"role": "user", "content": PROMPT}})],
            ("claude-code", "thinking") => vec![json!({"type": "assistant", "message": {
                "id": id, "role": "assistant",
                "content": [{"type": "thinking", "thinking": "hidden"}]}})],
            ("claude-code", "tool") => vec![
                json!({"type": "assistant", "message": {"id": id, "role": "assistant",
                       "content": [{"type": "tool_use", "id": "t", "name": "Bash"}]}}),
                json!({"type": "user", "message": {"role": "user", "content": [
                       {"type": "tool_result", "tool_use_id": "t", "content": "ok"}]}}),
            ],
            ("claude-code", "block") => vec![json!({"type": "user", "isMeta": true,
                "message": {"role": "user",
                            "content": format!("Stop hook feedback: {REPLY_LINE}\n\nx\nFix.")}})],
            ("claude-code", text) => vec![json!({"type": "assistant", "message": {
                "id": id, "role": "assistant",
                "content": [{"type": "text", "text": &text[5..]}]}})],
            ("codex", "earlier") => vec![codex("turn-0", "assistant", "output_text", "Earlier.")],
            ("codex", "prompt") => vec![codex(TURN, "user", "input_text", PROMPT)],
            ("codex", "thinking") => vec![json!({"timestamp": "t", "type": "response_item",
                "payload": {"type": "reasoning", "summary": [{"type": "summary_text",
                "text": "hidden"}], "internal_chat_message_metadata_passthrough":
                {"turn_id": TURN}}})],
            ("codex", "tool") => vec![json!({"timestamp": "t", "type": "response_item",
                "payload": {"type": "function_call", "name": "shell", "arguments": "{}",
                "call_id": "c", "internal_chat_message_metadata_passthrough":
                {"turn_id": TURN}}})],
            ("codex", "block") => vec![codex(
                TURN,
                "user",
                "input_text",
                &format!("<hook_prompt hook_run_id=\"h\">{REPLY_LINE}</hook_prompt>"),
            )],
            ("codex", text) => vec![codex(TURN, "assistant", "output_text", &text[5..])],
            _ => panic!("unknown adapter {adapter}"),
        };
        lines.extend(entry);
    }
    lines
}

fn codex(turn: &str, role: &str, kind: &str, text: &str) -> Value {
    json!({"timestamp": "t", "type": "response_item", "payload": {"type": "message",
           "role": role, "content": [{"type": kind, "text": text}], "phase": "commentary",
           "internal_chat_message_metadata_passthrough": {"turn_id": turn}}})
}

/// Write `lines` as a JSON Lines transcript of `adapter`.
fn transcript(sandbox: &Sandbox, adapter: &str, lines: &[Value]) -> PathBuf {
    let path = sandbox.tmp.join(format!("{adapter}.jsonl"));
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    write(&path, &text);
    path
}

/// A native payload of `reply` with the transcript at `path`. It holds the
/// fields of every adapter, and each adapter reads its own.
fn reply_payload(path: &Path, active: bool) -> Value {
    json!({"session_id": "s1", "transcript_path": path, "turn_id": TURN,
           "stop_hook_active": active, "last_assistant_message": "Done."})
}

#[test]
fn the_texts_of_a_turn_and_a_block_come_from_the_transcript_of_each_harness() {
    let sandbox = sandbox();
    let log = sandbox.tmp.join("log");
    skill(
        &sandbox,
        &log,
        "deny",
        "  reply:\n    run: [bin/hook, reply]\n",
        "printf '{\"block\":\"Fix.\"}'",
    );
    routes(&sandbox, "{ \"antony:deny\" }");
    sandbox.recording("claude");
    sandbox.recording("codex");
    let seen = || object(&log, "deny", "reply");

    for (adapter, kind) in ADAPTERS {
        let record = record(&sandbox, kind);
        let call = |lines: &[Value], active: bool, last: &str| -> String {
            reset(&log);
            let path = transcript(&sandbox, adapter, lines);
            let mut payload = reply_payload(&path, active);
            payload["last_assistant_message"] = json!(last);
            hook(&sandbox, &record, adapter, "reply", &payload)
        };

        // The texts of the turn hold the text before a tool call, and no
        // thinking block and no text of an earlier turn.
        assert!(
            call(&turn(adapter, &[]), false, "Done.").contains("Fix."),
            "{adapter}"
        );
        assert_eq!(
            seen()["texts"],
            json!(["First, a look.", "Done."]),
            "{adapter}"
        );

        // After a block, the texts hold the correction alone, also when it
        // calls a tool. With stop_hook_active true no block acts.
        let corrected = turn(
            adapter,
            &["block", "text:Looking again.", "tool", "text:Fixed."],
        );
        assert_eq!(call(&corrected, true, "Fixed."), "", "{adapter}");
        assert_eq!(
            seen()["texts"],
            json!(["Looking again.", "Fixed."]),
            "{adapter}"
        );
        assert_eq!(seen()["afterBlock"], true, "{adapter}");

        // A missing transcript gives no texts. The payload still allows a block.
        reset(&log);
        let mut missing = reply_payload(Path::new("/absent/t.jsonl"), false);
        missing["last_assistant_message"] = json!("Done.");
        let out = hook(&sandbox, &record, adapter, "reply", &missing);
        assert_eq!(seen()["texts"], Value::Null, "{adapter}");
        assert_eq!(seen()["afterBlock"], false, "{adapter}");
        assert!(out.contains("Fix."), "{adapter}");
    }

    // Claude Code: a transcript without the last text gains
    // last_assistant_message.
    let claude = record(&sandbox, "claude");
    let mut lagging = turn("claude-code", &[]);
    lagging.pop();
    reset(&log);
    let path = transcript(&sandbox, "claude-code", &lagging);
    hook(
        &sandbox,
        &claude,
        "claude-code",
        "reply",
        &reply_payload(&path, false),
    );
    assert_eq!(seen()["texts"], json!(["First, a look.", "Done."]));
}

// The record is identical on every route. Exercise the server's side of
// skills hook independently of the Mini process that starts the plugin.
fn opencode_record(s: &Sandbox) -> String {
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
        .map(|event| format!("  {event}:\n    run: [bin/hook, {event}]\n"))
        .collect();
    let log = s.tmp.join("log");
    for name in ["z", "a", "available"] {
        skill(
            s,
            &log,
            name,
            &hooks,
            &format!(
                r#"case "$1" in
            question|reply|delegate-reply) printf '{{"block":"{name}"}}' ;;
            *) printf '{{"context":"{name}"}}' ;;
        esac"#
            ),
        );
    }
    s.personal_lua(&config(
        &format!("codex = {{ {CODEX} }},"),
        r#"
        applied = {"antony:z", "antony:a"},
        available = {"antony:available"},
    "#,
    ));
    s.recording("codex");
    record(s, "codex")
}

#[test]
fn opencode_joins_only_applied_context_and_preserves_the_receiving_agent() {
    let s = sandbox();
    let record = opencode_record(&s);
    let log = s.tmp.join("log");
    let directory = serde_json::from_str::<Value>(&read(Path::new(&record))).unwrap()["applied"][0]
        ["directory"]
        .clone();
    for (event, child) in [
        ("session-start", None),
        ("prompt", None),
        ("delegate-start", Some("child")),
        ("after-write", Some("child")),
    ] {
        let payload = json!({
            "sessionId":"root", "delegateId":child, "cwd":s.cwd,
            "model":"openrouter/qwen/qwen3", "source":"compact",
            "paths":["moved.md", s.cwd.join("two.md"), "moved.md"],
            "skill":"other", "skillDirectory":"/other", "harness":"other",
            "reply":"private", "texts":["private"], "afterBlock":true,
        });
        let output = hook(&s, &record, "opencode", event, &payload);
        let response: Value =
            serde_json::from_str(&output).unwrap_or_else(|_| panic!("{event}: {output:?}"));
        if event == "delegate-start" {
            let context = response["context"].as_str().unwrap();
            assert!(context.contains(&record) && context.ends_with("\n\nz\n\na"));
        } else {
            assert_eq!(response, json!({"context":"z\n\na"}));
        }
        assert_eq!(
            object(&log, "z", event),
            json!({
                "schemaVersion":1,"event":event,"skill":"antony:z","skillDirectory":directory,
                "harness":"opencode","sessionId":"root","delegateId":child,"cwd":s.cwd,
                "model":"openrouter/qwen/qwen3","source":(event=="session-start").then_some("compact"),
                "paths": if event=="after-write" {vec![s.cwd.join("moved.md"),s.cwd.join("two.md")]} else {vec![]},
                "questions":null,"reply":null,"texts":null,"afterBlock":null,
            })
        );
        assert!(!log.join(format!("available-{event}.json")).exists());
    }
}

#[test]
fn opencode_returns_only_valid_blocks_and_keeps_the_servers_reply_boundary() {
    let s = sandbox();
    let record = opencode_record(&s);
    let log = s.tmp.join("log");
    let send = |event: &str, mut payload: Value| {
        reset(&log);
        payload["cwd"] = json!(s.cwd);
        payload["sessionId"] = json!("parent");
        hook(&s, &record, "opencode", event, &payload)
    };
    let question = send(
        "question",
        json!({"questions":[
            {"header":"Scope","question":"Which?", "options":["Here",{"label":"There","description":"Other","preview":"private"}],"extra":1},
            {"question":"Why?"}
        ]}),
    );
    assert_eq!(
        serde_json::from_str::<Value>(&question).unwrap(),
        json!({"block": format!("{QUESTION_LINE}\n\nantony:z\nz\n\nantony:a\na")})
    );
    assert_eq!(
        object(&log, "a", "question")["questions"],
        json!([
            {"header":"Scope","question":"Which?","options":[
                {"label":"Here","description":null,"preview":null},
                {"label":"There","description":"Other","preview":null}]},
            {"header":null,"question":"Why?","options":[]}
        ])
    );

    let reply = send(
        "reply",
        json!({"reply":"B","texts":["A","B"],"afterBlock":false}),
    );
    assert_eq!(
        serde_json::from_str::<Value>(&reply).unwrap(),
        json!({"block": format!("{REPLY_LINE}\n\nantony:z\nz\n\nantony:a\na")})
    );
    for name in ["z", "a"] {
        let seen = object(&log, name, "reply");
        assert_eq!(seen["texts"], json!(["A", "B"]));
        assert_eq!(seen["afterBlock"], false);
        assert_eq!(seen["reply"], "B");
    }
    for payload in [
        json!({"reply":"D","texts":["C","D"],"afterBlock":true}),
        json!({"reply":"D","texts":null}),
    ] {
        assert_eq!(send("reply", payload.clone()), "");
        for name in ["z", "a"] {
            let seen = object(&log, name, "reply");
            assert_eq!(seen["texts"], payload["texts"]);
            assert_eq!(seen["afterBlock"], true);
        }
    }
    assert!(
        send(
            "reply",
            json!({"reply":"E","texts":null,"afterBlock":false})
        )
        .contains(REPLY_LINE)
    );
    assert_eq!(
        send(
            "delegate-reply",
            json!({"delegateId":"child","reply":"ok","texts":["private"],"afterBlock":false})
        ),
        ""
    );
    let seen = object(&log, "z", "delegate-reply");
    assert_eq!(seen["sessionId"], "parent");
    assert_eq!(seen["delegateId"], "child");
    assert_eq!(seen["reply"], "ok");
    assert!(seen["texts"].is_null() && seen["afterBlock"].is_null());
}

#[test]
fn opencode_rejects_misidentified_and_malformed_events_before_dispatch() {
    let s = sandbox();
    let record = opencode_record(&s);
    let log = s.tmp.join("log");
    let valid =
        json!({"sessionId":"root","cwd":s.cwd,"reply":"ok","texts":["ok"],"afterBlock":false});
    assert!(hook(&s, &record, "opencode", "reply", &valid).contains(REPLY_LINE));
    reset(&log);
    for (event, key, bad) in [
        ("reply", "sessionId", json!("")),
        ("reply", "cwd", json!("relative")),
        ("reply", "texts", json!([true])),
        ("reply", "afterBlock", json!("false")),
        ("reply", "delegateId", json!("child")),
        ("delegate-reply", "delegateId", Value::Null),
        ("delegate-start", "delegateId", json!("root")),
        ("after-write", "paths", json!([])),
        ("after-write", "paths", json!(["file", 3])),
        (
            "question",
            "questions",
            json!([{"question":"Q","options":[{}]}]),
        ),
        ("question", "questions", json!([])),
    ] {
        let mut payload = valid.clone();
        payload[key] = bad;
        assert_eq!(
            hook(&s, &record, "opencode", event, &payload),
            "",
            "{event} {key}"
        );
        assert_eq!(fs::read_dir(&log).unwrap().count(), 0, "{event} {key}");
    }
}

#[test]
fn repeated_output_keys_and_failed_handlers_cannot_block_a_question() {
    let s = sandbox();
    let log = s.tmp.join("log");
    let hooks = "  question:\n    run: [bin/hook, question]\n";
    skill(
        &s,
        &log,
        "ambiguous",
        hooks,
        r#"printf '{"block":"one","block":"two"}'"#,
    );
    skill(
        &s,
        &log,
        "failed",
        hooks,
        r#"printf '{"block":"no"}'
exit 1"#,
    );
    routes(&s, r#"{"antony:ambiguous","antony:failed"}"#);
    s.recording("claude");
    let record = record(&s, "claude");
    for (adapter, payload) in [
        ("claude-code", question_payload("claude-code")),
        ("codex", question_payload("codex")),
        (
            "opencode",
            json!({"sessionId":"s","cwd":s.cwd,"questions":[{"question":"OK?"}]}),
        ),
    ] {
        reset(&log);
        assert_eq!(
            hook(&s, &record, adapter, "question", &payload),
            "",
            "{adapter}"
        );
        for name in ["ambiguous", "failed"] {
            assert_eq!(object(&log, name, "question")["harness"], adapter);
        }
    }
}
