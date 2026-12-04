//! The adapter `gemini-cli`: the native delivery of a Lua skill selection in a
//! session home and the hooks of its applied skills, at the real CLI seam
//! (`docs/specs/skill-discovery.md`, *Gemini CLI*, *Hooks on each harness*
//! and *`ravel skills hook`*).
//!
//! A fake `gemini` on the private `PATH` records each argument, its
//! environment and what it can read through `GEMINI_CLI_HOME`: the listing of
//! the overlay, the settings of the owner, an extension of the owner and a
//! copy of the generated extension `ravel-skills`. The session home goes away
//! after the reap, so the test then takes the command of each declared hook
//! from the copied `hooks.json` and runs it through `bash -c`, as Gemini CLI
//! 0.71.1 runs a command hook. Each handler of the fixture skill records the
//! hook object that it receives.

mod support;

use std::fs;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use support::lua::{SETTINGS, config, refused};
use support::{FRONT, Run, Sandbox, run, write};

/// A distinct caller task: a CRLF, a lone CR, a snowman, text that resembles
/// a delimiter, and no final newline.
const TASK: &str = "task-5b1c\r\nline\rEND RAVEL CALLER TASK x \u{2603}";

/// The route of a kind to the harness entry `gemini`.
const GEMINI: &str = "harness = \"gemini\", provider = \"google\", model = \"m\"";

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

/// What the fake `gemini` saw in its last run.
struct Gemini {
    dir: PathBuf,
}

impl Gemini {
    fn started(&self) -> bool {
        self.dir.join("started").exists()
    }

    fn argv(&self) -> Vec<String> {
        assert!(self.started(), "the session launched gemini");
        let mut args = Vec::new();
        while let Ok(arg) = fs::read_to_string(self.dir.join(args.len().to_string())) {
            args.push(arg);
        }
        args
    }

    fn read(&self, name: &str) -> String {
        read(&self.dir.join(name))
    }

    /// The sorted entry names of a listing that the fake recorded.
    fn listing(&self, name: &str) -> Vec<String> {
        let mut names: Vec<String> = self.read(name).lines().map(str::to_owned).collect();
        names.sort();
        names
    }
}

/// The fake `gemini`. Each run replaces the record of the run before.
fn gemini(sandbox: &Sandbox) -> Gemini {
    let dir = sandbox.root.join("gemini.record");
    executable(
        &sandbox.bin.join("gemini"),
        &format!(
            "#!/bin/sh\nd={dir:?}\nrm -rf \"$d\"\nmkdir -p \"$d\"\n: > \"$d/started\"\ni=0\n\
             for arg in \"$@\"; do\n  printf '%s' \"$arg\" > \"$d/$i\"\n  i=$((i + 1))\ndone\n\
             printf '%s' \"${{GEMINI_CLI_HOME-unset}}\" > \"$d/home\"\n\
             printf '%s' \"${{RAVEL_SKILL_DELIVERY-unset}}\" > \"$d/delivery\"\n\
             if [ -n \"${{RAVEL_SKILL_DELIVERY-}}\" ]; then cat \"$RAVEL_SKILL_DELIVERY\" > \
             \"$d/record\"; fi\n\
             if [ -n \"${{GEMINI_CLI_HOME-}}\" ]; then\n  g=\"$GEMINI_CLI_HOME/.gemini\"\n  \
             ls -A \"$g\" > \"$d/gemini.ls\"\n  ls -A \"$g/extensions\" > \"$d/extensions.ls\"\n  \
             cat \"$g/settings.json\" > \"$d/settings\" 2>/dev/null\n  \
             cat \"$g/extensions/theirs/gemini-extension.json\" > \"$d/theirs\" 2>/dev/null\n  \
             e=\"$g/extensions/ravel-skills\"\n  cp \"$e/gemini-extension.json\" \"$d/manifest\"\n  \
             cp \"$e/GEMINI.md\" \"$d/context\"\n  cp \"$e/hooks/hooks.json\" \"$d/hooks\"\nfi\n\
             exec {FRONT:?} end-session done\n"
        ),
    );
    Gemini { dir }
}

/// `start-session --kind KIND --json --prompt TASK`, with a `RAVEL_SKILL_*`
/// value that a stale enclosing session left behind.
fn launch(sandbox: &Sandbox, kind: &str) -> Run {
    let mut launch = sandbox.command();
    launch
        .args(["start-session", "--kind", kind, "--json", "--prompt", TASK])
        .env("RAVEL_SKILL_DELIVERY", "/stale/delivery.json");
    run(&mut launch)
}

fn preview(sandbox: &Sandbox, kind: &str, json: bool) -> Run {
    let mut preview = sandbox.command();
    preview.args(["preview-session", "--kind", kind, "--prompt", TASK]);
    if json {
        preview.arg("--json");
    }
    run(&mut preview)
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

/// The `.gemini` directory of the owner: settings, a sign-in, a memory file
/// and one extension.
fn owner_gemini(sandbox: &Sandbox) -> PathBuf {
    let gemini = sandbox.home.join(".gemini");
    write(
        &gemini.join("settings.json"),
        "{\"fixture\":\"settings-41\"}",
    );
    write(&gemini.join("oauth_creds.json"), "{\"token\":\"t\"}");
    write(&gemini.join("GEMINI.md"), "Owner memory.\n");
    write(
        &gemini.join("extensions/theirs/gemini-extension.json"),
        "{\"name\":\"theirs\",\"version\":\"1\"}",
    );
    gemini
}

/// Each path under `root`, with the bytes of each file, so that a later
/// snapshot shows any change.
fn snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_owned()];
    while let Some(path) = pending.pop() {
        let metadata = fs::symlink_metadata(&path).unwrap();
        if metadata.is_dir() {
            for entry in fs::read_dir(&path).unwrap() {
                pending.push(entry.unwrap().path());
            }
            found.push((path, Vec::new()));
        } else {
            found.push((path.clone(), fs::read(&path).unwrap()));
        }
    }
    found.sort();
    found
}

/// The owner skill `antony:gem`: `inject` at `session-start` and
/// `delegate-start`, and a handler of each event of a turn. Each `run`
/// handler records the hook object that it receives in `log`, and adds the
/// context `ctx-EVENT`.
fn gem(sandbox: &Sandbox, log: &Path) -> PathBuf {
    let skill = sandbox.home.join(".config/ravel/skills/antony/gem");
    write(
        &skill.join("SKILL.md"),
        "---\ndescription: House rules for Gemini.\nhooks:\n  session-start:\n    inject: \
         text/start.md\n  delegate-start:\n    inject: text/delegate.md\n  prompt:\n    inject: \
         text/reminder.md\n  after-write:\n    run: [bin/hook, after-write]\n    timeoutMs: \
         2000\n  reply:\n    run: [bin/hook, reply]\n---\n# Gem\n\nWrite GEM-BODY-17 \
         sentences.\n",
    );
    write(
        &skill.join("text/start.md"),
        "START-TEXT-3 holds for the session.\n",
    );
    write(
        &skill.join("text/delegate.md"),
        "DELEGATE-TEXT-5 binds delegates.",
    );
    write(&skill.join("text/reminder.md"), "Remember the rules.");
    fs::create_dir_all(log).unwrap();
    executable(
        &skill.join("bin/hook"),
        &format!(
            "#!/bin/sh\ncat > {log:?}/\"$1\".json\nprintf '{{\"context\":\"ctx-%s\"}}' \"$1\"\n"
        ),
    );
    skill
}

/// Two available skills in two namespaces: a directory skill and a file skill.
fn available(sandbox: &Sandbox) {
    let skills = sandbox.home.join(".config/ravel/skills");
    write(
        &skills.join("antony/release-check/SKILL.md"),
        "---\ndescription: Check a release before it ships.\n---\nRead notes.md.\n",
    );
    write(&skills.join("tools/lint.md"), "Lint \"quoted\" files.\n");
}

/// Run `command` through `bash -c` with `payload` on standard input, in the
/// working directory of the sandbox, as Gemini CLI runs a command hook.
fn run_hook(sandbox: &Sandbox, command: &str, payload: &Value) -> (i32, String) {
    let mut child = Command::new("bash")
        .args(["-c", command])
        .env_clear()
        .env("HOME", &sandbox.home)
        .env("PATH", format!("{}:/usr/bin:/bin", sandbox.bin.display()))
        .current_dir(&sandbox.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.stderr.is_empty(), "{output:?}");
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
    )
}

/// The session homes under the temporary directory of the sandbox.
fn session_homes(sandbox: &Sandbox) -> Vec<String> {
    fs::read_dir(&sandbox.tmp)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with("ravel-gemini-home-"))
        .collect()
}

#[test]
fn a_gemini_cli_route_delivers_natively_in_a_session_home_and_runs_its_hooks() {
    let sandbox = sandbox();
    let owner = owner_gemini(&sandbox);
    let before = snapshot(&owner);
    let log = sandbox.root.join("hook.log");
    let skill = gem(&sandbox, &log);
    available(&sandbox);
    let gemini = gemini(&sandbox);
    sandbox.personal_lua(&config(
        &format!("    impl = {{ {GEMINI}, directories = {{ \"/srv\" }}, args = {{ \"--x\" }} }},"),
        "  applied = { \"antony:gem\" },\n  available = { \"antony:release-check\", \
         \"tools:lint\" },\n  bare_names = { \"antony\" },\n",
    ));
    let notice = launch(&sandbox, "impl").report();
    let record = notice["skills"]["deliveryPath"]
        .as_str()
        .unwrap()
        .to_owned();
    let published: Value = serde_json::from_str(&read(Path::new(&record))).unwrap();

    // The command line holds no delivery option: the session home carries
    // the skills. The prompt is the value of its option.
    let argv = gemini.argv();
    assert_eq!(
        argv[..4],
        ["--model", "m", "--include-directories=/srv", "--x"]
    );
    assert_eq!(argv.len(), 5, "{argv:?}");
    let prompt = argv[4]
        .strip_prefix("--prompt-interactive=")
        .expect("the prompt is the value of its option");

    // The prompt: the short preamble, which names the context file and the
    // record, and the caller block. No skill text travels in the prompt.
    assert!(prompt.starts_with("Ravel skill delivery\n\n"), "{prompt}");
    assert!(
        prompt.contains("The context file of the extension ravel-skills holds"),
        "{prompt}"
    );
    assert!(!prompt.contains("system prompt"), "{prompt}");
    assert!(
        prompt.contains(&format!(
            "The delivery record is the file {}",
            serde_json::to_string(&record).unwrap()
        )),
        "{prompt}"
    );
    assert!(!prompt.contains("GEM-BODY-17"));
    caller_block(prompt, TASK);
    assert_eq!(gemini.read("delivery"), record);
    assert_eq!(gemini.read("record"), read(Path::new(&record)));

    // GEMINI_CLI_HOME names a private session home under the temporary
    // directory. Its .gemini overlays the owner's: the settings of the owner
    // load through it, an extension of the owner stays readable, and
    // extensions also holds ravel-skills. Ravel removed it after the reap.
    let home = PathBuf::from(gemini.read("home"));
    assert_eq!(home.parent(), Some(sandbox.tmp.as_path()), "{home:?}");
    assert!(
        home.file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("ravel-gemini-home-")
    );
    assert!(
        !home.exists(),
        "Ravel removes the session home after the reap"
    );
    assert!(session_homes(&sandbox).is_empty());
    assert_eq!(gemini.read("settings"), "{\"fixture\":\"settings-41\"}");
    assert_eq!(
        gemini.listing("gemini.ls"),
        [
            "GEMINI.md",
            "extensions",
            "oauth_creds.json",
            "settings.json"
        ]
    );
    assert_eq!(gemini.listing("extensions.ls"), ["ravel-skills", "theirs"]);
    assert_eq!(
        gemini.read("theirs"),
        "{\"name\":\"theirs\",\"version\":\"1\"}"
    );
    let manifest: Value = serde_json::from_str(&gemini.read("manifest")).unwrap();
    assert_eq!(manifest["name"], "ravel-skills");

    // The context file is the whole preamble of the record, then the inject
    // text of session-start and of delegate-start.
    let context = gemini.read("context");
    let instructions = published["instructions"].as_str().unwrap();
    assert!(context.starts_with(instructions), "{context}");
    let rest = &context[instructions.len()..];
    assert_eq!(
        rest,
        "\n\nThe applied skill \"antony:gem\" injects this text at session-start, up to the line \
         \"End of injected text 1.\"\n\nSTART-TEXT-3 holds for the session.\n\nEnd of injected \
         text 1.\n\nThe applied skill \"antony:gem\" injects this text at delegate-start, up to \
         the line \"End of injected text 2.\"\n\nDELEGATE-TEXT-5 binds delegates.\n\nEnd of \
         injected text 2."
    );
    assert!(context.contains("Write GEM-BODY-17 sentences."));
    assert!(context.contains("Check a release before it ships."));
    assert!(context.contains("- \"gem\" names \"antony:gem\"."));
    assert!(
        !context.contains("Remember the rules."),
        "the prompt inject runs as a hook"
    );

    // One hook for each event of a turn with a handler, and none for the
    // start events. Each runs `ravel skills hook` by the canonical path of
    // the running ravel, with a timeout in milliseconds.
    let hooks: Value = serde_json::from_str(&gemini.read("hooks")).unwrap();
    let events = hooks["hooks"].as_object().unwrap();
    let mut natives: Vec<&str> = events.keys().map(String::as_str).collect();
    natives.sort_unstable();
    assert_eq!(natives, ["AfterAgent", "AfterTool", "BeforeAgent"]);
    let ravel = fs::canonicalize(FRONT).unwrap();
    let declared = |native: &str| -> (Option<String>, String, u64, String) {
        let group = &events[native][0];
        let hook = &group["hooks"][0];
        assert_eq!(hook["type"], "command");
        (
            group["matcher"].as_str().map(str::to_owned),
            hook["command"].as_str().unwrap().to_owned(),
            hook["timeout"].as_u64().unwrap(),
            hook["name"].as_str().unwrap().to_owned(),
        )
    };
    for (native, event, matcher, timeout) in [
        ("BeforeAgent", "prompt", None, 5_000),
        (
            "AfterTool",
            "after-write",
            Some("write_file|replace"),
            7_000,
        ),
        ("AfterAgent", "reply", None, 15_000),
    ] {
        let (found_matcher, command, found_timeout, name) = declared(native);
        assert_eq!(found_matcher.as_deref(), matcher, "{native}");
        assert_eq!(found_timeout, timeout, "{native}");
        assert_eq!(name, format!("ravel-skills:{event}"));
        let words = format!(
            "{} skills hook --delivery {record} --adapter gemini-cli --event {event}",
            ravel.display()
        );
        if words
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || " _./:@+-".contains(character))
        {
            assert_eq!(command, words, "{native}");
        }
    }

    // The declared commands run: each status is 0, a context event adds its
    // context in the native output, a reply adds nothing, and each handler
    // received the hook object of the form.
    let cwd = sandbox.cwd.to_str().unwrap().to_owned();
    let base = json!({"session_id": "s1", "transcript_path": "/t.json", "cwd": cwd,
                      "timestamp": "2026-11-28T00:00:00Z"});
    let with = |native: &str, extra: Value| -> Value {
        let mut payload = base.clone();
        payload["hook_event_name"] = json!(native);
        for (name, value) in extra.as_object().unwrap() {
            payload[name] = value.clone();
        }
        payload
    };
    let (status, out) = run_hook(
        &sandbox,
        &declared("BeforeAgent").1,
        &with("BeforeAgent", json!({"prompt": "hi"})),
    );
    assert_eq!(status, 0);
    assert_eq!(
        serde_json::from_str::<Value>(&out).unwrap(),
        json!({"hookSpecificOutput": {"hookEventName": "BeforeAgent",
                                      "additionalContext": "Remember the rules."}})
    );
    let (status, out) = run_hook(
        &sandbox,
        &declared("AfterTool").1,
        &with(
            "AfterTool",
            json!({"tool_name": "write_file",
                   "tool_input": {"file_path": "notes.md", "content": "x"},
                   "tool_response": {"llmContent": "ok"}}),
        ),
    );
    assert_eq!(status, 0);
    assert_eq!(
        serde_json::from_str::<Value>(&out).unwrap(),
        json!({"hookSpecificOutput": {"hookEventName": "AfterTool",
                                      "additionalContext": "ctx-after-write"}})
    );
    let (status, out) = run_hook(
        &sandbox,
        &declared("AfterAgent").1,
        &with(
            "AfterAgent",
            json!({"prompt": "hi", "prompt_response": "Done.", "stop_hook_active": false}),
        ),
    );
    assert_eq!((status, out.as_str()), (0, ""));
    let object = |event: &str| -> Value {
        serde_json::from_str(&read(&log.join(format!("{event}.json")))).unwrap()
    };
    let skill_directory = published["applied"][0]["directory"].clone();
    assert_eq!(
        object("after-write"),
        json!({
            "schemaVersion": 1, "event": "after-write", "skill": "antony:gem",
            "skillDirectory": skill_directory, "harness": "gemini-cli", "sessionId": "s1",
            "delegateId": null, "source": null, "cwd": cwd,
            "paths": [format!("{cwd}/notes.md")], "questions": null, "reply": null, "texts": null,
            "afterBlock": null, "model": null,
        })
    );
    assert_eq!(object("reply")["reply"], "Done.");

    // The notice names the channel, the hooks and the gaps, and no prompt
    // body, skill body or hook context.
    assert_eq!(notice["skills"]["channel"], "gemini-cli");
    assert_eq!(notice["skills"]["hooks"].as_array().unwrap().len(), 3);
    assert_eq!(notice["skills"]["hooks"][1]["native"], "AfterTool");
    let codes = notice["skills"]["limitations"].as_array().unwrap();
    for code in [
        "hooks_turned_off",
        "after_write_shell",
        "extension_not_loaded",
        "extension_context_omitted",
        "agents_skills_unloaded",
        "session_home_replaced_file",
        "hook_context_data",
        "inject_every_agent",
        "resume_outside_ravel",
    ] {
        assert!(codes.contains(&json!(code)), "{code} in {codes:?}");
    }
    let shown = notice["selection"]["args"].as_array().unwrap();
    assert_eq!(shown.last().unwrap(), "--prompt-interactive=<prompt>");
    let whole = notice.to_string();
    for secret in [
        "GEM-BODY-17",
        "task-5b1c",
        "START-TEXT-3",
        "Remember the rules",
        "ctx-",
        "Obligations",
    ] {
        assert!(!whole.contains(secret), "{secret} in the notice");
    }

    // The owner's .gemini kept every byte, and the launch wrote nothing else
    // into the home of the owner outside Ravel's configuration and cache.
    assert_eq!(snapshot(&owner), before);
    let mut names: Vec<String> = fs::read_dir(&sandbox.home)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, [".cache", ".config", ".gemini"]);
    assert!(skill.join("SKILL.md").exists());

    // The preview names the native mode, the session home in place of its
    // path, the generated files, each hook and full skill support, and the
    // gaps. It creates no session home and launches nothing.
    fs::remove_dir_all(&gemini.dir).unwrap();
    let report = preview(&sandbox, "impl", true);
    assert_eq!(report.code, Some(0), "{}", report.stderr);
    let report: Value = serde_json::from_str(&report.stdout).unwrap();
    assert!(!gemini.started());
    assert!(session_homes(&sandbox).is_empty());
    assert_eq!(report["delivery"]["mode"], "gemini-cli");
    assert_eq!(report["delivery"]["recordPath"], record.as_str());
    assert_eq!(
        report["delivery"]["parts"][0]["channel"],
        "extension context file"
    );
    assert!(
        report["environment"]["set"]
            .as_array()
            .unwrap()
            .contains(&json!({"name": "GEMINI_CLI_HOME", "value": "<session home>"})),
        "{}",
        report["environment"]
    );
    let files: Vec<&str> = report["delivery"]["generatedFiles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].as_str().unwrap())
        .collect();
    assert_eq!(
        files,
        [
            "<session home>/.gemini/extensions/ravel-skills/gemini-extension.json",
            "<session home>/.gemini/extensions/ravel-skills/GEMINI.md",
            "<session home>/.gemini/extensions/ravel-skills/hooks/hooks.json",
        ]
    );
    assert_eq!(report["delivery"]["hooks"].as_array().unwrap().len(), 3);
    assert_eq!(report["delivery"]["fullSkillSupport"]["given"], true);
    let gaps: Vec<&str> = report["limitations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|gap| gap["code"].as_str().unwrap())
        .collect();
    for code in [
        "extension_context_omitted",
        "hooks_turned_off",
        "agents_skills_unloaded",
    ] {
        assert!(gaps.contains(&code), "{code} in {gaps:?}");
    }
    assert!(!report.to_string().contains("GEM-BODY-17"));
    let text = preview(&sandbox, "impl", false);
    assert_eq!(text.code, Some(0), "{}", text.stderr);
    for line in [
        "  mode: native, through the channels of Gemini CLI\n",
        "  applied skills, through the extension context file: antony:gem\n",
        "  hook: after-write as the native event AfterTool with the matcher write_file|replace, for antony:gem\n",
        "  full skill support: yes, because the adapter gemini-cli carries every handler",
        "  gap extension_context_omitted: ",
        "  gap agents_skills_unloaded: ",
        "<session home>",
    ] {
        assert!(text.stdout.contains(line), "{line} in {}", text.stdout);
    }
}

#[test]
fn a_session_that_applies_the_writing_rules_refuses_and_names_claude_code_or_codex() {
    let sandbox = sandbox();
    let gemini = gemini(&sandbox);
    // A fixture of the converted writing rules: a `run` handler on each of
    // the six events.
    let skill = sandbox.home.join(".config/ravel/skills/antony/rules");
    write(
        &skill.join("SKILL.md"),
        "---\ndescription: House writing rules.\nhooks:\n  session-start:\n    run: [bin/hook, \
         session-start]\n  delegate-start:\n    run: [bin/hook, delegate-start]\n  prompt:\n    \
         run: [bin/hook, prompt]\n  after-write:\n    run: [bin/hook, after-write]\n  reply:\n    \
         run: [bin/hook, reply]\n  delegate-reply:\n    run: [bin/hook, delegate-reply]\n---\n\
         Rules.\n",
    );
    executable(&skill.join("bin/hook"), "#!/bin/sh\nexit 0\n");
    sandbox.personal_lua(&config(
        &format!("    impl = {{ {GEMINI} }},"),
        "  applied = { \"antony:rules\" },\n",
    ));
    for refusal in [launch(&sandbox, "impl"), preview(&sandbox, "impl", true)] {
        let error = refused(&refusal, "skill_hook_unsupported");
        let message = error["message"].as_str().unwrap();
        assert!(
            message.contains("antony:rules")
                && message.contains("session-start")
                && message.contains("run bin/hook session-start")
                && message.contains("gemini-cli"),
            "{error}"
        );
        let remedy = error["remedy"].as_str().unwrap();
        assert!(
            remedy.contains("Claude Code") && remedy.contains("Codex"),
            "{error}"
        );
        assert!(!remedy.contains("available"), "{error}");
    }
    assert!(!gemini.started());
    assert!(session_homes(&sandbox).is_empty());
}

#[test]
fn the_session_home_follows_the_home_of_gemini_cli_and_refuses_a_conflicting_extension() {
    let sandbox = sandbox();
    available(&sandbox);
    let gemini = gemini(&sandbox);
    sandbox.personal_lua(&config(
        &format!(
            "    impl = {{ {GEMINI}, available = {{ \"tools:lint\" }} }},\n    empty = {{ \
             {GEMINI} }},"
        ),
        "",
    ));

    // No .gemini: the session home holds the extension alone, and the agent
    // reads the catalogue from its context file.
    launch(&sandbox, "impl").report();
    assert_eq!(gemini.listing("gemini.ls"), ["extensions"]);
    assert_eq!(gemini.listing("extensions.ls"), ["ravel-skills"]);
    assert!(gemini.read("context").contains("Lint \"quoted\" files."));

    // An inherited GEMINI_CLI_HOME names the home of the owner's Gemini CLI,
    // so the overlay links that .gemini, and the harness receives the
    // session home in its place.
    let other = sandbox.root.join("other-home");
    write(
        &other.join(".gemini/settings.json"),
        "{\"fixture\":\"other-7\"}",
    );
    let mut inherited = sandbox.command();
    inherited
        .args(["start-session", "--kind", "impl", "--json", "--prompt", "t"])
        .env("GEMINI_CLI_HOME", &other);
    run(&mut inherited).report();
    assert_eq!(gemini.read("settings"), "{\"fixture\":\"other-7\"}");
    assert_ne!(PathBuf::from(gemini.read("home")), other);
    assert!(!sandbox.home.join(".gemini").exists());

    // An extension of the owner named ravel-skills refuses in the launch and
    // in the preview, before any launch.
    fs::create_dir_all(sandbox.home.join(".gemini/extensions/ravel-skills")).unwrap();
    fs::remove_dir_all(&gemini.dir).unwrap();
    for refusal in [launch(&sandbox, "impl"), preview(&sandbox, "impl", true)] {
        let error = refused(&refusal, "skill_delivery_unavailable");
        assert!(
            error["message"].as_str().unwrap().contains("ravel-skills"),
            "{error}"
        );
    }
    assert!(!gemini.started());
    assert!(session_homes(&sandbox).is_empty());

    // An empty selection needs no session home, so the conflict does not
    // stop it, and the harness keeps the home that Ravel inherited.
    let empty = launch(&sandbox, "empty").report();
    assert_eq!(empty["skills"], Value::Null);
    assert_eq!(gemini.read("home"), "unset");
    assert_eq!(
        gemini.argv(),
        ["--model", "m", &format!("--prompt-interactive={TASK}")]
    );

    // The control: without the conflicting entry, the selection launches.
    fs::remove_dir_all(sandbox.home.join(".gemini/extensions/ravel-skills")).unwrap();
    launch(&sandbox, "impl").report();
    assert_eq!(gemini.listing("extensions.ls"), ["ravel-skills"]);
}
