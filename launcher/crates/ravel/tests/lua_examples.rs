//! The shipped Lua examples through the real `ravel start-session`
//! (`docs/specs/lua-configuration.md`, *Examples*, and
//! `docs/specs/configuration-evaluation.md`, *Installed layout and delivery*).
//!
//! Each case copies the examples into a sandbox home, as an owner does, with a
//! recording `my-agent-wrapper` on the private `PATH`. `sample.lua` and
//! `llm.lua` load `static.lua` from beside them.

mod support;

use std::fs;

use serde_json::json;
use support::lua::{Recorded, refused};
use support::{Run, Sandbox};

const STATIC: &str = include_str!("../examples/static.lua");
const SAMPLE: &str = include_str!("../examples/sample.lua");
const LLM: &str = include_str!("../examples/llm.lua");

/// A sandbox whose `config.lua` is `entry`, with `static.lua` beside it, and
/// the recording command of the starter table.
fn owner(entry: &str) -> (Sandbox, Recorded) {
    let sandbox = Sandbox::new();
    let config = sandbox.personal_lua(entry);
    support::write(&config.with_file_name("static.lua"), STATIC);
    let agent = sandbox.recording("my-agent-wrapper");
    (sandbox, agent)
}

fn start(sandbox: &Sandbox, kind: &str) -> Run {
    sandbox.run(&["--json", "--kind", kind, "--prompt", "the task"])
}

fn argv(effort: &str) -> Vec<String> {
    ["--model", "your-model", "--effort", effort, "the task"]
        .map(str::to_owned)
        .to_vec()
}

#[test]
fn static_routes_each_kind_to_its_command() {
    let (sandbox, agent) = owner(STATIC);
    for (kind, effort) in [
        ("question", "low"),
        ("bugfix", "medium"),
        ("feature", "high"),
        ("migration", "xhigh"),
        ("architecture", "xhigh"),
    ] {
        let notice = start(&sandbox, kind).report();
        assert_eq!(agent.argv().unwrap(), argv(effort), "{kind}");
        assert_eq!(notice["config"]["version"], "ravel/examples/static 1");
        assert_eq!(notice["selection"]["reason"], format!("kinds.{kind}"));
        assert_eq!(notice["selection"]["provider"], "your-provider");
    }
}

#[test]
fn static_refuses_an_unlisted_kind() {
    let (sandbox, agent) = owner(STATIC);
    let error = refused(&start(&sandbox, "triage"), "kind_not_routed");
    assert!(
        error["remedy"].as_str().unwrap().contains("triage"),
        "{error}"
    );
    assert_eq!(agent.argv(), None);
}

#[test]
fn sample_takes_the_starter_route_without_a_choice_file() {
    let (sandbox, agent) = owner(SAMPLE);
    let notice = start(&sandbox, "bugfix").report();
    assert_eq!(agent.argv().unwrap(), argv("medium"));
    assert_eq!(notice["config"]["version"], "owner-choice-1");
    // The modules are the entry and the starter table that it loads.
    let modules = notice["config"]["modules"].as_array().unwrap();
    assert_eq!(modules.len(), 2, "{notice}");
    assert!(
        modules[1]["name"]
            .as_str()
            .unwrap()
            .ends_with("/static.lua"),
        "{notice}"
    );
}

#[test]
fn sample_raises_the_effort_for_the_careful_choice() {
    let (sandbox, agent) = owner(SAMPLE);
    sandbox.file(".ravel-choice", "careful\n");
    let notice = start(&sandbox, "bugfix").report();
    assert_eq!(agent.argv().unwrap(), argv("high"));
    assert_eq!(notice["selection"]["reason"], "careful choice");
    assert_eq!(notice["selection"]["effort"], "high");
    // The read of the choice file is a measured source.
    assert_eq!(notice["reads"].as_array().unwrap().len(), 1, "{notice}");
}

#[test]
fn sample_refuses_a_choice_it_does_not_offer() {
    for (choice, code) in [
        ("default careful", "one_choice"),
        ("reckless", "choice_unoffered"),
    ] {
        let (sandbox, agent) = owner(SAMPLE);
        sandbox.file(".ravel-choice", choice);
        let error = refused(&start(&sandbox, "feature"), "config_refused");
        assert_eq!(error["configCode"], code, "{error}");
        assert_eq!(agent.argv(), None);
    }
}

#[test]
fn sample_refuses_a_choice_file_that_is_not_a_regular_file() {
    let (sandbox, _agent) = owner(SAMPLE);
    fs::create_dir(sandbox.cwd.join(".ravel-choice")).unwrap();
    let error = refused(&start(&sandbox, "feature"), "config_refused");
    assert_eq!(error["configCode"], "choice_unreadable", "{error}");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .ends_with("is not a regular file"),
        "{error}"
    );
}

/// The settings of `llm.lua`, with `runs` harness runs.
fn llm_settings(sandbox: &Sandbox, runs: u64) {
    sandbox.settings(
        &json!({
            "harnesses": { "claude": { "program": "claude", "adapter": "claude-code" } },
            "budgets": { "harnessRuns": runs },
        })
        .to_string(),
    );
}

#[test]
fn llm_lets_the_model_route_an_unlisted_kind() {
    let (sandbox, agent) = owner(LLM);
    llm_settings(&sandbox, 1);
    let claude = sandbox.deciding(
        "claude",
        r#"printf '%s' '{"choice":"bugfix","reason":"a small fix"}'"#,
    );
    let notice = start(&sandbox, "triage").report();
    assert_eq!(agent.argv().unwrap(), argv("medium"));
    assert_eq!(
        claude.argv().unwrap(),
        ["-p", "--model", "haiku", "--effort", "low"]
    );
    let stdin = claude.stdin();
    assert!(stdin.contains(r#"{"kind":"triage"}"#), "{stdin}");
    assert!(stdin.ends_with("the task"), "{stdin}");
    assert_eq!(notice["decision"]["kind"], "triage");
    assert_eq!(notice["decision"]["outcome"], "chosen");
    assert_eq!(notice["decision"]["choice"], "bugfix");
    assert_eq!(notice["decision"]["warnings"][0]["code"], "decision_tools");
}

#[test]
fn llm_routes_a_listed_kind_with_no_model_call() {
    let (sandbox, agent) = owner(LLM);
    llm_settings(&sandbox, 1);
    let claude = sandbox.deciding("claude", "exit 1");
    let notice = start(&sandbox, "architecture").report();
    assert_eq!(agent.argv().unwrap(), argv("xhigh"));
    assert_eq!(claude.argv(), None);
    assert_eq!(notice["harnessRuns"], json!([]));
}

#[test]
fn llm_takes_the_fallback_without_a_budget() {
    let (sandbox, agent) = owner(LLM);
    let notice = start(&sandbox, "triage").report();
    assert_eq!(agent.argv().unwrap(), argv("high"));
    assert_eq!(notice["decision"]["outcome"], "no_budget");
    assert_eq!(notice["decision"]["choice"], "feature");
}
