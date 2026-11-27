//! A kind that a model routes, and the headless forms of the adapters, through
//! the real `ravel start-session` (`docs/specs/lua-configuration.md`, *A kind
//! that a model routes* and *Harness adapters*).
//!
//! A fake deciding harness on the private `PATH` records its arguments and its
//! standard input, then prints a scripted answer or never exits. The launched
//! route is a recording fake of Claude Code.

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::lua::{config, refused};
use support::rhai::gone;
use support::{Run, Sandbox};

/// The task of every run. No notice and no refusal may hold it.
const TASK: &str = "the caller's private task";

/// The reason in every scripted answer. No notice may hold it.
const MODEL_REASON: &str = "a tiny tweak";

/// The settings: the deciding harness `decider` beside the three supported
/// harnesses, with `runs` harness runs.
fn settings(sandbox: &Sandbox, runs: u64) {
    sandbox.settings(
        &json!({
            "harnesses": {
                "claude": { "program": "claude", "adapter": "claude-code" },
                "codex": { "program": "codex", "adapter": "codex" },
                "gemini": { "program": "gemini", "adapter": "gemini-cli" },
                "plain": { "program": "plain-agent" },
                "decider": { "program": "decider", "adapter": "claude-code" },
            },
            "budgets": { "harnessRuns": runs },
        })
        .to_string(),
    );
}

/// A configuration whose kind `triage` a model routes, with `extra` fields in
/// the decision.
fn triage(extra: &str) -> String {
    config(
        &format!(
            r#"    triage = ravel.decide {{
      ask = {{ harness = "decider", provider = "anthropic", model = "small-model", effort = "low" }},
      choose = {{
        quick = {{ route = {{ claude, effort = "medium" }}, when = "A small change with a clear plan." }},
        deep = {{ route = {{ claude, effort = "xhigh" }}, when = "Design work, or a task with an unclear scope." }},
      }},
{extra}
    }},
    impl = {{ claude, effort = "high" }},"#
        ),
        "",
    )
}

/// A deciding harness that prints `answer`.
fn answering(sandbox: &Sandbox, answer: &str) -> support::lua::Recorded {
    sandbox.deciding("decider", &format!("printf '%s' '{answer}'"))
}

/// A deciding harness that never exits. It writes the process id of its
/// background child to the returned file.
fn hanging(sandbox: &Sandbox) -> (support::lua::Recorded, std::path::PathBuf) {
    let pids = sandbox.root.join("decider.pid");
    let recorded = sandbox.deciding("decider", &format!("sleep 60 &\necho $! > {pids:?}\nwait"));
    (recorded, pids)
}

fn start(sandbox: &Sandbox, kind: &str, extra: &[&str]) -> Run {
    let mut args = vec!["--json", "--kind", kind, "--prompt", TASK];
    args.extend_from_slice(extra);
    sandbox.run(&args)
}

/// The effort of the route that the fake Claude Code was launched with.
fn launched_effort(claude: &support::lua::Recorded) -> String {
    let argv = claude.argv().expect("the chosen route launched");
    assert_eq!(argv[2], "--effort", "{argv:?}");
    argv[3].clone()
}

fn pid_of(file: &Path) -> i32 {
    std::fs::read_to_string(file)
        .unwrap_or_else(|error| panic!("{}: {error}", file.display()))
        .trim()
        .parse()
        .unwrap()
}

/// Nothing that the model or the caller wrote reaches the notice.
fn assert_withheld(notice: &Value) {
    let whole = notice.to_string();
    assert!(!whole.contains(TASK), "{whole}");
    assert!(!whole.contains(MODEL_REASON), "{whole}");
    assert!(!whole.contains("A small change"), "{whole}");
}

#[test]
fn a_valid_answer_launches_the_chosen_route_and_the_notice_names_it() {
    let sandbox = Sandbox::new();
    settings(&sandbox, 1);
    let claude = sandbox.recording("claude");
    let decider = answering(
        &sandbox,
        &format!(r#"{{"choice":"quick","reason":"{MODEL_REASON}"}}"#),
    );
    sandbox.personal_lua(&triage(r#"      sees = { "kind", "taskId" },"#));

    let notice = start(&sandbox, "triage", &[]).report();

    assert_eq!(launched_effort(&claude), "medium");
    // The headless form of Claude Code, with the text on standard input.
    assert_eq!(
        decider.argv().unwrap(),
        ["-p", "--model", "small-model", "--effort", "low"]
    );
    let stdin = decider.stdin();
    for part in [
        "A small change with a clear plan.",
        "Design work, or a task with an unclear scope.",
        r#"{"kind":"triage","taskId":null}"#,
    ] {
        assert!(stdin.contains(part), "{part:?} in {stdin}");
    }
    assert!(stdin.ends_with(TASK), "{stdin}");
    assert_eq!(
        notice["decision"],
        json!({ "kind": "triage", "outcome": "chosen", "choice": "quick" })
    );
    let reason = notice["selection"]["reason"].as_str().unwrap();
    assert!(
        reason.contains("small-model") && reason.ends_with("quick"),
        "{reason}"
    );
    assert_eq!(notice["harnessRuns"][0]["harness"], "decider");
    assert_eq!(notice["harnessRuns"][0]["status"], "exited");
    assert_withheld(&notice);
}

#[test]
fn a_fenced_answer_is_read_without_its_fence() {
    let sandbox = Sandbox::new();
    settings(&sandbox, 1);
    let claude = sandbox.recording("claude");
    sandbox.deciding(
        "decider",
        "printf '%s\\n' '```json' '{\"choice\":\"deep\",\"reason\":\"r\"}' '```'",
    );
    sandbox.personal_lua(&triage(""));

    let notice = start(&sandbox, "triage", &[]).report();

    assert_eq!(launched_effort(&claude), "xhigh");
    assert_eq!(notice["decision"]["outcome"], "chosen");
}

#[test]
fn an_answer_outside_the_menu_takes_the_fallback_and_the_reason_names_invalid_answer() {
    let sandbox = Sandbox::new();
    settings(&sandbox, 1);
    let claude = sandbox.recording("claude");
    answering(&sandbox, r#"{"choice":"other","reason":"x"}"#);
    sandbox.personal_lua(&triage(r#"      fallback = "deep","#));

    let notice = start(&sandbox, "triage", &[]).report();

    assert_eq!(launched_effort(&claude), "xhigh");
    let reason = notice["selection"]["reason"].as_str().unwrap();
    assert!(reason.contains("invalid_answer"), "{reason}");
    assert_eq!(
        notice["decision"],
        json!({ "kind": "triage", "outcome": "invalid_answer", "choice": "deep" })
    );
}

#[test]
fn a_timeout_without_a_fallback_refuses_and_the_process_group_of_the_run_is_gone() {
    let sandbox = Sandbox::new();
    settings(&sandbox, 1);
    let claude = sandbox.recording("claude");
    let (decider, pids) = hanging(&sandbox);
    sandbox.personal_lua(&triage("      timeoutMs = 1000,"));

    let run = start(&sandbox, "triage", &[]);

    let error = refused(&run, "decision_failed");
    let remedy = error["remedy"].as_str().unwrap();
    assert!(
        remedy.contains("timeoutMs") && remedy.contains("timed_out"),
        "{remedy}"
    );
    assert!(
        error["message"].as_str().unwrap().contains("timed_out"),
        "{error}"
    );
    assert!(decider.argv().is_some(), "the deciding harness never ran");
    assert!(
        gone(pid_of(&pids)),
        "the background process of the run survived"
    );
    assert_eq!(claude.argv(), None, "a route launched after the refusal");
    assert!(!run.stderr.contains(TASK), "{}", run.stderr);
}

#[test]
fn no_budget_runs_no_harness_and_takes_the_fallback() {
    let sandbox = Sandbox::new();
    settings(&sandbox, 0);
    let claude = sandbox.recording("claude");
    let decider = answering(&sandbox, r#"{"choice":"quick","reason":"r"}"#);
    sandbox.personal_lua(&triage(r#"      fallback = "deep","#));

    let notice = start(&sandbox, "triage", &[]).report();

    assert_eq!(decider.argv(), None, "a harness ran without a budget");
    assert_eq!(launched_effort(&claude), "xhigh");
    assert_eq!(notice["decision"]["outcome"], "no_budget");
    assert_eq!(notice["harnessRuns"], json!([]));
}

#[test]
fn omitted_optional_fields_show_only_the_task_and_end_the_run_before_the_whole_deadline() {
    let sandbox = Sandbox::new();
    settings(&sandbox, 1);
    let claude = sandbox.recording("claude");
    let (decider, pids) = hanging(&sandbox);
    sandbox.personal_lua(&triage(r#"      fallback = "deep","#));
    let began = Instant::now();

    let notice = start(&sandbox, "triage", &["--timeout-ms", "10000"]).report();

    let stdin = decider.stdin();
    assert!(!stdin.contains("request fields"), "{stdin}");
    assert!(
        !stdin.contains(&sandbox.cwd.display().to_string()),
        "{stdin}"
    );
    assert!(stdin.ends_with(TASK), "{stdin}");
    assert_eq!(notice["harnessRuns"][0]["status"], "timed_out");
    assert_eq!(notice["decision"]["outcome"], "timed_out");
    assert_eq!(launched_effort(&claude), "xhigh");
    assert!(notice["selectionMs"].as_u64().unwrap() < 10_000, "{notice}");
    assert!(began.elapsed() < Duration::from_secs(10));
    assert!(
        gone(pid_of(&pids)),
        "the background process of the run survived"
    );
}

#[test]
fn a_short_deadline_with_time_to_spare_runs_the_harness_and_times_out() {
    let sandbox = Sandbox::new();
    settings(&sandbox, 1);
    let claude = sandbox.recording("claude");
    let (decider, _) = hanging(&sandbox);
    sandbox.personal_lua(&triage(
        r#"      fallback = "deep",
      timeoutMs = 1000,"#,
    ));

    let notice = start(&sandbox, "triage", &[]).report();

    assert!(decider.argv().is_some(), "the deciding harness never ran");
    assert_eq!(notice["harnessRuns"][0]["status"], "timed_out");
    let elapsed = notice["harnessRuns"][0]["elapsedMs"].as_u64().unwrap();
    assert!((800..10_000).contains(&elapsed), "{notice}");
    let reason = notice["selection"]["reason"].as_str().unwrap();
    assert!(
        reason.contains("timed_out") && !reason.contains("no_time"),
        "{reason}"
    );
    assert_eq!(launched_effort(&claude), "xhigh");
}

#[test]
fn too_little_time_runs_no_harness_and_the_reason_names_no_time() {
    let sandbox = Sandbox::new();
    settings(&sandbox, 1);
    let claude = sandbox.recording("claude");
    let decider = answering(&sandbox, r#"{"choice":"quick","reason":"r"}"#);
    sandbox.personal_lua(&triage(r#"      fallback = "deep","#));

    let notice = start(&sandbox, "triage", &["--timeout-ms", "5000"]).report();

    assert_eq!(decider.argv(), None, "a harness ran with too little time");
    let reason = notice["selection"]["reason"].as_str().unwrap();
    assert!(reason.contains("no_time"), "{reason}");
    assert_eq!(launched_effort(&claude), "xhigh");
    assert_eq!(notice["harnessRuns"], json!([]));
}

#[test]
fn every_outcome_without_a_fallback_refuses_with_its_outcome_and_setting() {
    // (outcome, the decider's body or None for a missing program, runs, timeout, setting)
    let cases: [(&str, Option<&str>, u64, &str, &str); 5] = [
        (
            "no_budget",
            Some("exit 0"),
            0,
            "30000",
            "budgets.harnessRuns",
        ),
        (
            "no_time",
            Some("exit 0"),
            1,
            "5000",
            "timeoutMs in settings.json",
        ),
        ("unavailable", None, 1, "30000", "PATH"),
        (
            "failed",
            Some("echo broken >&2\nexit 1"),
            1,
            "30000",
            "headless",
        ),
        (
            "invalid_answer",
            Some("echo 'I would pick quick.'"),
            1,
            "30000",
            "answer format",
        ),
    ];
    for (outcome, body, runs, timeout, setting) in cases {
        let sandbox = Sandbox::new();
        settings(&sandbox, runs);
        let claude = sandbox.recording("claude");
        if let Some(body) = body {
            sandbox.deciding("decider", body);
        }
        sandbox.personal_lua(&triage(""));

        let run = start(&sandbox, "triage", &["--timeout-ms", timeout]);

        let error = refused(&run, "decision_failed");
        let remedy = error["remedy"].as_str().unwrap();
        assert!(remedy.contains(outcome), "{outcome}: {remedy}");
        assert!(remedy.contains(setting), "{outcome}: {remedy}");
        assert!(
            error["message"].as_str().unwrap().contains(outcome),
            "{error}"
        );
        assert_eq!(claude.argv(), None, "{outcome}: a route launched");
        assert!(!run.stderr.contains("I would pick"), "{}", run.stderr);
        assert!(!run.stderr.contains(TASK), "{}", run.stderr);
    }
}

#[test]
fn an_unavailable_or_failed_run_takes_the_fallback() {
    for (outcome, body) in [("unavailable", None), ("failed", Some("exit 7"))] {
        let sandbox = Sandbox::new();
        settings(&sandbox, 1);
        let claude = sandbox.recording("claude");
        if let Some(body) = body {
            sandbox.deciding("decider", body);
        }
        sandbox.personal_lua(&triage(r#"      fallback = "deep","#));

        let notice = start(&sandbox, "triage", &[]).report();

        assert_eq!(launched_effort(&claude), "xhigh", "{outcome}");
        assert_eq!(notice["decision"]["outcome"], outcome, "{notice}");
        let status = &notice["harnessRuns"][0]["status"];
        assert_eq!(
            status,
            if body.is_some() {
                "exited"
            } else {
                "unavailable"
            }
        );
    }
}

#[test]
fn a_misspelt_field_of_a_fixed_decision_refuses_every_kind_at_load() {
    let sandbox = Sandbox::new();
    settings(&sandbox, 1);
    let claude = sandbox.recording("claude");
    sandbox.personal_lua(&triage(r#"      fallbak = "deep","#));

    let error = refused(&start(&sandbox, "impl", &[]), "host_request_invalid");

    let message = error["message"].as_str().unwrap();
    assert!(message.contains("ravel.decide"), "{message}");
    assert!(message.contains(r#"did you mean "fallback""#), "{message}");
    assert_eq!(error["stage"], "load", "{error}");
    assert_eq!(claude.argv(), None);
}

#[test]
fn each_field_of_a_decision_is_checked_with_its_path() {
    let cases = [
        (
            r#"ravel.decide { ask = { program = "x", args = {}, provider = "p", model = "m", effort = "e" },
                choose = { a = { route = claude, when = "w" } } }"#,
            "command route",
        ),
        (
            r#"ravel.decide { ask = claude, choose = { a = { route = { claude, efort = "x" }, when = "w" } } }"#,
            "choose.a.route.efort",
        ),
        (
            r#"ravel.decide { ask = claude, choose = { a = { route = claude } } }"#,
            "both route and when",
        ),
        (
            r#"ravel.decide { ask = claude, choose = { Big = { route = claude, when = "w" } } }"#,
            "no menu name",
        ),
        (r#"ravel.decide { ask = claude, choose = {} }"#, "holds 0"),
        (
            r#"ravel.decide { ask = claude, choose = { a = { route = claude, when = "w" } }, fallback = "b" }"#,
            "no name of the menu",
        ),
        (
            r#"ravel.decide { ask = claude, choose = { a = { route = claude, when = "w" } }, timeoutMs = 999 }"#,
            "at least 1000",
        ),
        (
            r#"ravel.decide { ask = claude, choose = { a = { route = claude, when = "w" } }, sees = { "originalPrompt" } }"#,
            "sees[1]",
        ),
    ];
    for (decision, expected) in cases {
        let sandbox = Sandbox::new();
        settings(&sandbox, 1);
        sandbox.personal_lua(&config(&format!("    triage = {decision},"), ""));
        let error = refused(&start(&sandbox, "triage", &[]), "host_request_invalid");
        let message = error["message"].as_str().unwrap();
        assert!(message.contains(expected), "{expected:?} in {message}");
    }
}

#[test]
fn a_route_function_can_return_a_decision_and_a_later_change_to_a_base_changes_nothing() {
    let sandbox = Sandbox::new();
    settings(&sandbox, 1);
    let claude = sandbox.recording("claude");
    answering(&sandbox, r#"{"choice":"quick","reason":"r"}"#);
    sandbox.personal_lua(&config(
        r#"    triage = function(request)
      local base = { harness = "claude", provider = "anthropic", model = "m", effort = "medium" }
      local decision = ravel.decide {
        ask = { harness = "decider", provider = "anthropic", model = "small-model" },
        choose = { quick = { route = { base }, when = "w" } },
      }
      base.effort = "changed"
      rawset(decision, "choose", {})
      return decision
    end,"#,
        "",
    ));

    let notice = start(&sandbox, "triage", &[]).report();

    assert_eq!(launched_effort(&claude), "medium");
    let reason = notice["selection"]["reason"].as_str().unwrap();
    assert!(reason.contains("from the function at"), "{reason}");
    assert_eq!(notice["decision"]["choice"], "quick");
}

#[test]
fn a_deciding_model_without_an_adapter_or_with_an_unwritable_route_is_unsupported() {
    for (ask, expected) in [
        (
            r#"{ harness = "plain", provider = "p", model = "m" }"#,
            "no adapter",
        ),
        (
            r#"{ harness = "gemini", provider = "google", model = "m", effort = "low" }"#,
            "effort",
        ),
    ] {
        let sandbox = Sandbox::new();
        settings(&sandbox, 1);
        sandbox.personal_lua(&config(
            &format!(
                r#"    triage = ravel.decide {{ ask = {ask}, fallback = "a",
      choose = {{ a = {{ route = claude, when = "w" }} }} }},"#
            ),
            "",
        ));
        let error = refused(&start(&sandbox, "triage", &[]), "route_unsupported");
        let message = error["message"].as_str().unwrap();
        assert!(message.contains("kinds.triage.ask"), "{message}");
        assert!(
            format!("{message} {}", error["remedy"]).contains(expected),
            "{expected:?} in {error}"
        );
    }
}

#[test]
fn a_script_run_with_headless_args_takes_the_headless_form_of_each_adapter() {
    let sandbox = Sandbox::new();
    settings(&sandbox, 3);
    let agent = sandbox.recording("plain-agent");
    let claude = sandbox.deciding("claude", "echo claude-answer");
    let codex = sandbox.deciding("codex", "echo codex-answer");
    let gemini = sandbox.deciding("gemini", "echo gemini-answer");
    sandbox.personal_lua(&config(
        r#"    impl = function(request)
      local routes = {
        { harness = "claude", provider = "anthropic", model = "cm", effort = "high", directories = { "/d" } },
        { harness = "codex", provider = "openai", model = "xm", effort = "low", args = { "--sandbox", "read-only" } },
        { harness = "gemini", provider = "google", model = "gm", directories = { "/g" } },
      }
      local answers = {}
      for index, route in ipairs(routes) do
        local run = ravel.run_harness {
          harness = route.harness, args = ravel.headless_args(route), stdin = "question " .. index,
        }
        answers[index] = run.stdout:gsub("%s+$", "")
      end
      return { program = "plain-agent", provider = "p", model = "m", effort = "e", args = answers }
    end,"#,
        "",
    ));

    start(&sandbox, "impl", &[]).report();

    assert_eq!(
        claude.argv().unwrap(),
        ["-p", "--model", "cm", "--effort", "high", "--add-dir", "/d"]
    );
    assert_eq!(
        codex.argv().unwrap(),
        [
            "exec",
            "--model",
            "xm",
            "-c",
            "model_reasoning_effort=\"low\"",
            "--sandbox",
            "read-only"
        ]
    );
    assert_eq!(
        gemini.argv().unwrap(),
        [
            "--model",
            "gm",
            "--include-directories=/g",
            "--prompt=Answer the request above."
        ]
    );
    for (index, recorded) in [&claude, &codex, &gemini].into_iter().enumerate() {
        assert_eq!(recorded.stdin(), format!("question {}", index + 1));
    }
    assert_eq!(
        agent.argv().unwrap(),
        ["claude-answer", "codex-answer", "gemini-answer"]
    );
}
