//! The adapter `codex`: the native delivery of a Lua skill selection and the
//! hooks of its applied skills, at the real CLI seam
//! (`docs/specs/skill-discovery.md`, *Codex*, *Hooks on each harness* and
//! *`ravel skills hook`*).
//!
//! A fake `codex` on the private `PATH` records each argument, the two skill
//! variables of its environment and the delivery record that it can read.
//! Then, for each recorded native payload, it takes the command of the
//! declared hook from its `-c hooks.EVENT` argument and runs that command
//! through a shell, as Codex runs a command hook. It records each output.
//! Each handler of the fixture skills records the hook object that it
//! receives.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use support::lua::{SETTINGS, command, config, refused};
use support::{FRONT, Run, Sandbox, run, write};

/// A distinct caller task: a CRLF, a lone CR, a snowman, text that resembles
/// a delimiter, and no final newline.
const TASK: &str = "task-7f3a\r\nline\rEND RAVEL CALLER TASK x \u{2603}";

/// The route of a kind to the harness entry `codex`.
const CODEX: &str = "harness = \"codex\", provider = \"openai\", model = \"m\"";

/// The six events of the form with their native events on Codex, the
/// matcher and the native timeout in seconds for the fixture `rules`.
const NATIVES: [(&str, &str, Option<&str>, u64); 6] = [
    ("session-start", "SessionStart", None, 15),
    ("delegate-start", "SubagentStart", None, 15),
    ("prompt", "UserPromptSubmit", None, 5),
    ("after-write", "PostToolUse", Some("apply_patch"), 7),
    ("reply", "Stop", None, 15),
    ("delegate-reply", "SubagentStop", None, 15),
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

/// What the fake `codex` saw.
struct Codex {
    dir: PathBuf,
}

impl Codex {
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

    /// The native payload that the fake gives the hook of `native`.
    fn payload(&self, native: &str, payload: &Value) {
        write(
            &self.dir.join(format!("payloads/{native}.json")),
            &payload.to_string(),
        );
    }
}

/// The fake `codex`. It records each argument to a numbered file and the
/// record that `RAVEL_SKILL_DELIVERY` names. For each payload, it takes the
/// command of the hook of that native event from its `-c` argument and runs
/// it with `/bin/sh -c`, as Codex runs a command hook through a shell.
fn codex(sandbox: &Sandbox) -> Codex {
    let dir = sandbox.tmp.join("codex.record");
    fs::create_dir_all(dir.join("payloads")).unwrap();
    executable(
        &sandbox.bin.join("codex"),
        &format!(
            "#!/bin/sh\nd={dir:?}\nrm -f \"$d\"/[0-9]* \"$d\"/record\n: > \"$d/started\"\ni=0\n\
             for arg in \"$@\"; do\n  printf '%s' \"$arg\" > \"$d/$i\"\n  i=$((i + 1))\ndone\n\
             printf '%s' \"${{RAVEL_SKILL_DELIVERY-unset}}\" > \"$d/delivery\"\n\
             printf '%s' \"${{RAVEL_SKILL_DIRECTORIES-unset}}\" > \"$d/directories\"\n\
             if [ -n \"${{RAVEL_SKILL_DELIVERY-}}\" ]; then cat \"$RAVEL_SKILL_DELIVERY\" > \
             \"$d/record\"; fi\n\
             for payload in \"$d\"/payloads/*.json; do\n  [ -f \"$payload\" ] || continue\n  \
             native=$(basename \"$payload\" .json)\n  cmd=\n  for arg in \"$@\"; do\n    case \
             \"$arg\" in\n      \"hooks.$native=\"*) cmd=$(printf '%s' \"$arg\" | sed \
             's/.*command=\"\\(.*\\)\",timeout=.*/\\1/') ;;\n    esac\n  done\n  \
             [ -n \"$cmd\" ] || continue\n  /bin/sh -c \"$cmd\" < \"$payload\" > \
             \"$d/out-$native\"\n  printf '%s' \"$?\" > \"$d/status-$native\"\ndone\n\
             exec {FRONT:?} end-session done\n"
        ),
    );
    Codex { dir }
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

/// The TOML basic string at the start of `text`, decoded, and the text after
/// it (https://toml.io/en/v1.0.0#string).
fn toml_string(text: &str) -> (String, &str) {
    let mut chars = text.char_indices();
    assert_eq!(chars.next(), Some((0, '"')), "{text}");
    let mut value = String::new();
    while let Some((at, character)) = chars.next() {
        match character {
            '"' => return (value, &text[at + 1..]),
            '\\' => {
                let (_, escape) = chars.next().unwrap();
                match escape {
                    '"' => value.push('"'),
                    '\\' => value.push('\\'),
                    'n' => value.push('\n'),
                    't' => value.push('\t'),
                    'r' => value.push('\r'),
                    'u' => {
                        let digits: String = (0..4).map(|_| chars.next().unwrap().1).collect();
                        let code = u32::from_str_radix(&digits, 16).unwrap();
                        value.push(char::from_u32(code).unwrap());
                    }
                    other => panic!("an escape that the adapter never writes: {other}"),
                }
            }
            other => {
                assert!(!other.is_control() || other == '\t', "{text}");
                value.push(other);
            }
        }
    }
    panic!("an open string: {text}")
}

/// The trust hash of Codex 0.172.0 for one command hook, by the recipe of the
/// spec. The unit case of the adapter pins the hash that Codex reported.
fn trust_hash(label: &str, matcher: Option<&str>, command: &str, seconds: u64) -> String {
    let mut identity = json!({
        "event_name": label,
        "hooks": [{"type": "command", "command": command, "timeout": seconds, "async": false}],
    });
    if let Some(matcher) = matcher {
        identity["matcher"] = json!(matcher);
    }
    let digest = Sha256::digest(identity.to_string().as_bytes());
    format!(
        "sha256:{}",
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    )
}

/// The snake-case label of a native event of Codex.
fn label(native: &str) -> String {
    let mut label = String::new();
    for (at, character) in native.char_indices() {
        if character.is_ascii_uppercase() && at > 0 {
            label.push('_');
        }
        label.push(character.to_ascii_lowercase());
    }
    label
}

/// The hooks of a Codex command line: for each native event, its matcher,
/// its command and its timeout. Then the trust record: each key with its
/// trusted hash.
type Declared = Vec<(String, Option<String>, String, u64)>;

fn declared(argv: &[String]) -> (Declared, Vec<(String, String)>) {
    let mut hooks = Vec::new();
    let mut trusted = Vec::new();
    for pair in argv.windows(2) {
        if pair[0] != "-c" {
            continue;
        }
        let option = pair[1].as_str();
        if let Some(rest) = option.strip_prefix("hooks.state={") {
            let mut rest = rest;
            while rest.starts_with('"') {
                let (key, after) = toml_string(rest);
                let after = after.strip_prefix("={trusted_hash=").unwrap();
                let (hash, after) = toml_string(after);
                trusted.push((key, hash));
                rest = after.strip_prefix('}').unwrap();
                rest = rest.strip_prefix(',').unwrap_or(rest);
            }
            assert_eq!(rest, "}", "{option}");
        } else if let Some(rest) = option.strip_prefix("hooks.") {
            let (native, rest) = rest.split_once("=[{").unwrap();
            let (matcher, rest) = match rest.strip_prefix("matcher=") {
                Some(rest) => {
                    let (matcher, rest) = toml_string(rest);
                    (Some(matcher), rest.strip_prefix(',').unwrap())
                }
                None => (None, rest),
            };
            let rest = rest
                .strip_prefix("hooks=[{type=\"command\",command=")
                .unwrap();
            let (command, rest) = toml_string(rest);
            let seconds = rest
                .strip_prefix(",timeout=")
                .and_then(|rest| rest.strip_suffix("}]}]"))
                .unwrap()
                .parse()
                .unwrap();
            hooks.push((native.to_owned(), matcher, command, seconds));
        }
    }
    (hooks, trusted)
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
        "---\ndescription: Check a release before it ships.\n---\nRead notes.md.\n",
    );
    write(&skills.join("tools/lint.md"), "Lint \"quoted\" files.\n");
}

#[test]
fn a_codex_route_delivers_natively_and_runs_the_hooks_of_its_applied_skills() {
    let sandbox = sandbox();
    let log = sandbox.tmp.join("hook.log");
    let skill = rules(&sandbox, &log);
    available(&sandbox);
    let codex = codex(&sandbox);
    let cwd = sandbox.cwd.to_str().unwrap().to_owned();
    let patch = "*** Begin Patch\n*** Update File: notes.md\n@@\n-a\n+b\n*** Add File: \
                 docs/new.md\n+c\n*** End Patch\n";
    for (native, payload) in [
        (
            "SessionStart",
            json!({"session_id": "s1", "cwd": cwd, "hook_event_name": "SessionStart",
                   "source": "clear", "model": "gpt-5.5", "permission_mode": "default",
                   "transcript_path": null}),
        ),
        (
            "SubagentStart",
            json!({"session_id": "s1", "agent_id": "a1", "agent_type": "worker", "cwd": cwd,
                   "hook_event_name": "SubagentStart", "model": "gpt-5.5", "turn_id": "t1"}),
        ),
        (
            "UserPromptSubmit",
            json!({"session_id": "s1", "cwd": cwd, "prompt": "hi"}),
        ),
        (
            "PostToolUse",
            json!({"session_id": "s1", "cwd": cwd, "tool_name": "apply_patch",
                   "tool_input": {"command": patch}, "tool_response": "ok"}),
        ),
        (
            "Stop",
            json!({"session_id": "s1", "cwd": cwd, "last_assistant_message": "Done.",
                   "stop_hook_active": false}),
        ),
        (
            "SubagentStop",
            json!({"session_id": "s1", "cwd": cwd, "agent_id": "a1",
                   "last_assistant_message": "Sub done."}),
        ),
    ] {
        codex.payload(native, &payload);
    }
    sandbox.personal_lua(&config(
        &format!("    impl = {{ {CODEX}, directories = {{ \"/srv\" }}, args = {{ \"--x\" }} }},"),
        "  applied = { \"antony:rules\" },\n  available = { \"antony:release-check\", \
         \"tools:lint\" },\n  bare_names = { \"antony\" },\n",
    ));
    let notice = launch(&sandbox, "impl").report();
    let record = notice["skills"]["deliveryPath"]
        .as_str()
        .unwrap()
        .to_owned();
    let published: Value = serde_json::from_str(&read(Path::new(&record))).unwrap();

    // The command line: the delivery options after the directory options and
    // before the route's own arguments, then the prompt.
    let argv = codex.argv().expect("the session launched codex");
    assert_eq!(argv[..5], ["--model", "m", "--add-dir", "/srv", "-c"]);
    let (message, rest) = toml_string(
        argv[5]
            .strip_prefix("developer_instructions=")
            .expect("the developer message"),
    );
    assert_eq!(rest, "");
    // Six hooks and the trust record, each after its own -c.
    for at in (6..20).step_by(2) {
        assert_eq!(argv[at], "-c", "{argv:?}");
    }
    assert_eq!(argv[20..22], ["--x", "--"]);
    assert_eq!(argv.len(), 23, "{argv:?}");

    // The developer message is the whole preamble of the record: the applied
    // body, the catalogue with each description, the bare-name map and the
    // obligations.
    assert_eq!(message, published["instructions"].as_str().unwrap());
    assert!(message.contains("Write RULES-BODY-91 sentences."));
    assert!(message.contains("Check a release before it ships."));
    assert!(message.contains("- \"rules\" names \"antony:rules\"."));
    assert!(message.contains("Obligations:\n1. Follow each applied skill"));

    // The prompt: the short preamble, which names the developer message and
    // the record, and the caller block. No skill body travels in the prompt.
    let prompt = &argv[22];
    assert!(prompt.starts_with("Ravel skill delivery\n\n"), "{prompt}");
    assert!(prompt.contains("The developer message holds"), "{prompt}");
    assert!(!prompt.contains("system prompt"), "{prompt}");
    assert!(
        prompt.contains(&format!(
            "The delivery record is the file {}",
            serde_json::to_string(&record).unwrap()
        )),
        "{prompt}"
    );
    assert!(!prompt.contains("RULES-BODY-91"));
    caller_block(prompt, TASK);
    assert_eq!(codex.read("delivery"), record);
    assert_eq!(codex.read("directories"), "unset");
    assert_eq!(codex.read("record"), read(Path::new(&record)));

    // One hook for each event with a handler, and Ravel's own SubagentStart
    // hook. Each runs `ravel skills hook` by the canonical path of the
    // running ravel, and the trust record holds the hash of each, under the
    // key of the session flags.
    let ravel = fs::canonicalize(FRONT).unwrap();
    let (hooks, trusted) = declared(&argv);
    assert_eq!(hooks.len(), 6, "{hooks:?}");
    assert_eq!(trusted.len(), 6, "{trusted:?}");
    for ((event, native, matcher, seconds), (declared, trust)) in
        NATIVES.iter().zip(hooks.iter().zip(&trusted))
    {
        assert_eq!(declared.0, *native);
        assert_eq!(declared.1.as_deref(), *matcher, "{native}");
        assert_eq!(declared.3, *seconds, "{native}");
        let words = format!(
            "{} skills hook --delivery {record} --adapter codex --event {event}",
            ravel.display()
        );
        if words
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || " _./:@+-".contains(character))
        {
            assert_eq!(declared.2, words, "{native}");
        }
        let key = format!("/<session-flags>/config.toml:{}:0:0", label(native));
        assert_eq!(trust.0, key);
        assert_eq!(
            trust.1,
            trust_hash(&label(native), *matcher, &declared.2, *seconds),
            "{native}"
        );
    }

    // The hooks ran through the declared commands: each status is 0, each
    // context event adds its context in the native output, and each handler
    // received the hook object of the form.
    for (_, native, _, _) in NATIVES {
        assert_eq!(codex.read(&format!("status-{native}")), "0", "{native}");
    }
    let context = |native: &str| -> Value {
        let out = codex.read(&format!("out-{native}"));
        if out.is_empty() {
            return Value::Null;
        }
        let output: Value = serde_json::from_str(&out).unwrap();
        output["hookSpecificOutput"].clone()
    };
    assert_eq!(
        context("SessionStart"),
        json!({"hookEventName": "SessionStart", "additionalContext": "ctx-session-start"})
    );
    // The delegate preamble, which names the record, comes before the
    // context of the handler.
    let delegate = context("SubagentStart");
    assert_eq!(delegate["hookEventName"], "SubagentStart");
    let delegate = delegate["additionalContext"].as_str().unwrap();
    let (preamble, handler) = delegate.split_once("\n\nctx-").unwrap();
    assert_eq!(handler, "delegate-start");
    assert!(
        preamble.starts_with("Ravel skill delivery for a delegate\n\n"),
        "{preamble}"
    );
    assert!(preamble.contains(&serde_json::to_string(&record).unwrap()));
    assert!(!preamble.contains("developer message"), "{preamble}");
    assert_eq!(
        context("UserPromptSubmit"),
        json!({"hookEventName": "UserPromptSubmit", "additionalContext": "Remember the rules."})
    );
    assert_eq!(
        context("PostToolUse"),
        json!({"hookEventName": "PostToolUse", "additionalContext": "ctx-after-write"})
    );
    // Codex refuses an output of Stop that it does not know, so a reply
    // event writes nothing.
    assert_eq!(context("Stop"), Value::Null);
    assert_eq!(context("SubagentStop"), Value::Null);

    let object = |event: &str| -> Value {
        serde_json::from_str(&read(&log.join(format!("{event}.json")))).unwrap()
    };
    let skill_directory = published["applied"][0]["directory"].clone();
    assert_eq!(
        object("session-start"),
        json!({
            "schemaVersion": 1, "event": "session-start", "skill": "antony:rules",
            "skillDirectory": skill_directory, "harness": "codex", "sessionId": "s1",
            "delegateId": null, "source": "clear", "cwd": cwd, "paths": [], "questions": null, "reply": null, "texts": null,
            "afterBlock": null,
            "model": "gpt-5.5",
        })
    );
    assert_eq!(read(&log.join("session-start.cwd")).trim_end(), cwd);
    assert_eq!(object("delegate-start")["delegateId"], "a1");
    assert_eq!(
        object("after-write")["paths"],
        json!([format!("{cwd}/notes.md"), format!("{cwd}/docs/new.md")])
    );
    assert_eq!(object("reply")["reply"], "Done.");
    assert_eq!(object("delegate-reply")["reply"], "Sub done.");
    assert_eq!(object("delegate-reply")["delegateId"], "a1");
    assert!(
        !log.join("prompt.json").exists(),
        "an inject handler runs nothing"
    );

    // The notice names the channel, the hooks and the gaps. It shows the
    // developer message as <skill-text>, and no prompt body, skill body or
    // hook context.
    assert_eq!(notice["skills"]["channel"], "codex");
    assert_eq!(notice["skills"]["hooks"][3]["native"], "PostToolUse");
    assert_eq!(notice["skills"]["hooks"].as_array().unwrap().len(), 6);
    let codes = notice["skills"]["limitations"].as_array().unwrap();
    for code in [
        "after_write_shell",
        "hook_trust_hash",
        "delegate_developer_message",
        "native_skills_only",
        "delegate_compaction",
        "pending_write_compaction",
        "parent_reply",
        "reply_compaction",
    ] {
        assert!(codes.contains(&json!(code)), "{code} in {codes:?}");
    }
    assert!(
        !codes.contains(&json!("workspace_trust_hooks")),
        "{codes:?}"
    );
    let shown = notice["selection"]["args"].as_array().unwrap();
    assert_eq!(shown[5], "developer_instructions=<skill-text>");
    assert_eq!(shown[7], argv[7].as_str());
    assert_eq!(shown.last().unwrap(), "<prompt>");
    let whole = notice.to_string();
    for secret in [
        "RULES-BODY-91",
        "task-7f3a",
        "Remember the rules",
        "ctx-",
        "Obligations",
    ] {
        assert!(!whole.contains(secret), "{secret} in the notice");
    }

    // The launch wrote nothing into the home of the owner outside Ravel's
    // configuration and cache: no Codex configuration appeared.
    let mut home: Vec<String> = fs::read_dir(&sandbox.home)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    home.sort();
    assert_eq!(home, [".cache", ".config"]);
    assert!(skill.join("SKILL.md").exists());

    // The preview names the native mode, the channel of each part, each hook
    // with its native event and full skill support, with its condition. Its
    // command line shows the developer message as <skill-text>.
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
    assert_eq!(preview["delivery"]["mode"], "codex");
    assert_eq!(preview["delivery"]["recordPath"], record.as_str());
    assert_eq!(preview["delivery"]["hooks"].as_array().unwrap().len(), 6);
    assert_eq!(preview["delivery"]["fullSkillSupport"]["given"], true);
    assert!(
        preview["delivery"]["fullSkillSupport"]["condition"]
            .as_str()
            .unwrap()
            .contains("trust hash")
    );
    assert!(
        !preview.to_string().contains("RULES-BODY-91"),
        "the preview shows the record, not the skill text"
    );
    let mut text = sandbox.command();
    text.args(["preview-session", "--kind", "impl", "--prompt", TASK]);
    let text = run(&mut text);
    assert_eq!(text.code, Some(0), "{}", text.stderr);
    for line in [
        "  mode: native, through the channels of Codex\n",
        "  applied skills, through the developer message: antony:rules\n",
        "  argument 6: \"developer_instructions=<skill-text>\"\n",
        "  hook: after-write as the native event PostToolUse with the matcher apply_patch, for antony:rules\n",
        "  full skill support: yes, because the adapter codex carries every handler",
        "outside the reported limitations",
        "  gap native_skills_only: ",
        "  gap delegate_compaction: ",
        "  gap pending_write_compaction: ",
        "  gap parent_reply: ",
        "  gap reply_compaction: ",
    ] {
        assert!(text.stdout.contains(line), "{line} in {}", text.stdout);
    }
}

#[test]
fn one_selection_gives_one_record_on_every_route_and_an_empty_one_adds_no_option() {
    let sandbox = sandbox();
    available(&sandbox);
    let codex = codex(&sandbox);
    let agent = sandbox.recording("prompt-agent");
    let fields = "available = { \"antony:release-check\" }";
    sandbox.personal_lua(&config(
        &format!(
            "    native = {{ {CODEX}, {fields} }},\n    claude = {{ claude, {fields} }},\n    \
             prompt = {{ {}, {fields} }},\n    empty = {{ {CODEX} }},",
            command("prompt-agent", "{ ravel.prompt }")
        ),
        "",
    ));
    let _claude = sandbox.recording("claude");
    let native = launch(&sandbox, "native").report();
    // No applied skill declares a hook, and the command line still holds
    // Ravel's own SubagentStart hook with its trust entry.
    let argv = codex.argv().unwrap();
    let (hooks, trusted) = declared(&argv);
    assert_eq!(hooks.len(), 1, "{hooks:?}");
    assert_eq!(hooks[0].0, "SubagentStart");
    assert!(hooks[0].2.ends_with("--event delegate-start"), "{hooks:?}");
    assert_eq!(
        trusted,
        [(
            "/<session-flags>/config.toml:subagent_start:0:0".to_owned(),
            trust_hash("subagent_start", None, &hooks[0].2, 5)
        )]
    );
    assert_eq!(native["skills"]["hooks"][0]["skills"], json!([]));
    assert!(
        native["skills"]["limitations"]
            .as_array()
            .unwrap()
            .iter()
            .all(|code| code != "after_write_shell")
    );
    let claude = launch(&sandbox, "claude").report();
    let prompt = launch(&sandbox, "prompt").report();
    assert_eq!(
        native["skills"]["deliveryPath"],
        prompt["skills"]["deliveryPath"]
    );
    assert_eq!(
        native["skills"]["deliveryPath"],
        claude["skills"]["deliveryPath"]
    );
    assert_eq!(prompt["skills"]["channel"], "prompt");
    let prepared = &agent.argv().unwrap()[0];
    assert!(
        prepared.contains("Check a release before it ships."),
        "{prepared}"
    );

    // An empty selection: no option, no record and the original prompt.
    let empty = launch(&sandbox, "empty").report();
    assert_eq!(empty["skills"], Value::Null);
    assert_eq!(codex.argv().unwrap(), ["--model", "m", "--", TASK]);
    assert_eq!(codex.read("delivery"), "unset");
}

#[test]
fn a_developer_message_over_the_argument_limit_refuses_before_the_launch() {
    let sandbox = sandbox();
    let codex = codex(&sandbox);
    // Twelve applied skills of 60,000 bytes give a preamble of about 720,000
    // bytes, under the preamble bound of 1 MiB. A large variable in the
    // environment of Ravel leaves less than that of ARG_MAX on macOS, and
    // Linux bounds one argument at 131,072 bytes.
    let body = "x".repeat(60_000);
    let mut names = Vec::new();
    for index in 0..12 {
        let name = format!("big-{index:02}");
        write(
            &sandbox
                .home
                .join(format!(".config/ravel/skills/huge/{name}.md")),
            &format!("---\ndescription: Big.\n---\n{body}\n"),
        );
        names.push(format!("\"huge:{name}\""));
    }
    sandbox.personal_lua(&config(
        &format!(
            "    big = {{ {CODEX}, applied = {{ {} }} }},\n    small = {{ {CODEX}, applied = {{ \
             \"huge:big-00\" }} }},",
            names.join(", ")
        ),
        "",
    ));
    let start = |kind: &str| -> Run {
        let mut launch = sandbox.command();
        launch
            .args(["start-session", "--kind", kind, "--json", "--prompt", "t"])
            .env("RAVEL_TEST_PADDING", "p".repeat(400_000));
        run(&mut launch)
    };
    let error = refused(&start("big"), "skill_limit_exceeded");
    let message = error["message"].as_str().unwrap();
    assert!(
        message.contains("the argument of the developer message of Codex"),
        "{error}"
    );
    assert!(
        error["remedy"].as_str().unwrap().contains("fewer skills"),
        "{error}"
    );
    assert_eq!(codex.argv(), None);
    // The control: one skill of the same size fits one argument.
    start("small").report();
    assert!(codex.argv().is_some());
}
