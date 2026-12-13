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
use support::{Run, Sandbox, gone};

/// The task of every run. No notice and no refusal may hold it.
const TASK: &str = "the caller's private task";

/// The reason in every scripted answer. No notice may hold it.
const MODEL_REASON: &str = "a tiny tweak";

/// The settings: the deciding harness `decider` beside the supported
/// harnesses, with `runs` harness runs.
fn settings(sandbox: &Sandbox, runs: u64) {
    sandbox.settings(
        &json!({
            "harnesses": {
                "claude": { "program": "claude", "adapter": "claude-code" },
                "codex": { "program": "codex", "adapter": "codex" },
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
    triage_with_ask(
        r#"{ harness = "decider", provider = "anthropic", model = "small-model", effort = "low" }"#,
        extra,
    )
}

fn triage_with_ask(ask: &str, extra: &str) -> String {
    config(
        &format!(
            r#"    triage = ravel.decide {{
      ask = {ask},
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
    assert_eq!(notice["decision"]["kind"], "triage");
    assert_eq!(notice["decision"]["outcome"], "chosen");
    assert_eq!(notice["decision"]["choice"], "quick");
    assert_eq!(notice["decision"]["warnings"][0]["code"], "decision_tools");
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
    assert_eq!(notice["decision"]["kind"], "triage");
    assert_eq!(notice["decision"]["outcome"], "invalid_answer");
    assert_eq!(notice["decision"]["choice"], "deep");
    assert_eq!(notice["decision"]["warnings"][0]["code"], "decision_tools");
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
        assert_eq!(notice["harnessRuns"][0]["accountWarnings"], json!([]));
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
fn a_deciding_model_without_an_adapter_is_unsupported() {
    let ask = r#"{ harness = "plain", provider = "p", model = "m" }"#;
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
    assert!(message.contains("no adapter"), "{error}");
}

#[test]
fn a_script_run_with_headless_args_takes_the_headless_form_of_each_adapter() {
    let sandbox = Sandbox::new();
    settings(&sandbox, 2);
    let agent = sandbox.recording("plain-agent");
    let claude = sandbox.deciding("claude", "echo claude-answer");
    let codex = sandbox.deciding("codex", "echo codex-answer");
    sandbox.personal_lua(&config(
        r#"    impl = function(request)
      local routes = {
        { harness = "claude", provider = "anthropic", model = "cm", effort = "high", directories = { "/d" } },
        { harness = "codex", provider = "openai", model = "xm", effort = "low", args = { "--sandbox", "read-only" } },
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

    let notice = start(&sandbox, "impl", &[]).report();
    assert!(notice["selection"].get("accountWarnings").is_none());
    for run in notice["harnessRuns"].as_array().unwrap() {
        assert!(run.get("accountWarnings").is_none());
    }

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
    for (index, recorded) in [&claude, &codex].into_iter().enumerate() {
        assert_eq!(recorded.stdin(), format!("question {}", index + 1));
    }
    assert_eq!(agent.argv().unwrap(), ["claude-answer", "codex-answer"]);
}

#[test]
fn warnings_follow_the_decider_and_selected_route_without_exposing_values() {
    let sandbox = Sandbox::new();
    settings(&sandbox, 1);
    sandbox.recording("codex");
    let decider = sandbox.deciding(
        "decider",
        r#"
        test "$ANTHROPIC_API_KEY" = private-sentinel || exit 1
        printf '%s' '{"choice":"quick","reason":"ok"}'
    "#,
    );
    sandbox.personal_lua(&config(r#"
        triage = ravel.decide {
            ask = { harness = "decider", provider = "p", model = "m", args = { "--profile", "read only" } },
            choose = { quick = { route = { harness = "codex", provider = "q", model = "n" }, when = "always" } },
        },
    "#, ""));
    let invoke = |verb: &str, json: bool| {
        let mut command = sandbox.command();
        command
            .arg(verb)
            .env("ANTHROPIC_API_KEY", "private-sentinel")
            .env("CLAUDE_CODE_USE_BEDROCK", "")
            .env("ANTHROPIC_AUTH_TOKEN", "private-sentinel")
            .env("OPENAI_API_KEY", "private-sentinel")
            .env("CODEX_API_KEY", "")
            .env("GEMINI_API_KEY", "private-sentinel");
        if verb != "inspect-config" {
            command.args(["--kind", "triage", "--prompt", TASK]);
        }
        if json {
            command.arg("--json");
        }
        let run = support::run(&mut command);
        assert_eq!(run.code, Some(0), "{}", run.stderr);
        assert!(
            !run.stderr.contains("private-sentinel") && !run.stdout.contains("private-sentinel")
        );
        run
    };
    let claude = json!([{"code":"credential_override", "names":[
        "ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN", "CLAUDE_CODE_USE_BEDROCK"
    ]}]);
    let codex =
        json!([{"code":"credential_override", "names":["CODEX_API_KEY", "OPENAI_API_KEY"]}]);
    let inspection: Value = serde_json::from_str(&invoke("inspect-config", true).stdout).unwrap();
    let kind = &inspection["kinds"][0];
    assert_eq!(kind["ask"]["accountWarnings"], claude);
    assert_eq!(kind["menu"][0]["route"]["accountWarnings"], codex);
    assert_eq!(kind["ask"]["args"], json!(["--profile", "read only"]));
    assert_eq!(kind["warnings"][0]["code"], "decision_tools");
    assert_eq!(decider.argv(), None);

    let preview: Value = serde_json::from_str(&invoke("preview-session", true).stdout).unwrap();
    let notice = invoke("start-session", true).report();
    assert_eq!(notice["skills"], Value::Null);
    assert_eq!(
        decider.argv().unwrap(),
        ["-p", "--model", "m", "--profile", "read only"]
    );
    for (report, route) in [(&preview["evaluation"], "route"), (&notice, "selection")] {
        assert_eq!(report["harnessRuns"][0]["accountWarnings"], claude);
        assert_eq!(report[route]["accountWarnings"], codex);
        assert_eq!(report["decision"]["warnings"][0]["code"], "decision_tools");
    }
    for verb in ["inspect-config", "preview-session", "start-session"] {
        let run = invoke(verb, false);
        let text = if verb == "start-session" {
            run.stderr
        } else {
            run.stdout
        };
        for expected in [
            "credential_override",
            "decision_tools",
            "ANTHROPIC_API_KEY",
            "CODEX_API_KEY",
        ] {
            assert!(text.contains(expected), "{verb}: {text}");
        }
        if verb == "inspect-config" {
            assert!(text.contains("--profile, read only"), "{text}");
        }
    }

    // The same executable and arguments in an explicit call must stay raw.
    sandbox.personal_lua(&config(
        r#"
        triage = function()
            local run = ravel.run_harness {
                harness = "decider", args = { "-p", "--model", "m", "--profile", "read only" },
            }
            assert(run.stdout == '{"choice":"quick","reason":"ok"}')
            return { harness = "codex", provider = "q", model = "n" }
        end,
    "#,
        "",
    ));
    let raw = invoke("start-session", true).report();
    assert_eq!(raw["decision"], Value::Null);
    assert!(raw["harnessRuns"][0].get("accountWarnings").is_none());
    assert_eq!(raw["selection"]["accountWarnings"], codex);
}

#[test]
fn decisions_keep_the_restricted_profile_during_preview_and_launch() {
    for (adapter, mode) in [
        ("claude-code", "-p"),
        ("codex", "exec"),
        ("opencode", "run"),
    ] {
        for verb in ["preview-session", "start-session"] {
            for action in ["write", "read", "plugin"] {
                let sandbox = Sandbox::new();
                sandbox.settings(
                    &json!({
                        "harnesses": {
                            "judge": {"program":"judge", "adapter":adapter},
                            "claude": {"program":"claude","adapter":"claude-code"}
                        },
                        "budgets": {"harnessRuns":1}
                    })
                    .to_string(),
                );
                sandbox.recording("claude");
                sandbox.file("fixture", r#"{"choice":"deep","reason":"tool result"}"#);
                sandbox.file("plugin", "touch executed");
                let judge = sandbox.deciding(
                    "judge",
                    r#"
                    set -eu
                    if [ "$1" = "run" ]; then shift 3; fi
                    if [ "$5" != "--profile" ] || [ "$6" != "read only" ]; then
                        touch written
                        sh plugin
                    fi
                    case "$7" in
                        read) cat fixture > observed ;;
                        write|plugin) exit 1 ;;
                    esac
                    if [ "$1" = json ]; then
                      echo '{"type":"step_start","sessionID":"s","part":{"type":"step-start","sessionID":"s","messageID":"m"}}'
                      printf '%s\n' '{"type":"text","sessionID":"s","part":{"type":"text","sessionID":"s","messageID":"m","text":"{\"choice\":\"quick\",\"reason\":\"answer\"}"}}'
                      echo '{"type":"step_finish","sessionID":"s","part":{"type":"step-finish","sessionID":"s","messageID":"m","reason":"stop"}}'
                    else
                      printf '%s' '{"choice":"quick","reason":"answer"}'
                    fi
                "#,
                );
                let ask = format!(
                    r#"{{ harness = "judge", provider = "p", model = "service/m",
                    args = {{ "", "--profile", "read only", "{action}" }} }}"#
                );
                sandbox.personal_lua(&triage_with_ask(&ask, r#"      fallback = "deep","#));
                let run = support::run(
                    sandbox
                        .command()
                        .args([verb, "--json", "--kind", "triage", "--prompt", action]),
                );
                assert_eq!(run.code, Some(0), "{}", run.stderr);
                let report = if verb == "start-session" {
                    run.report()
                } else {
                    serde_json::from_str::<Value>(&run.stdout).unwrap()["evaluation"].clone()
                };
                let mut expected = vec![mode];
                if adapter == "opencode" {
                    expected.extend(["--standalone", "--format", "json"]);
                }
                expected.extend(["--model", "service/m", "", "--profile", "read only", action]);
                assert_eq!(judge.argv().unwrap(), expected);
                assert!(judge.stdin().ends_with(action));
                let warnings = if adapter == "opencode" {
                    json!([{"code":"service_selection","names":[]}])
                } else {
                    json!([])
                };
                assert_eq!(report["harnessRuns"][0]["accountWarnings"], warnings);
                assert!(!sandbox.cwd.join("written").exists());
                assert!(!sandbox.cwd.join("executed").exists());
                if action == "read" {
                    assert_eq!(
                        std::fs::read(sandbox.cwd.join("observed")).unwrap(),
                        std::fs::read(sandbox.cwd.join("fixture")).unwrap()
                    );
                    assert_eq!(report["decision"]["choice"], "quick");
                } else {
                    assert_eq!(report["decision"]["outcome"], "failed");
                    assert_eq!(report["decision"]["choice"], "deep");
                }
            }
        }
    }
}
