//! The adapter `claude-code`: the native delivery of a Lua skill selection and
//! the hooks of its applied skills, at the real CLI seam
//! (`docs/specs/skill-discovery.md`, *Claude Code*, *Hooks on each harness*
//! and *`ravel skills hook`*).
//!
//! A fake `claude` on the private `PATH` records each argument, the two skill
//! variables of its environment and the system file that it can read. Then
//! it runs `ravel skills hook` with a recorded native payload of each event,
//! as the declarations in `--settings` say, and records each output. Each
//! handler of the fixture skills records the hook object that it receives.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use support::lua::{SETTINGS, command, config};
use support::{FRONT, Run, Sandbox, run, write};

/// A distinct caller task: a CRLF, a lone CR, a snowman, text that resembles
/// a delimiter, and no final newline.
const TASK: &str = "task-7f3a\r\nline\rEND RAVEL CALLER TASK x \u{2603}";

/// The six events of the form, in the order of the spec.
const EVENTS: [&str; 6] = [
    "session-start",
    "delegate-start",
    "prompt",
    "after-write",
    "reply",
    "delegate-reply",
];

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

/// What the fake `claude` saw.
struct Claude {
    dir: PathBuf,
}

impl Claude {
    fn argv(&self) -> Option<Vec<String>> {
        if !self.dir.join("started").exists() {
            return None;
        }
        let mut args = Vec::new();
        while let Ok(arg) = fs::read_to_string(self.dir.join(args.len().to_string())) {
            args.push(arg);
        }
        Some(args)
    }

    fn read(&self, name: &str) -> String {
        read(&self.dir.join(name))
    }

    /// The native payload that the fake gives `ravel skills hook` for `event`.
    fn payload(&self, event: &str, payload: &Value) {
        write(
            &self.dir.join(format!("payloads/{event}.json")),
            &payload.to_string(),
        );
    }
}

/// The fake `claude`. It records each argument to a numbered file, and the
/// system file after `--append-system-prompt-file`. For each payload, it runs
/// the hook command of the delivery, as Claude Code runs a declared hook.
fn claude(sandbox: &Sandbox) -> Claude {
    let dir = sandbox.tmp.join("claude.record");
    fs::create_dir_all(dir.join("payloads")).unwrap();
    executable(
        &sandbox.bin.join("claude"),
        &format!(
            "#!/bin/sh\nd={dir:?}\nrm -f \"$d\"/[0-9]*\n: > \"$d/started\"\ni=0\nprev=\nfor arg in \"$@\"; do\n  \
             printf '%s' \"$arg\" > \"$d/$i\"\n  if [ \"$prev\" = --append-system-prompt-file ]; \
             then cat \"$arg\" > \"$d/system\"; fi\n  prev=$arg\n  i=$((i + 1))\ndone\n\
             printf '%s' \"${{RAVEL_SKILL_DELIVERY-unset}}\" > \"$d/delivery\"\n\
             printf '%s' \"${{RAVEL_SKILL_DIRECTORIES-unset}}\" > \"$d/directories\"\n\
             for payload in \"$d\"/payloads/*.json; do\n  [ -f \"$payload\" ] || continue\n  \
             event=$(basename \"$payload\" .json)\n  {FRONT:?} skills hook --delivery \
             \"$RAVEL_SKILL_DELIVERY\" --adapter claude-code --event \"$event\" < \"$payload\" > \
             \"$d/out-$event\"\n  printf '%s' \"$?\" > \"$d/status-$event\"\ndone\n\
             exec {FRONT:?} end-session done\n"
        ),
    );
    Claude { dir }
}

/// `start-session --kind KIND --json --prompt TASK`, with `RAVEL_SKILL_*`
/// values that a stale enclosing session left behind.
fn launch(sandbox: &Sandbox, kind: &str) -> Run {
    let mut launch = sandbox.command();
    launch
        .args(["start-session", "--kind", kind, "--json", "--prompt", TASK])
        .env("RAVEL_SKILL_DELIVERY", "/stale/delivery.json")
        .env("RAVEL_SKILL_DIRECTORIES", "/stale/directories.json");
    run(&mut launch)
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

/// The owner skill `antony:rules`, a fixture of the converted writing rules:
/// a handler on each of the six events. Each `run` handler records the hook
/// object that it receives in `log`, and adds the context `ctx-EVENT`.
fn rules(sandbox: &Sandbox, log: &Path) -> PathBuf {
    let skill = sandbox.home.join(".config/ravel/skills/antony/rules");
    write(
        &skill.join("SKILL.md"),
        "---\ndescription: House writing rules.\nhooks:\n  session-start:\n    run: [bin/hook, \
         session-start]\n  delegate-start:\n    run: [bin/hook, delegate-start]\n  prompt:\n    \
         inject: rules/reminder.md\n  after-write:\n    run: [bin/hook, after-write]\n    \
         timeoutMs: 2000\n  reply:\n    run: [bin/hook, reply]\n  delegate-reply:\n    run: \
         [bin/hook, delegate-reply]\n---\n# Rules\n\nWrite RULES-BODY-91 sentences.\n",
    );
    write(&skill.join("rules/reminder.md"), "Remember the rules.");
    fs::create_dir_all(log).unwrap();
    executable(
        &skill.join("bin/hook"),
        &format!(
            "#!/bin/sh\ncat > {log:?}/\"$1\".json\npwd > {log:?}/\"$1\".cwd\n\
             printf '{{\"context\":\"ctx-%s\"}}' \"$1\"\n"
        ),
    );
    skill
}

/// Two available skills in two namespaces: a directory skill and a file skill.
fn available(sandbox: &Sandbox) {
    let skills = sandbox.home.join(".config/ravel/skills");
    write(
        &skills.join("antony/release-check/SKILL.md"),
        "---\ndescription: Check a release before it ships.\nharnesses: [claude-code]\n---\n\
         Read notes.md.\n",
    );
    write(&skills.join("tools/lint.md"), "Lint \"quoted\" files.\n");
}

#[test]
fn a_claude_code_route_delivers_natively_and_runs_the_hooks_of_its_applied_skills() {
    let sandbox = sandbox();
    let log = sandbox.tmp.join("hook.log");
    let skill = rules(&sandbox, &log);
    available(&sandbox);
    let claude = claude(&sandbox);
    let cwd = sandbox.cwd.to_str().unwrap().to_owned();
    for (event, payload) in [
        (
            "session-start",
            json!({"session_id": "s1", "cwd": cwd, "source": "fork", "model": "opus"}),
        ),
        (
            "delegate-start",
            json!({"session_id": "s1", "agent_id": "a1", "agent_type": "general", "cwd": cwd}),
        ),
        (
            "prompt",
            json!({"session_id": "s1", "cwd": cwd, "prompt": "hi"}),
        ),
        (
            "after-write",
            json!({"cwd": cwd, "tool_name": "Write",
                   "tool_input": {"file_path": "notes.md", "content": "x"}}),
        ),
        (
            "reply",
            json!({"cwd": cwd, "last_assistant_message": "Done."}),
        ),
        (
            "delegate-reply",
            json!({"cwd": cwd, "agent_id": "a1", "last_assistant_message": "Sub done."}),
        ),
    ] {
        claude.payload(event, &payload);
    }
    sandbox.personal_lua(&config(
        "    impl = { claude, directories = { \"/srv\" }, args = { \"--x\" } },",
        "  applied = { \"antony:rules\" },\n  available = { \"antony:release-check\", \
         \"tools:lint\" },\n  bare_names = { \"antony\" },\n",
    ));
    let notice = launch(&sandbox, "impl").report();
    let record = notice["skills"]["deliveryPath"]
        .as_str()
        .unwrap()
        .to_owned();
    let directory = Path::new(&record).parent().unwrap().to_owned();
    let published: Value = serde_json::from_str(&read(Path::new(&record))).unwrap();

    // The command line: the delivery options after the directory options and
    // before the route's own arguments, then the prompt.
    let argv = claude.argv().expect("the session launched claude");
    let system = format!("{}/claude-code/system.md", directory.display());
    let plugins = format!("{}/claude-code/plugins", directory.display());
    assert_eq!(
        argv[..8],
        [
            "--model",
            "m",
            "--add-dir",
            "/srv",
            "--append-system-prompt-file",
            &system,
            "--plugin-dir",
            &plugins
        ]
    );
    assert_eq!(argv[8], "--settings");
    assert_eq!(argv[10..12], ["--x", "--"]);
    assert_eq!(argv.len(), 13, "{argv:?}");

    // The prompt: the short preamble, which names the record, and the caller
    // block. No skill body travels in the prompt.
    let prompt = &argv[12];
    assert!(prompt.starts_with("Ravel skill delivery\n\n"), "{prompt}");
    assert!(
        prompt.contains(&format!(
            "The delivery record is the file {}",
            serde_json::to_string(&record).unwrap()
        )),
        "{prompt}"
    );
    assert!(!prompt.contains("RULES-BODY-91"));
    caller_block(prompt, TASK);
    assert_eq!(claude.read("delivery"), record);
    assert_eq!(claude.read("directories"), "unset");

    // The system file, which the harness read: the applied body, the
    // bare-name map and the obligations, with an instruction in place of the
    // catalogue. It names no path of the record.
    let system_text = claude.read("system");
    assert!(system_text.contains("Write RULES-BODY-91 sentences."));
    assert!(system_text.contains("- \"rules\" names \"antony:rules\"."));
    assert!(system_text.contains("Obligations:\n1. Follow each applied skill"));
    assert!(system_text.contains(
        "When the native skill listing shows a delivered skill without its description, read \
         that catalogue before you choose a skill."
    ));
    assert!(!system_text.contains("Check a release before it ships."));
    assert!(!system_text.contains(&record));
    assert!(
        published["instructions"]
            .as_str()
            .unwrap()
            .contains("Check a release before it ships."),
        "the record keeps the whole catalogue"
    );

    // One session plugin for each namespace of an available skill, named by
    // the namespace. Each native skill holds only its name, its description
    // and the pointer to its skill file.
    let plugins = Path::new(&plugins);
    let mut namespaces: Vec<String> = fs::read_dir(plugins)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    namespaces.sort();
    assert_eq!(namespaces, ["antony", "tools"]);
    for namespace in &namespaces {
        let manifest: Value = serde_json::from_str(&read(
            &plugins.join(namespace).join(".claude-plugin/plugin.json"),
        ))
        .unwrap();
        assert_eq!(manifest["name"], namespace.as_str());
    }
    let release = &published["available"][0];
    assert_eq!(release["id"], "antony:release-check");
    assert_eq!(
        read(&plugins.join("antony/skills/release-check/SKILL.md")),
        format!(
            "---\nname: release-check\ndescription: \"Check a release before it ships.\"\n---\n\n\
             This native skill stands for the skill \"antony:release-check\", which Ravel \
             delivered for this session. Each path below is a JSON string literal.\n\n\
             Read the skill file {} before the work that the skill governs.\n\
             Read its supporting files relative to its directory {}.\n",
            release["file"], release["directory"]
        )
    );
    let lint = read(&plugins.join("tools/skills/lint/SKILL.md"));
    assert!(
        lint.starts_with("---\nname: lint\ndescription: \"Lint \\\"quoted\\\" files.\"\n---\n")
    );
    assert!(lint.ends_with("The skill is one file, so it has no supporting files.\n"));
    let antony_skills: Vec<String> = fs::read_dir(plugins.join("antony/skills"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(
        antony_skills,
        ["release-check"],
        "an applied skill is no plugin skill"
    );

    // The settings: one command hook for each event with a handler, and
    // Ravel's own SubagentStart hook. Each runs `ravel skills hook` with no
    // shell, by the canonical path of the running ravel.
    let settings: Value = serde_json::from_str(&argv[9]).unwrap();
    let ravel = fs::canonicalize(FRONT).unwrap();
    let mut natives: Vec<&str> = settings["hooks"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    natives.sort_unstable();
    assert_eq!(
        natives,
        [
            "PostToolUse",
            "SessionStart",
            "Stop",
            "SubagentStart",
            "SubagentStop",
            "UserPromptSubmit"
        ]
    );
    for (event, native, timeout) in [
        ("session-start", "SessionStart", 15),
        ("delegate-start", "SubagentStart", 15),
        ("prompt", "UserPromptSubmit", 5),
        ("after-write", "PostToolUse", 7),
        ("reply", "Stop", 15),
        ("delegate-reply", "SubagentStop", 15),
    ] {
        let groups = settings["hooks"][native].as_array().unwrap();
        assert_eq!(groups.len(), 1, "{native}");
        assert_eq!(
            groups[0]["hooks"],
            json!([{
                "type": "command",
                "command": ravel,
                "args": ["skills", "hook", "--delivery", record, "--adapter", "claude-code",
                         "--event", event],
                "timeout": timeout,
            }]),
            "{native}"
        );
        let matcher = (native == "PostToolUse").then_some("Write|Edit|NotebookEdit");
        assert_eq!(groups[0]["matcher"].as_str(), matcher, "{native}");
    }

    // The hooks ran through the delivery: each status is 0, each context
    // event adds its context in the native output, and each handler received
    // the hook object of the form.
    for event in EVENTS {
        assert_eq!(claude.read(&format!("status-{event}")), "0", "{event}");
    }
    let context = |event: &str| -> Value {
        let out = claude.read(&format!("out-{event}"));
        if out.is_empty() {
            return Value::Null;
        }
        let output: Value = serde_json::from_str(&out).unwrap();
        output["hookSpecificOutput"].clone()
    };
    assert_eq!(
        context("session-start"),
        json!({"hookEventName": "SessionStart", "additionalContext": "ctx-session-start"})
    );
    // The delegate preamble, which names the record, comes before the
    // context of the handler. It is not the short preamble of the prompt,
    // which says that the system prompt holds the skills.
    let delegate = context("delegate-start");
    assert_eq!(delegate["hookEventName"], "SubagentStart");
    let delegate = delegate["additionalContext"].as_str().unwrap();
    let (preamble, handler) = delegate.split_once("\n\nctx-").unwrap();
    assert_eq!(handler, "delegate-start");
    assert!(
        preamble.starts_with("Ravel skill delivery for a delegate\n\n"),
        "{preamble}"
    );
    assert!(preamble.contains(&serde_json::to_string(&record).unwrap()));
    let short = &prompt[..prompt.find("\n\nCaller task\n").unwrap()];
    assert_ne!(preamble, short);
    assert_eq!(
        context("prompt"),
        json!({"hookEventName": "UserPromptSubmit", "additionalContext": "Remember the rules."})
    );
    assert_eq!(
        context("after-write"),
        json!({"hookEventName": "PostToolUse", "additionalContext": "ctx-after-write"})
    );
    assert_eq!(context("reply"), Value::Null);
    assert_eq!(context("delegate-reply"), Value::Null);

    let object = |event: &str| -> Value {
        serde_json::from_str(&read(&log.join(format!("{event}.json")))).unwrap()
    };
    let skill_directory = published["applied"][0]["directory"].clone();
    assert!(
        skill_directory.as_str().unwrap().ends_with("/tree/rules"),
        "{skill_directory}"
    );
    assert_eq!(
        object("session-start"),
        json!({
            "schemaVersion": 1, "event": "session-start", "skill": "antony:rules",
            "skillDirectory": skill_directory, "harness": "claude-code", "sessionId": "s1",
            "delegateId": null, "source": "resume", "cwd": cwd, "paths": [], "questions": null, "reply": null, "texts": null,
            "afterBlock": null,
            "model": "opus",
        })
    );
    assert_eq!(read(&log.join("session-start.cwd")).trim_end(), cwd);
    assert_eq!(object("delegate-start")["delegateId"], "a1");
    assert_eq!(
        object("after-write")["paths"],
        json!([format!("{cwd}/notes.md")])
    );
    assert_eq!(object("reply")["reply"], "Done.");
    assert_eq!(object("delegate-reply")["reply"], "Sub done.");
    assert_eq!(object("delegate-reply")["delegateId"], "a1");
    assert!(
        !log.join("prompt.json").exists(),
        "an inject handler runs nothing"
    );

    // The notice names the channel, the hooks and the gaps, and no prompt
    // body, skill body or hook context.
    assert_eq!(notice["skills"]["channel"], "claude-code");
    assert_eq!(notice["skills"]["hooks"][0]["native"], "SessionStart");
    assert_eq!(notice["skills"]["hooks"].as_array().unwrap().len(), 6);
    let codes = notice["skills"]["limitations"].as_array().unwrap();
    for code in [
        "after_write_shell",
        "native_plugin_hooks_twice",
        "workspace_trust_hooks",
    ] {
        assert!(codes.contains(&json!(code)), "{code} in {codes:?}");
    }
    let shown = notice["selection"]["args"].as_array().unwrap();
    assert_eq!(shown.last().unwrap(), "<prompt>");
    let whole = notice.to_string();
    for secret in ["RULES-BODY-91", "task-7f3a", "Remember the rules", "ctx-"] {
        assert!(!whole.contains(secret), "{secret} in the notice");
    }

    // The launch wrote nothing into the home of the owner outside Ravel's
    // configuration and cache: no Claude Code configuration appeared.
    let mut home: Vec<String> = fs::read_dir(&sandbox.home)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    home.sort();
    assert_eq!(home, [".cache", ".config"]);
    assert!(skill.join("SKILL.md").exists());

    // The preview names the native mode, each hook with its native event and
    // full skill support, with its condition.
    let mut preview = sandbox.command();
    preview.args([
        "preview-session",
        "--kind",
        "impl",
        "--json",
        "--prompt",
        TASK,
    ]);
    let preview = run(&mut preview);
    assert_eq!(preview.code, Some(0), "{}", preview.stderr);
    let preview: Value = serde_json::from_str(&preview.stdout).unwrap();
    assert_eq!(preview["delivery"]["mode"], "claude-code");
    assert_eq!(preview["delivery"]["recordPath"], record.as_str());
    assert_eq!(preview["delivery"]["hooks"].as_array().unwrap().len(), 6);
    assert_eq!(preview["delivery"]["fullSkillSupport"]["given"], true);
    assert!(
        preview["delivery"]["fullSkillSupport"]["condition"]
            .as_str()
            .unwrap()
            .contains("workspace trust dialog")
    );
}

#[test]
fn one_selection_gives_one_record_on_every_route_and_an_empty_one_adds_no_option() {
    let sandbox = sandbox();
    available(&sandbox);
    let claude = claude(&sandbox);
    let agent = sandbox.recording("prompt-agent");
    let fields = "available = { \"antony:release-check\" }";
    sandbox.personal_lua(&config(
        &format!(
            "    native = {{ claude, {fields} }},\n    prompt = {{ {}, {fields} }},\n    \
             empty = claude,",
            command("prompt-agent", "{ ravel.prompt }")
        ),
        "",
    ));
    let native = launch(&sandbox, "native").report();
    // No applied skill declares delegate-start, and the settings still hold
    // Ravel's own SubagentStart hook, which gives each delegate the short
    // preamble.
    let argv = claude.argv().unwrap();
    let at = argv.iter().position(|arg| arg == "--settings").unwrap();
    let settings: Value = serde_json::from_str(&argv[at + 1]).unwrap();
    let natives: Vec<&String> = settings["hooks"].as_object().unwrap().keys().collect();
    assert_eq!(natives, ["SubagentStart"]);
    assert_eq!(
        settings["hooks"]["SubagentStart"][0]["hooks"][0]["args"][7],
        "delegate-start"
    );
    let prompt = launch(&sandbox, "prompt").report();
    assert_eq!(
        native["skills"]["deliveryPath"],
        prompt["skills"]["deliveryPath"]
    );
    assert_eq!(prompt["skills"]["channel"], "prompt");
    // The command route receives the whole preamble with the catalogue.
    let prepared = &agent.argv().unwrap()[0];
    assert!(
        prepared.contains("Check a release before it ships."),
        "{prepared}"
    );

    // An empty selection: no option, no record and the original prompt.
    let empty = launch(&sandbox, "empty").report();
    assert_eq!(empty["skills"], Value::Null);
    assert_eq!(claude.argv().unwrap(), ["--model", "m", "--", TASK]);
    assert_eq!(claude.read("delivery"), "unset");
}

/// `ravel skills hook` with `payload` on standard input, for the record at
/// `record`.
fn hook(sandbox: &Sandbox, args: &[&str], payload: &str) -> Run {
    let mut hook = sandbox.command();
    hook.args(["skills", "hook"]).args(args);
    let input = sandbox.tmp.join("payload.json");
    write(&input, payload);
    hook.stdin(fs::File::open(&input).unwrap());
    run(&mut hook)
}

fn context(run: &Run) -> Option<String> {
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    if run.stdout.is_empty() {
        return None;
    }
    let output: Value = serde_json::from_str(&run.stdout).unwrap();
    Some(
        output["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap()
            .to_owned(),
    )
}

#[test]
fn the_hook_command_joins_contexts_in_applied_order_and_never_blocks() {
    let sandbox = sandbox();
    let skills = sandbox.home.join(".config/ravel/skills/order");
    let log = sandbox.tmp.join("order.log");
    fs::create_dir_all(&log).unwrap();
    // Each skill has one session-start handler. `say` adds its argument as
    // context and records its hook object. `fail` exits 1, `slow` passes
    // its timeout and `noisy` writes something other than one object.
    for (name, handler) in [
        ("a-one", "run: [bin/say, one]"),
        ("b-fail", "run: [bin/fail]"),
        ("c-slow", "run: [bin/slow]\n    timeoutMs: 1000"),
        ("d-noisy", "run: [bin/noisy]"),
        ("e-inject", "inject: text.md"),
        ("f-two", "run: [bin/say, two]"),
    ] {
        let skill = skills.join(name);
        write(
            &skill.join("SKILL.md"),
            &format!(
                "---\ndescription: {name}.\nhooks:\n  session-start:\n    {handler}\n  reply:\n    \
                 run: [bin/say, reply]\n---\nBody.\n"
            ),
        );
        executable(
            &skill.join("bin/say"),
            &format!(
                "#!/bin/sh\ncat > {log:?}/\"$1\".json\nprintf '{{\"context\":\"%s\"}}\\n' \"$1\"\n"
            ),
        );
        executable(
            &skill.join("bin/fail"),
            "#!/bin/sh\necho '{\"context\":\"x\"}'\nexit 1\n",
        );
        executable(
            &skill.join("bin/slow"),
            "#!/bin/sh\nsleep 30\necho '{\"context\":\"late\"}'\n",
        );
        executable(
            &skill.join("bin/noisy"),
            "#!/bin/sh\necho '{\"context\":\"x\",\"more\":1}'\n",
        );
        write(&skill.join("text.md"), "injected");
    }
    let _claude = claude(&sandbox);
    sandbox.personal_lua(&config(
        "    impl = claude,",
        "  applied = { \"order:a-one\", \"order:b-fail\", \"order:c-slow\", \"order:d-noisy\", \
         \"order:e-inject\", \"order:f-two\" },\n",
    ));
    let notice = launch(&sandbox, "impl").report();
    let record = notice["skills"]["deliveryPath"]
        .as_str()
        .unwrap()
        .to_owned();
    let args = |event: &'static str| -> Vec<String> {
        [
            "--delivery",
            &record,
            "--adapter",
            "claude-code",
            "--event",
            event,
        ]
        .map(str::to_owned)
        .to_vec()
    };
    let call = |event: &'static str, payload: &str| -> Run {
        let args = args(event);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        hook(&sandbox, &args, payload)
    };

    // The contexts join in the order of applied, with one blank line. The
    // failing, slow and noisy handlers add nothing.
    let started = std::time::Instant::now();
    let joined = call("session-start", "{\"source\": \"clear\"}");
    assert_eq!(context(&joined).as_deref(), Some("one\n\ninjected\n\ntwo"));
    assert!(
        started.elapsed().as_secs() < 10,
        "the slow handler was stopped"
    );
    let object: Value = serde_json::from_str(&read(&log.join("one.json"))).unwrap();
    assert_eq!(object["source"], "clear");
    assert_eq!(object["skill"], "order:a-one");
    for (native, form) in [("weird", Value::Null), ("fork", json!("resume"))] {
        call("session-start", &format!("{{\"source\": {native:?}}}"));
        let object: Value = serde_json::from_str(&read(&log.join("one.json"))).unwrap();
        assert_eq!(object["source"], form, "{native}");
    }

    // A reply event writes nothing, although its handlers write a context.
    let reply = call("reply", "{\"last_assistant_message\": \"ok\"}");
    assert_eq!(context(&reply), None);
    assert!(log.join("reply.json").exists());

    // delegate-start on Claude Code writes the delegate preamble, also with
    // no handler of its own. It tells the delegate to read the record before
    // it acts, and it never says that the delegate can see the skills.
    let delegate = context(&call("delegate-start", "{\"agent_id\": \"a\"}")).unwrap();
    assert!(
        delegate.starts_with("Ravel skill delivery for a delegate\n\n"),
        "{delegate}"
    );
    assert!(delegate.contains("before you act"), "{delegate}");
    assert!(!delegate.contains("system prompt"), "{delegate}");
    assert!(delegate.contains(&serde_json::to_string(&record).unwrap()));

    // A missing record, a malformed payload, an unknown adapter and a command
    // line that does not parse add nothing, and the status stays 0.
    for run in [
        hook(
            &sandbox,
            &[
                "--delivery",
                "/absent/delivery.json",
                "--adapter",
                "claude-code",
                "--event",
                "session-start",
            ],
            "{}",
        ),
        call("session-start", "not json"),
        hook(
            &sandbox,
            &[
                "--delivery",
                &record,
                "--adapter",
                "pi",
                "--event",
                "session-start",
            ],
            "{}",
        ),
        hook(&sandbox, &["--delivery", &record], "{}"),
        hook(&sandbox, &["--unknown"], "{}"),
    ] {
        assert_eq!(context(&run), None);
        assert!(run.stderr.is_empty(), "{}", run.stderr);
    }
}

#[test]
fn the_hook_command_is_documented_and_an_owner_never_writes_it() {
    let help = Command::new(FRONT)
        .args(["skills", "hook", "--help"])
        .output()
        .unwrap();
    assert!(help.status.success());
    let text = String::from_utf8(help.stdout).unwrap();
    assert!(text.contains("--delivery <PATH>"), "{text}");
    assert!(text.contains("The exit status is always 0"), "{text}");
}
