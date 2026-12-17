//! Run the native declarations in a real launch. Each hook invocation is
//! a new process, even during the correction of one answer.
#[path = "support/delivery.rs"]
mod delivery;
mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use serde_json::{Value, json};
use support::lua::{SETTINGS, config};
use support::{FRONT, Sandbox, run};

fn tool(name: &str) -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join(name))
        .find(|path| path.is_file())
        .unwrap()
}

fn fixture(kind: &str) -> Sandbox {
    let s = Sandbox::new();
    let mut settings: Value = serde_json::from_str(SETTINGS).unwrap();
    settings["skills"] = json!({"schemaVersion":2,"defaults":false});
    settings["harnesses"]["oc"] = json!({"program":"oc","adapter":"opencode"});
    let mut applied = r#""one:check""#.to_owned();
    if let Some(pack) = std::env::var_os("RAVEL_TEST_COMMUNICATION") {
        settings["skills"]["sources"] = json!([{
            "id":"communication", "type":"local", "path":PathBuf::from(pack), "roots":["craft"]
        }]);
        applied.push_str(r#", "communication:writing-in-controlled-english""#);
        symlink(tool("python3"), s.bin.join("python3")).unwrap();
    }
    s.settings(&settings.to_string());
    delivery::active_hooks(&s);
    s.personal_lua(&config(
        &format!(r#"
            triage={{harness="{kind}",provider="label",model="openai/test",directories={{"/extra"}}}},
            plain={{program="plain-agent",args={{ravel.prompt}},provider="p",model="m",effort="e"}},
        "#),
        &format!(r#"applied={{{applied}}},available={{"one:guide","two:guide"}},bare_names={{"one"}},"#),
    ));
    if kind == "oc" {
        delivery::mini(&s);
        s.file("opencode.json",r#"{"permissions":[{"action":"external_directory","resource":"/extra/no/*","effect":"deny"}]}"#);
        return s;
    }
    s.file("direct.py", include_str!("support/direct.py"));
    let python = tool("python3");
    s.deciding(
        kind,
        &format!(r#"{python:?} -I direct.py {kind} "$@" && exec {FRONT:?} end-session done"#),
    );
    s
}

fn exercise(kind: &str) {
    let s = fixture(kind);
    let report = |verb: &str| {
        let mut command = s.command();
        command.args([verb, "--kind", "triage", "--json"]);
        if verb != "inspect-config" {
            command.args(["--prompt", "task"]);
        }
        let result = run(&mut command);
        assert_eq!(result.code, Some(0), "{}", result.stderr);
        if verb == "start-session" {
            result.report()
        } else {
            serde_json::from_str(&result.stdout).unwrap()
        }
    };
    let kind_record = &report("inspect-config")["kinds"][0];
    assert_eq!(
        kind_record["fullSkillSupport"]["given"], true,
        "{kind_record}"
    );
    let preview = report("preview-session");
    assert_eq!(preview["delivery"]["fullSkillSupport"]["given"], true);
    assert!(!s.cwd.join("received").exists());
    let notice = report("start-session");
    assert_eq!(
        notice["skills"]["deliveryPath"],
        preview["delivery"]["recordPath"]
    );
    assert!(!notice.to_string().contains("purple ledger"));
    let events: Vec<Value> = fs::read_to_string(s.cwd.join("received"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let channel = notice["skills"]["channel"].as_str().unwrap();
    for event in &events {
        assert_eq!(event["harness"], channel);
        assert_eq!(event["skill"], "one:check");
        assert_eq!(event["sessionId"], "root");
        assert_eq!(event["cwd"], json!(s.cwd));
    }
    let writing = std::env::var_os("RAVEL_TEST_COMMUNICATION").is_some();
    let extra = usize::from(writing);
    let expected = if kind == "oc" {
        [8, 2, 8, 3, 2 + 2 * extra, 9, 1]
    } else if kind == "claude" {
        [2, 3, 13, 1, 2 + extra, 22, 1]
    } else {
        [2, 3, 7, 1, 2 + extra, 12, 1]
    };
    let counts = [
        "session-start",
        "delegate-start",
        "prompt",
        "after-write",
        "question",
        "reply",
        "delegate-reply",
    ]
    .map(|name| events.iter().filter(|e| e["event"] == name).count());
    assert_eq!(counts, expected);
    assert_eq!(events.len(), expected.iter().sum::<usize>());
    if writing {
        let log = s.home.join(format!(
            ".local/state/technical-communication/sessions/{channel}--root.jsonl"
        ));
        let records: Vec<Value> = fs::read_to_string(log)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert!(records.iter().any(|r| r["source"] == "compact"));
        assert!(
            records
                .iter()
                .any(|r| r["kind"] == "reply" && r["agent"] == "first")
        );
        assert!(records.iter().any(|r| r["after_block"] == true));
    }
    if kind != "oc" {
        let file = PathBuf::from(fs::read_to_string(s.cwd.join("state-path")).unwrap());
        assert!(!file.parent().unwrap().exists());
    } else {
        let loaded: Value =
            serde_json::from_slice(&fs::read(s.cwd.join("loaded")).unwrap()).unwrap();
        assert!(!PathBuf::from(loaded["package"].as_str().unwrap()).exists());
    }
    let plain = s.recording("plain-agent");
    let refused = s.start(&["--json", "--kind", "plain"]).refusal(3);
    assert_eq!(refused["error"]["code"], "skill_hook_unsupported");
    assert!(plain.argv().is_none());
}

#[test]
fn claude_keeps_the_correction_through_steering() {
    exercise("claude");
}
#[test]
fn codex_keeps_the_correction_through_steering() {
    exercise("codex");
}

#[test]
fn opencode_keeps_the_correction_through_steering() {
    exercise("oc");
}
