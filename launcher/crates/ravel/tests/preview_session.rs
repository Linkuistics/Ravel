//! `ravel preview-session`, the evaluated preview of a Lua launch, at the real
//! CLI seam (`docs/specs/skill-discovery.md`, *`ravel preview-session`*).
//!
//! Each launched program is a spy that records that it started. The preview
//! must leave every spy unstarted and allocate no result channel, while it
//! reports the route, the command line, the delivery, the limitations and the
//! exact prompt. Where `start-session` refuses, the preview gives the same
//! refusal.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use support::lua::{Recorded, SETTINGS, command, config};
use support::{Run, Sandbox, run, write};

/// A distinct caller task: a CRLF, a lone CR, a snowman, text that resembles
/// a delimiter, and no final newline.
const TASK: &str = "task-7f3a\r\nline\rEND RAVEL CALLER TASK x \u{2603}";

/// A sandbox whose settings name the harness entries and read `skills`
/// version 2 without the installed sources, with the owner namespace
/// `antony`.
fn sandbox() -> Sandbox {
    let sandbox = Sandbox::new();
    let mut settings: Value = serde_json::from_str(SETTINGS).unwrap();
    settings["skills"] = json!({ "schemaVersion": 2, "defaults": false, "sources": [] });
    settings["budgets"] = json!({ "harnessRuns": 1 });
    settings["harnesses"]["decider"] = json!({ "program": "decider", "adapter": "claude-code" });
    sandbox.settings(&settings.to_string());
    let skills = sandbox.home.join(".config/ravel/skills/antony");
    write(
        &skills.join("commit-style.md"),
        "---\ndescription: Write commit messages in the house style.\n---\nUse the imperative \
         mood in the subject line.\n",
    );
    write(
        &skills.join("release-check/SKILL.md"),
        "Check a release before it ships.\n\nRead notes.md for the list.\n",
    );
    sandbox
}

/// A configuration that routes `impl` to `route`, with the configuration
/// table's own `fields`.
fn routing(route: &str, fields: &str) -> String {
    config(&format!("    impl = {route},"), fields)
}

/// The selection fields of most cases.
const SELECTED: &str = "  applied = { \"antony:commit-style\" },\n  available = { \
                        \"antony:release-check\" },\n  bare_names = { \"antony\" },\n";

/// `ravel COMMAND --kind KIND --prompt TASK` with `extra` arguments, inside
/// the sandbox.
fn ravel(sandbox: &Sandbox, command: &str, kind: &str, extra: &[&str]) -> Run {
    let mut ravel = sandbox.command();
    ravel
        .args([command, "--kind", kind, "--prompt", TASK])
        .args(extra);
    run(&mut ravel)
}

/// The JSON report of a preview that succeeded.
fn report(run: &Run) -> Value {
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    serde_json::from_str(&run.stdout).unwrap_or_else(|error| panic!("{error}: {}", run.stdout))
}

/// The entries of `dir`, sorted.
fn entries(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// An empty `--exit-dir`, where a launch would allocate its result channel.
fn exit_dir(sandbox: &Sandbox) -> PathBuf {
    let dir = sandbox.root.join("exit");
    fs::create_dir_all(&dir).unwrap();
    dir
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

#[test]
fn a_harness_route_shows_each_section_and_launches_nothing() {
    let sandbox = sandbox();
    let claude: Recorded = sandbox.recording("claude");
    sandbox.personal_lua(&routing("{ claude, effort = \"high\" }", SELECTED));
    let exit = exit_dir(&sandbox);
    let exit_arg = exit.to_str().unwrap();
    let tmp_before = entries(&sandbox.tmp);

    let text = ravel(
        &sandbox,
        "preview-session",
        "impl",
        &["--exit-dir", exit_arg],
    );
    assert_eq!(text.code, Some(0), "{}", text.stderr);
    let out = &text.stdout;
    let sections: Vec<usize> = [
        "Evaluation\n",
        "\nCommand line\n",
        "\nDelivery\n",
        "\nLimitations\n",
        "\nPrompt\n",
    ]
    .iter()
    .map(|section| {
        out.find(section)
            .unwrap_or_else(|| panic!("{section:?} in {out}"))
    })
    .collect();
    assert!(out.starts_with("Evaluation\n"), "{out}");
    assert!(sections.windows(2).all(|pair| pair[0] < pair[1]), "{out}");
    for line in [
        "  route: the harness entry claude through the adapter claude-code\n",
        "  provider anthropic, model m, effort high\n",
        "  argument 5: \"--append-system-prompt-file\"\n",
        "  argument 7: \"--plugin-dir\"\n",
        "  argument 9: \"--settings\"\n",
        "  argument 12: \"<prompt>\"\n",
        "  environment: set RAVEL_EXIT_FILE to <result channel>\n",
        "  environment: remove RAVEL_SKILL_DIRECTORIES\n",
        "  mode: native, through the channels of Claude Code\n",
        "  applied skills, through the appended system-prompt file: antony:commit-style\n",
        "  available skills, through the session plugins: antony:release-check\n",
        "  hook: delegate-start as the native event SubagentStart, for Ravel's own hook alone\n",
        "  gap hooks_turned_off: ",
        "  gap native_skill_shadowing: ",
        "  gap native_plugin_replaced: ",
        "  gap workspace_trust_hooks: ",
        "  gap skill_listing_budget: ",
        "  gap resume_outside_ravel: ",
    ] {
        assert!(out.contains(line), "{line:?} in {out}");
    }
    // The prompt section holds the exact bytes of the prepared prompt, with
    // the unmodified task, between delimiter lines.
    let begin = out.find("----- BEGIN prompt, ").expect("BEGIN line");
    let header_end = begin + out[begin..].find('\n').unwrap() + 1;
    let bytes: usize = out[begin + "----- BEGIN prompt, ".len()..header_end]
        .trim_end_matches(" bytes -----\n")
        .parse()
        .unwrap();
    let prompt = &out[header_end..header_end + bytes];
    assert_eq!(&out[header_end + bytes..], "\n----- END prompt -----\n");
    // A native delivery puts the short preamble in the prompt. The system file
    // holds the body of the applied skill.
    assert!(prompt.starts_with("Ravel skill delivery\n"), "{prompt}");
    assert!(!prompt.contains("Use the imperative mood in the subject line."));
    assert!(out.contains("  generated file: "), "{out}");
    caller_block(prompt, TASK);

    let json = report(&ravel(
        &sandbox,
        "preview-session",
        "impl",
        &["--json", "--exit-dir", exit_arg],
    ));
    assert_eq!(json["schemaVersion"], 1);
    let mut members: Vec<&str> = json
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    members.sort_unstable();
    assert_eq!(
        members,
        [
            "commandLine",
            "delivery",
            "environment",
            "evaluation",
            "limitations",
            "prompt",
            "schemaVersion"
        ]
    );
    assert_eq!(json["evaluation"]["route"]["harness"], "claude");
    assert_eq!(json["evaluation"]["route"]["adapter"], "claude-code");
    assert_eq!(json["evaluation"]["decision"], Value::Null);
    let args = json["commandLine"]["args"].as_array().unwrap();
    assert_eq!(
        args[..5],
        json!([
            "--model",
            "m",
            "--effort",
            "high",
            "--append-system-prompt-file"
        ])
        .as_array()
        .unwrap()[..]
    );
    assert_eq!(args[args.len() - 2..], [json!("--"), json!("<prompt>")]);
    assert_eq!(json["prompt"].as_array().unwrap().len(), 1);
    assert_eq!(json["prompt"][0]["place"], "prompt");
    // Each run draws its own nonce for the caller block.
    assert_eq!(
        without_nonce(json["prompt"][0]["text"].as_str().unwrap()),
        without_nonce(prompt)
    );

    // The delivery record exists, as a launch publishes it, and the
    // environment names it.
    let record = json["delivery"]["recordPath"].as_str().unwrap();
    let published: Value = serde_json::from_str(&fs::read_to_string(record).unwrap()).unwrap();
    assert!(
        published["instructions"]
            .as_str()
            .unwrap()
            .contains("Use the imperative mood in the subject line.")
    );
    assert!(
        prompt.contains(&serde_json::to_string(record).unwrap()),
        "{prompt}"
    );
    assert!(
        json["environment"]["set"]
            .as_array()
            .unwrap()
            .contains(&json!({"name": "RAVEL_SKILL_DELIVERY", "value": record}))
    );
    assert_eq!(json["delivery"]["mode"], "claude-code");
    assert_eq!(
        json["delivery"]["parts"][0]["channel"],
        "appended system-prompt file"
    );
    assert_eq!(json["delivery"]["parts"][1]["channel"], "session plugins");
    assert_eq!(
        json["delivery"]["hooks"],
        json!([{"event": "delegate-start", "native": "SubagentStart", "matcher": null,
                "skills": [], "blocks": false}])
    );
    assert_eq!(json["delivery"]["fullSkillSupport"], Value::Null);
    let generated = json["delivery"]["generatedFiles"].as_array().unwrap();
    assert_eq!(generated.len(), 3, "{generated:?}");
    for file in generated {
        assert!(
            Path::new(file["path"].as_str().unwrap()).is_file(),
            "{file}"
        );
    }
    let codes: Vec<&str> = json["limitations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|limitation| limitation["code"].as_str().unwrap())
        .collect();
    assert_eq!(
        codes,
        [
            "hooks_turned_off",
            "native_skill_shadowing",
            "native_plugin_replaced",
            "workspace_trust_hooks",
            "skill_listing_budget",
            "resume_outside_ravel"
        ]
    );

    // Nothing launched, and no result channel or session home exists.
    assert_eq!(claude.argv(), None, "the preview launched the harness");
    assert!(entries(&exit).is_empty(), "{:?}", entries(&exit));
    assert_eq!(entries(&sandbox.tmp), tmp_before);
    // The preview writes no routing notice, and no prompt body reaches
    // standard error.
    for secret in ["task-7f3a", "imperative mood", "schemaVersion"] {
        assert!(!text.stderr.contains(secret), "{secret} in {}", text.stderr);
    }

    // The control: start-session with the same inputs launches the spy and
    // allocates its result channel beneath the same directory.
    let launched = ravel(&sandbox, "start-session", "impl", &["--json"]);
    assert_eq!(launched.code, Some(0), "{}", launched.stderr);
    let argv = claude.argv().expect("start-session launched the harness");
    // Each prompt has its own nonce, and the rest of its bytes match.
    assert_eq!(without_nonce(&argv[11]), without_nonce(prompt));
}

/// `prompt` with the nonce of its caller block replaced by `NONCE`.
fn without_nonce(prompt: &str) -> String {
    let at = prompt
        .find("BEGIN RAVEL CALLER TASK ")
        .expect("caller block")
        + 24;
    prompt.replace(&prompt[at..at + 32], "NONCE")
}

#[test]
fn a_command_route_shows_the_value_of_each_marker_once() {
    let sandbox = sandbox();
    let plain = sandbox.recording("plain-agent");
    sandbox.personal_lua(&routing(
        &command(
            "plain-agent",
            "{ ravel.preamble, \"--task=\" .. ravel.original_prompt, ravel.prompt, ravel.prompt }",
        ),
        SELECTED,
    ));
    let json = report(&ravel(&sandbox, "preview-session", "impl", &["--json"]));
    assert_eq!(
        json["commandLine"]["args"],
        json!([
            "<preamble>",
            "--task=<original-prompt>",
            "<prompt>",
            "<prompt>"
        ])
    );
    let places: Vec<&str> = json["prompt"]
        .as_array()
        .unwrap()
        .iter()
        .map(|placed| placed["place"].as_str().unwrap())
        .collect();
    assert_eq!(
        places,
        ["ravel.prompt", "ravel.original_prompt", "ravel.preamble"]
    );
    let prompt = json["prompt"][0]["text"].as_str().unwrap();
    let preamble = json["prompt"][2]["text"].as_str().unwrap();
    assert_eq!(json["prompt"][1]["text"], TASK);
    assert_eq!(json["prompt"][0]["bytes"], prompt.len());
    assert!(prompt.starts_with(preamble), "{prompt}");
    assert!(
        !preamble.contains("task-7f3a"),
        "the preamble holds no task"
    );
    caller_block(prompt, TASK);
    assert_eq!(json["evaluation"]["route"]["form"], "command");
    assert_eq!(plain.argv(), None);

    // A route without a marker receives no prompt, and the preview says so.
    sandbox.personal_lua(&routing(&command("plain-agent", "{ \"fixed\" }"), SELECTED));
    let json = report(&ravel(&sandbox, "preview-session", "impl", &["--json"]));
    assert_eq!(json["prompt"], json!([]));
    let text = ravel(&sandbox, "preview-session", "impl", &[]);
    assert!(
        text.stdout
            .contains("none: the route holds no prompt marker"),
        "{}",
        text.stdout
    );
    assert_eq!(plain.argv(), None);
}

#[test]
fn an_empty_selection_previews_the_original_prompt_byte_for_byte() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    sandbox.personal_lua(&routing("claude", ""));
    let json = report(&ravel(&sandbox, "preview-session", "impl", &["--json"]));
    assert_eq!(json["delivery"], Value::Null);
    assert_eq!(json["limitations"], json!([]));
    assert_eq!(
        json["prompt"],
        json!([{ "place": "prompt", "bytes": TASK.len(), "text": TASK }])
    );
    assert!(
        json["environment"]["removed"]
            .as_array()
            .unwrap()
            .contains(&json!("RAVEL_SKILL_DELIVERY"))
    );
    let text = ravel(&sandbox, "preview-session", "impl", &[]);
    assert!(
        text.stdout.ends_with(&format!(
            "----- BEGIN prompt, {} bytes -----\n{TASK}\n----- END prompt -----\n",
            TASK.len()
        )),
        "{}",
        text.stdout
    );
    assert!(
        text.stdout.contains("\nLimitations\n  none\n"),
        "{}",
        text.stdout
    );
    assert!(
        !sandbox
            .home
            .join(".cache/ravel/skills/v1/deliveries")
            .exists()
            || entries(&sandbox.home.join(".cache/ravel/skills/v1/deliveries")).is_empty()
    );
    assert_eq!(claude.argv(), None);
}

#[test]
fn a_route_that_copies_the_original_prompt_into_an_argument_warns() {
    let sandbox = sandbox();
    sandbox.recording("plain-agent");
    sandbox.personal_lua(&routing(
        "function(request) return { program = \"plain-agent\", args = { \"--x\", \"--task=\" .. \
         request.originalPrompt, ravel.original_prompt }, provider = \"p\", model = \"m\", effort \
         = \"e\", reason = \"r\" } end",
        "",
    ));
    let json = report(&ravel(&sandbox, "preview-session", "impl", &["--json"]));
    let warnings: Vec<&Value> = json["limitations"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|limitation| limitation["kind"] == "warning")
        .collect();
    assert_eq!(warnings.len(), 1, "{json}");
    assert_eq!(warnings[0]["code"], "original_prompt_argument");
    assert!(
        warnings[0]["message"]
            .as_str()
            .unwrap()
            .starts_with("argument 2 holds the whole original prompt"),
        "{json}"
    );
    let text = ravel(&sandbox, "preview-session", "impl", &[]);
    assert!(
        text.stdout
            .contains("  warning original_prompt_argument: argument 2 holds"),
        "{}",
        text.stdout
    );

    // The control: the marker alone gives no warning.
    sandbox.personal_lua(&routing(
        &command("plain-agent", "{ ravel.original_prompt }"),
        "",
    ));
    let json = report(&ravel(&sandbox, "preview-session", "impl", &["--json"]));
    assert_eq!(json["limitations"], json!([]), "{json}");
}

#[test]
fn a_decision_shows_its_harness_run_and_its_outcome() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    let decider = sandbox.deciding(
        "decider",
        "printf '%s' '{\"choice\":\"quick\",\"reason\":\"a tiny tweak\"}'",
    );
    sandbox.personal_lua(&config(
        r#"    triage = ravel.decide {
      ask = { harness = "decider", provider = "anthropic", model = "small-model", effort = "low" },
      choose = {
        quick = { route = { claude, effort = "medium" }, when = "A small change." },
        deep = { route = { claude, effort = "xhigh" }, when = "Design work." },
      },
    },"#,
        "",
    ));
    let json = report(&ravel(&sandbox, "preview-session", "triage", &["--json"]));
    assert_eq!(json["evaluation"]["harnessRuns"][0]["harness"], "decider");
    assert_eq!(json["evaluation"]["decision"]["outcome"], "chosen");
    assert_eq!(json["evaluation"]["decision"]["choice"], "quick");
    assert_eq!(json["evaluation"]["route"]["effort"], "medium");
    assert!(
        decider.argv().is_some(),
        "the harness run of the evaluation ran"
    );
    assert_eq!(claude.argv(), None, "the chosen route did not launch");

    let text = ravel(&sandbox, "preview-session", "triage", &[]);
    assert!(
        text.stdout
            .contains("  harness run: decider exited, exit 0, "),
        "{}",
        text.stdout
    );
    assert!(
        text.stdout
            .contains("  decision: outcome chosen, chosen name quick\n"),
        "{}",
        text.stdout
    );
}

#[test]
fn what_the_script_prints_goes_to_standard_error() {
    let sandbox = sandbox();
    sandbox.recording("claude");
    sandbox.personal_lua(&format!(
        "print(\"loaded-marker\")\n{}",
        routing("claude", "")
    ));
    for extra in [&["--json"][..], &[]] {
        let run = ravel(&sandbox, "preview-session", "impl", extra);
        assert_eq!(run.code, Some(0), "{}", run.stderr);
        assert!(!run.stdout.contains("loaded-marker"), "{}", run.stdout);
        assert!(run.stderr.contains("loaded-marker"), "{}", run.stderr);
    }
}

/// The refusal document of `run`, and its exit status.
fn refusal(run: &Run) -> (Option<i32>, Value) {
    assert!(run.stdout.is_empty(), "{}", run.stdout);
    let document = serde_json::from_str(run.stderr.lines().last().expect("refusal"))
        .unwrap_or_else(|error| panic!("{error}: {}", run.stderr));
    (run.code, document)
}

#[test]
fn each_refusal_of_start_session_is_the_refusal_of_the_preview() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    let gemini = sandbox.recording("gemini");
    let missing = sandbox.root.join("missing");
    let logged = sandbox.home.join(".config/ravel/skills/mine/logged");
    write(
        &logged.join("SKILL.md"),
        "---\ndescription: Log each delegate reply.\nhooks:\n  delegate-reply:\n    run: \
         [bin/log]\n---\nLog.\n",
    );
    write(&logged.join("bin/log"), "#!/bin/sh\nexit 0\n");
    fs::set_permissions(
        logged.join("bin/log"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    let cases: Vec<(&str, String, &str, Vec<&str>)> = vec![
        (
            "skill_not_found",
            routing("claude", "  applied = { \"antony:absent\" },\n"),
            "impl",
            vec![],
        ),
        (
            "skill_hook_unsupported",
            routing(
                "{ harness = \"gemini\", provider = \"google\", model = \"m\" }",
                "  applied = { \"mine:logged\" },\n",
            ),
            "impl",
            vec![],
        ),
        ("kind_not_routed", routing("claude", ""), "other", vec![]),
        (
            "selection_malformed",
            routing("function() return 3 end", ""),
            "impl",
            vec![],
        ),
        (
            "exit_dir_unusable",
            routing("claude", ""),
            "impl",
            vec!["--exit-dir", missing.to_str().unwrap()],
        ),
        (
            "confinement_withdrawn",
            routing("claude", ""),
            "impl",
            vec!["--confine"],
        ),
    ];
    for (code, source, kind, extra) in cases {
        sandbox.personal_lua(&source);
        let mut args = vec!["--json"];
        args.extend(&extra);
        let preview = refusal(&ravel(&sandbox, "preview-session", kind, &args));
        let start = refusal(&ravel(&sandbox, "start-session", kind, &args));
        assert_eq!(preview.1["error"]["code"], code, "{}", preview.1);
        assert_eq!(preview.0, start.0, "{code}");
        assert_eq!(preview.1, start.1, "{code}");
    }
    assert_eq!(claude.argv(), None);
    assert_eq!(gemini.argv(), None);
}

#[test]
fn inside_a_harness_run_the_preview_refuses_as_config_reentry_refused() {
    let sandbox = sandbox();
    let claude = sandbox.recording("claude");
    sandbox.personal_lua(&routing("claude", ""));
    let mut preview = sandbox.command();
    preview
        .args([
            "preview-session",
            "--kind",
            "impl",
            "--prompt",
            TASK,
            "--json",
        ])
        .env("RAVEL_CONFIG_RUN", "1");
    let (status, document) = refusal(&run(&mut preview));
    assert_eq!(status, Some(3));
    assert_eq!(document["error"]["code"], "config_reentry_refused");
    assert_eq!(document["error"]["stage"], "authority");
    assert!(
        document["error"]["message"]
            .as_str()
            .unwrap()
            .starts_with("preview-session runs inside a harness run"),
        "{document}"
    );
    assert_eq!(claude.argv(), None);
    assert!(
        !sandbox.home.join(".cache").exists(),
        "nothing was evaluated"
    );
}
