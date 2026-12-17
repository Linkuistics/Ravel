//! `ravel skills hook`: the command that each native hook of an adapter runs
//! (docs/specs/skill-discovery.md#ravel-skills-hook).
//!
//! It reads the native payload of the harness on standard input, builds the
//! hook object of the form, and runs each handler of the event in the order
//! of `applied`. It joins the contexts with one blank line between them and
//! writes them in the native output of the adapter. For `question` and
//! `reply`, it joins the blocks of the handlers into one message and writes
//! the native block of the adapter (docs/specs/skill-discovery.md#blocks).
//! A missing record, a malformed payload and a failing handler add nothing
//! and block nothing, and the exit status is always 0.

use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::form::{EVENTS, INJECT_CHARS};
use super::native::{self, Channel};
use super::{turn, turn_state};
use crate::adapters::Adapter;

/// The bound of the native payload on standard input.
const PAYLOAD_BYTES: u64 = 8 * 1024 * 1024;
/// The bound of the delivery record that the command reads.
const RECORD_BYTES: u64 = super::delivery::RECORD_BYTES;
/// The bound of the context that one handler adds, in characters.
const CONTEXT_CHARS: usize = 10_000;
/// The bound of the message of one block, in characters.
const BLOCK_CHARS: usize = 10_000;
/// Ravel's line before the messages of a blocked question.
pub const QUESTION_LINE: &str = "Ravel: an applied skill blocked this question.";
/// Ravel's line before the messages of a blocked reply.
pub const REPLY_LINE: &str = "Ravel: an applied skill held the end of this turn.";
/// The bytes at the end of a Claude Code transcript that the command reads to
/// find the model of a reply.
const TRANSCRIPT_TAIL_BYTES: u64 = 1024 * 1024;
/// The bytes of standard output that the command reads from one handler.
/// More output is no context, so it adds nothing.
const OUTPUT_BYTES: u64 = 256 * 1024;

/// Run the handlers of `event` from the record at `delivery`, for the
/// adapter `adapter`, and write the native output. It never fails.
pub fn run(delivery: &Path, adapter: &str, event: &str) {
    let mut payload = Vec::new();
    let read = std::io::stdin()
        .lock()
        .take(PAYLOAD_BYTES + 1)
        .read_to_end(&mut payload);
    let output = match read {
        Ok(_) if payload.len() as u64 <= PAYLOAD_BYTES => {
            output(delivery, adapter, event, &payload)
        }
        _ => None,
    };
    if let Some(output) = output {
        let mut stdout = std::io::stdout().lock();
        let _ = stdout
            .write_all(output.as_bytes())
            .and_then(|()| stdout.flush());
    }
}

/// The native output of the event, or `None` when the hook adds nothing.
fn output(delivery: &Path, adapter: &str, event: &str, payload: &[u8]) -> Option<String> {
    let adapter = Adapter::from_name(adapter)?;
    let &(event, adds_context) = EVENTS.iter().find(|(name, _)| *name == event)?;
    let blocks = super::form::blocks(event);
    let mut payload = crate::strict_json::parse(payload).ok()?;
    let dispatch = |base| handlers(delivery, event, base, adds_context, blocks);
    let channel = match adapter {
        Adapter::OpenCode => {
            let added = dispatch(opencode_object(event, &payload)?)?;
            let key = if blocks { "block" } else { "context" };
            return Some(format!("{}\n", json!({(key): added})));
        }
        Adapter::ClaudeCode => Channel::ClaudeCode,
        Adapter::Codex => Channel::Codex,
    };
    if channel == Channel::ClaudeCode {
        if event == "prompt" && turn::claude_notification(&payload) {
            return None;
        }
        if event == "delegate-reply"
            && payload["last_assistant_message"]
                .as_str()
                .is_none_or(str::is_empty)
            && let Some(answer) = turn::claude_handback(&payload)
        {
            payload["last_assistant_message"] = Value::String(answer);
        }
    }
    let fields = payload.as_object()?;
    let run = |boundary| dispatch(direct_object(channel, event, fields, boundary)?);
    let added = if matches!(
        event,
        "prompt" | "reply" | "delegate-start" | "delegate-reply" | "after-write"
    ) && let Some(path) = std::env::var_os(turn_state::VARIABLE)
    {
        turn_state::dispatch(Path::new(&path), channel, event, &payload, |boundary| {
            run(Some(boundary))
        })
        .unwrap_or_else(|error| {
            eprintln!("ravel: cannot maintain private turn state: {error}");
            None
        })?
    } else {
        run(None)?
    };
    if blocks {
        return Some(native_block(channel, event, &added));
    }
    let (native, _) = channel.native_event(event)?;
    Some(format!(
        "{}\n",
        json!({
            "hookSpecificOutput": {
                "hookEventName": native,
                "additionalContext": added,
            }
        })
    ))
}

fn direct_object(
    channel: Channel,
    event: &str,
    payload: &serde_json::Map<String, Value>,
    boundary: Option<turn_state::Boundary>,
) -> Option<Value> {
    // The matcher selects the question tool. A payload of another tool never
    // reaches a handler of `question`.
    if event == "question"
        && let Some(tool) = payload.get("tool_name").and_then(Value::as_str)
        && Some(tool) != question_tool(channel)
    {
        return None;
    }
    let mut base = hook_object(channel, event, payload);
    if event == "after-write" && base["paths"].as_array()?.is_empty() {
        return None;
    }
    // Each handler of `reply` receives the same `texts` and `afterBlock`,
    // so the command reads the transcript once, before the handlers run.
    if event == "reply" {
        let turn = turn::read(channel, payload, boundary);
        base["texts"] = json!(turn.texts);
        base["afterBlock"] = json!(turn.after_block);
    }
    Some(base)
}

/// The server has already correlated the root, child, writes and visible
/// messages. Project only the fields of this event. Never take the handler
/// identity, a transcript path or native message metadata from the plugin.
fn opencode_object(event: &str, payload: &Value) -> Option<Value> {
    let root = payload["sessionId"].as_str().filter(|s| !s.is_empty())?;
    let child = match &payload["delegateId"] {
        Value::Null => None,
        Value::String(id) if !id.is_empty() && id != root => Some(id),
        _ => return None,
    };
    match event {
        "delegate-start" | "delegate-reply" if child.is_none() => return None,
        "prompt" | "reply" if child.is_some() => return None,
        _ => {}
    }
    let cwd = payload["cwd"]
        .as_str()
        .filter(|s| Path::new(s).is_absolute())?;
    let mut object = json!({
        "schemaVersion": 1, "event": event, "harness": "opencode",
        "sessionId": root, "delegateId": child, "cwd": cwd,
        "model": payload["model"].as_str(), "source": null, "paths": [],
        "questions": null, "reply": null, "texts": null, "afterBlock": null,
    });
    match event {
        "session-start" => {
            object["source"] = match payload["source"].as_str()? {
                source @ ("startup" | "resume" | "clear" | "compact") => json!(source),
                _ => return None,
            };
        }
        "after-write" => {
            let mut paths = Vec::new();
            let mut seen = std::collections::HashSet::new();
            for path in payload["paths"].as_array()? {
                let path = absolute(cwd, path.as_str().filter(|s| !s.is_empty())?);
                if seen.insert(path.clone()) {
                    paths.push(path);
                }
            }
            if paths.is_empty() {
                return None;
            }
            object["paths"] = json!(paths);
        }
        "question" => {
            let items = questions(false, Some(payload));
            if items.as_array()?.is_empty() {
                return None;
            }
            object["questions"] = items;
        }
        "reply" | "delegate-reply" => {
            object["reply"] = json!(payload["reply"].as_str()?);
            if event == "reply" {
                // A lost boundary and a lost block record are independent.
                // Only an explicit false permits another block.
                object["afterBlock"] = match &payload["afterBlock"] {
                    Value::Bool(used) => json!(used),
                    Value::Null => json!(true),
                    _ => return None,
                };
                if !payload["texts"].is_null() {
                    let texts = payload["texts"].as_array()?;
                    if !texts.iter().all(Value::is_string) {
                        return None;
                    }
                    object["texts"] = json!(texts);
                }
            }
        }
        "prompt" | "delegate-start" => {}
        _ => return None,
    }
    Some(object)
}

fn handlers(
    delivery: &Path,
    event: &str,
    base: Value,
    adds_context: bool,
    blocks: bool,
) -> Option<String> {
    let record = read_record(delivery)?;
    let mut contexts = Vec::new();
    let mut messages: Vec<(String, String)> = Vec::new();
    if event == "delegate-start" {
        let path = delivery.to_str()?;
        contexts.push(native::delegate_preamble(path));
    }
    let applied = record["applied"].as_array()?;
    for handler in record["hooks"].as_array()? {
        if handler["event"].as_str() != Some(event) {
            continue;
        }
        let Some(skill) = handler["skill"].as_str() else {
            continue;
        };
        let directory = applied
            .iter()
            .find(|entry| entry["id"].as_str() == Some(skill))
            .map_or(Value::Null, |entry| entry["directory"].clone());
        let mut object = base.clone();
        object["skill"] = json!(skill);
        object["skillDirectory"] = directory;
        let member = if adds_context {
            Some(("context", CONTEXT_CHARS))
        } else if blocks {
            Some(("block", BLOCK_CHARS))
        } else {
            None
        };
        let added = if let Some(file) = handler["inject"].as_str() {
            inject(Path::new(file))
        } else if let Some(argv) = handler["run"].as_array() {
            let argv: Option<Vec<&str>> = argv.iter().map(Value::as_str).collect();
            let timeout = handler["timeoutMs"]
                .as_u64()
                .unwrap_or(super::form::TIMEOUT_DEFAULT_MS as u64);
            argv.and_then(|argv| {
                run_handler(&argv, &object, Duration::from_millis(timeout), member)
            })
        } else {
            None
        };
        match added {
            Some(text) if adds_context => contexts.push(text),
            Some(text) if blocks => messages.push((skill.to_owned(), text)),
            _ => {}
        }
    }
    if blocks {
        // Ravel lets one block of `reply` act in each turn. After a block,
        // each handler still runs, and Ravel ignores each block.
        if messages.is_empty() || base["afterBlock"] == true {
            return None;
        }
        return Some(block_message(event, &messages));
    }
    if !adds_context || contexts.is_empty() {
        return None;
    }
    Some(contexts.join("\n\n"))
}

/// The question tool of the harness of `channel`, which the matcher of
/// `question` names (docs/specs/skill-discovery.md#hooks-on-each-harness).
fn question_tool(channel: Channel) -> Option<&'static str> {
    match channel {
        Channel::ClaudeCode => Some("AskUserQuestion"),
        Channel::Codex => Some("request_user_input"),
        Channel::Prompt | Channel::OpenCode => None,
    }
}

/// The one message of a block: Ravel's line, then each message after a line
/// that holds its skill identifier, in the order of `applied`.
pub fn block_message(event: &str, messages: &[(String, String)]) -> String {
    let mut message = if event == "question" {
        QUESTION_LINE
    } else {
        REPLY_LINE
    }
    .to_owned();
    for (skill, text) in messages {
        message.push_str("\n\n");
        message.push_str(skill);
        message.push('\n');
        message.push_str(text);
    }
    message
}

/// The native block of `event` on `channel`, with the joined message
/// (docs/specs/skill-discovery.md, "The native block of each event"). A
/// denial of `PreToolUse` on Claude Code and Codex names its event in
/// `hookSpecificOutput`. A `Stop` block is a top-level `decision` with its `reason`.
fn native_block(channel: Channel, event: &str, message: &str) -> String {
    let output = match (channel, event) {
        (Channel::ClaudeCode | Channel::Codex, "question") => json!({
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": message,
            }
        }),
        _ => json!({"decision": "block", "reason": message}),
    };
    format!("{output}\n")
}

fn read_record(path: &Path) -> Option<Value> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(RECORD_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 > RECORD_BYTES {
        return None;
    }
    let record: Value = serde_json::from_slice(&bytes).ok()?;
    (record["schemaVersion"] == 1).then_some(record)
}

/// The hook object from the native payload of Claude Code or Codex,
/// without `skill` and `skillDirectory`, which each handler
/// adds. A field that the payload lacks is `null`, or empty for `paths`
/// (docs/specs/skill-discovery.md, "Hooks" and "Hooks on each harness").
/// Claude Code names the model only
/// on `SessionStart`, so a reply event takes the model from its transcript.
fn hook_object(channel: Channel, event: &str, payload: &serde_json::Map<String, Value>) -> Value {
    let text = |name: &str| -> Value {
        payload
            .get(name)
            .and_then(Value::as_str)
            .map_or(Value::Null, |text| json!(text))
    };
    let cwd = payload
        .get("cwd")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| {
            std::env::current_dir()
                .ok()
                .and_then(|cwd| cwd.into_os_string().into_string().ok())
        })
        .unwrap_or_default();
    let source = if event == "session-start" {
        match payload.get("source").and_then(Value::as_str) {
            Some(source @ ("startup" | "resume" | "clear" | "compact")) => json!(source),
            // A fork opens a new session with the history of another one.
            Some("fork") => json!("resume"),
            _ => Value::Null,
        }
    } else {
        Value::Null
    };
    let input = payload.get("tool_input");
    let paths: Vec<String> = match (event, channel) {
        // Codex passes the patch text of `apply_patch` as `command`
        // (codex-rs/core/src/tools/handlers/apply_patch.rs at rust-v0.172.0).
        ("after-write", Channel::Codex) => input
            .and_then(|input| input.get("command"))
            .and_then(Value::as_str)
            .map(patch_paths)
            .unwrap_or_default()
            .into_iter()
            .map(|path| absolute(&cwd, &path))
            .collect(),
        ("after-write", _) => ["file_path", "notebook_path"]
            .iter()
            .filter_map(|name| {
                input
                    .and_then(|input| input.get(*name))
                    .and_then(Value::as_str)
            })
            .take(1)
            .map(|path| absolute(&cwd, path))
            .collect(),
        _ => Vec::new(),
    };
    let questions = if event == "question" {
        questions(channel == Channel::ClaudeCode, input)
    } else {
        Value::Null
    };
    let reply = match event {
        "reply" | "delegate-reply" => text("last_assistant_message"),
        _ => Value::Null,
    };
    let model = match (event, channel, text("model")) {
        ("reply" | "delegate-reply", Channel::ClaudeCode, Value::Null) => {
            transcript_model(payload).map_or(Value::Null, |model| json!(model))
        }
        (_, _, model) => model,
    };
    json!({
        "schemaVersion": 1,
        "event": event,
        "skill": Value::Null,
        "skillDirectory": Value::Null,
        "harness": channel.name(),
        "sessionId": text("session_id"),
        "delegateId": text("agent_id"),
        "source": source,
        "cwd": cwd,
        "paths": paths,
        "questions": questions,
        "reply": reply,
        "texts": Value::Null,
        "afterBlock": Value::Null,
        "model": model,
    })
}

/// The questions of a call of the question tool, in the form's shape
/// (docs/specs/skill-discovery.md#the-question-event). The server sends
/// questions directly. The other adapters supply `tool_input`. Only Claude
/// Code gives an option a preview. A malformed list yields `null`.
fn questions(previews: bool, input: Option<&Value>) -> Value {
    let Some(items) = input
        .and_then(|input| input.get("questions"))
        .and_then(Value::as_array)
    else {
        return Value::Null;
    };
    let text = |value: &Value, name: &str| -> Value {
        value
            .get(name)
            .and_then(Value::as_str)
            .map_or(Value::Null, |text| json!(text))
    };
    let mut questions = Vec::with_capacity(items.len());
    for item in items {
        let Some(question) = item.get("question").and_then(Value::as_str) else {
            return Value::Null;
        };
        let mut options = Vec::new();
        let choices = match item.get("options") {
            None | Some(Value::Null) => &[][..],
            Some(Value::Array(options)) => options.as_slice(),
            _ => return Value::Null,
        };
        for option in choices {
            let Some(label) = option
                .as_str()
                .or_else(|| option.get("label").and_then(Value::as_str))
            else {
                return Value::Null;
            };
            let preview = if previews {
                text(option, "preview")
            } else {
                Value::Null
            };
            options.push(json!({
                "label": label,
                "description": text(option, "description"),
                "preview": preview,
            }));
        }
        questions.push(json!({
            "header": text(item, "header"),
            "question": question,
            "options": options,
        }));
    }
    json!(questions)
}

/// The model of the last assistant entry in the tail of the transcript of a
/// Claude Code reply event, or `None`. `SubagentStop` names the transcript of
/// the delegate in `agent_transcript_path`, and `Stop` names the transcript of
/// the session in `transcript_path`. Only `SessionStart` can carry `model`
/// (https://code.claude.com/docs/en/hooks, "Common input fields",
/// "SubagentStop input"). Each line of a transcript is one JSON entry, and an
/// assistant entry holds the model in `message.model`. A synthetic entry names
/// no real model.
fn transcript_model(payload: &serde_json::Map<String, Value>) -> Option<String> {
    let path = ["agent_transcript_path", "transcript_path"]
        .iter()
        .find_map(|name| payload.get(*name).and_then(Value::as_str))?;
    let mut file = std::fs::File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(
        length.saturating_sub(TRANSCRIPT_TAIL_BYTES),
    ))
    .ok()?;
    let mut bytes = Vec::new();
    file.take(TRANSCRIPT_TAIL_BYTES)
        .read_to_end(&mut bytes)
        .ok()?;
    // The tail can begin in the middle of a line, which then does not parse.
    String::from_utf8_lossy(&bytes)
        .lines()
        .rev()
        .filter(|line| line.contains("\"assistant\""))
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find_map(|entry| {
            let model = entry["message"]["model"].as_str()?;
            (entry["type"] == "assistant" && !model.is_empty() && model != "<synthetic>")
                .then(|| model.to_owned())
        })
}

/// The paths of the files that a patch of `apply_patch` adds or updates, in
/// the order of the patch. A moved file gives its new path. A deleted file
/// gives nothing, because it holds no text to check.
fn patch_paths(patch: &str) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for line in patch.lines() {
        let line = line.trim_end_matches('\r');
        if let Some(path) = line
            .strip_prefix("*** Add File: ")
            .or_else(|| line.strip_prefix("*** Update File: "))
        {
            paths.push(path.trim().to_owned());
        } else if let Some(path) = line.strip_prefix("*** Move to: ") {
            // The new path of the file that the last header updates.
            if let Some(last) = paths.last_mut() {
                path.trim().clone_into(last);
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    paths.retain(|path| !path.is_empty() && seen.insert(path.clone()));
    paths
}

fn absolute(cwd: &str, path: &str) -> String {
    if Path::new(path).is_absolute() || cwd.is_empty() {
        path.to_owned()
    } else {
        PathBuf::from(cwd).join(path).to_string_lossy().into_owned()
    }
}

/// The text of an `inject` file: a regular UTF-8 file of at most 10,000
/// characters.
fn inject(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take((INJECT_CHARS * 4 + 1) as u64)
        .read_to_end(&mut bytes)
        .ok()?;
    let text = String::from_utf8(bytes).ok()?;
    (text.chars().count() <= INJECT_CHARS).then_some(text)
}

/// Run one `run` handler with the hook object on standard input, in the
/// working directory of the event, in a process group of its own. `member`
/// names the one member of its output that counts, `context` or `block`,
/// and the most characters of its string; `None` reads no output. The
/// handler adds that string, or nothing: a status other than 0, a timeout or
/// any other output adds nothing and blocks nothing.
fn run_handler(
    argv: &[&str],
    object: &Value,
    timeout: Duration,
    member: Option<(&str, usize)>,
) -> Option<String> {
    let (program, args) = argv.split_first()?;
    let cwd = object["cwd"].as_str().unwrap_or_default();
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0);
    if !cwd.is_empty() {
        command.current_dir(cwd);
    }
    let mut child = command.spawn().ok()?;
    let input = format!("{object}\n");
    let mut stdin = child.stdin.take()?;
    // A handler that never reads its input must not stop the command.
    let writer = thread::spawn(move || {
        let _ = stdin.write_all(input.as_bytes());
    });
    let mut stdout = child.stdout.take()?;
    let (sender, receiver) = std::sync::mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = (&mut stdout).take(OUTPUT_BYTES + 1).read_to_end(&mut bytes);
        let _ = sender.send(bytes);
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if started.elapsed() < timeout => thread::sleep(Duration::from_millis(10)),
            _ => break None,
        }
    };
    // A descendant can keep the pipe open after the handler exits, so the
    // output must also arrive within the timeout.
    let output = status.and_then(|_| {
        receiver
            .recv_timeout(timeout.saturating_sub(started.elapsed()))
            .ok()
    });
    if output.is_none() {
        // The group holds the handler and every descendant that it started.
        if let Ok(group) = i32::try_from(child.id()) {
            // SAFETY: kill takes plain integers and has no memory effect.
            unsafe {
                libc::kill(-group, libc::SIGKILL);
            }
        }
    }
    let _ = child.wait();
    let _ = writer.join();
    let (status, output) = (status?, output?);
    let (member, chars) = member?;
    if !status.success() || output.len() as u64 > OUTPUT_BYTES {
        return None;
    }
    if output.iter().all(u8::is_ascii_whitespace) {
        return None;
    }
    // A repeated key would collapse to one member before the length check.
    let value = crate::strict_json::parse(&output).ok()?;
    let object = value.as_object()?;
    if object.len() != 1 {
        return None;
    }
    let text = object.get(member)?.as_str()?;
    let count = text.chars().count();
    (count <= chars && (member == "context" || count > 0)).then(|| text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload(value: Value) -> serde_json::Map<String, Value> {
        value.as_object().unwrap().clone()
    }

    #[test]
    fn the_object_maps_the_native_payload_of_claude_code() {
        let object = hook_object(
            Channel::ClaudeCode,
            "session-start",
            &payload(json!({"session_id": "s1", "cwd": "/w", "source": "fork", "model": "m"})),
        );
        assert_eq!(object["source"], "resume");
        assert_eq!(object["sessionId"], "s1");
        assert_eq!(object["model"], "m");
        assert_eq!(object["delegateId"], Value::Null);
        assert_eq!(object["paths"], json!([]));
        for (native, form) in [
            ("startup", json!("startup")),
            ("clear", json!("clear")),
            ("compact", json!("compact")),
            ("later", Value::Null),
        ] {
            let object = hook_object(
                Channel::ClaudeCode,
                "session-start",
                &payload(json!({"source": native})),
            );
            assert_eq!(object["source"], form, "{native}");
        }
        let write = hook_object(
            Channel::ClaudeCode,
            "after-write",
            &payload(json!({"cwd": "/w", "agent_id": "d1",
                            "tool_input": {"file_path": "notes/a.md"}})),
        );
        assert_eq!(write["paths"], json!(["/w/notes/a.md"]));
        assert_eq!(write["delegateId"], "d1");
        assert_eq!(write["source"], Value::Null);
        let notebook = hook_object(
            Channel::ClaudeCode,
            "after-write",
            &payload(json!({"cwd": "/w", "tool_input": {"notebook_path": "/n.ipynb"}})),
        );
        assert_eq!(notebook["paths"], json!(["/n.ipynb"]));
        let reply = hook_object(
            Channel::ClaudeCode,
            "reply",
            &payload(json!({"last_assistant_message": "done"})),
        );
        assert_eq!(reply["reply"], "done");
        assert_eq!(reply["model"], Value::Null);
    }

    #[test]
    fn a_claude_code_reply_takes_the_model_from_its_transcript() {
        let dir = tempfile::tempdir().unwrap();
        let session = dir.path().join("session.jsonl");
        let delegate = dir.path().join("agent.jsonl");
        let entry = |kind: &str, model: &str| {
            json!({"type": kind, "message": {"role": kind, "model": model}}).to_string()
        };
        std::fs::write(
            &session,
            [
                entry("assistant", "claude-old"),
                entry("assistant", "claude-opus-5-5"),
                entry("user", "not-a-model"),
                entry("assistant", "<synthetic>"),
                "{\"type\": \"assistant\", broken".to_owned(),
            ]
            .join("\n"),
        )
        .unwrap();
        std::fs::write(&delegate, entry("assistant", "claude-haiku-5-5")).unwrap();
        let session = session.to_str().unwrap();
        let delegate = delegate.to_str().unwrap();

        let reply = hook_object(
            Channel::ClaudeCode,
            "reply",
            &payload(json!({"transcript_path": session})),
        );
        assert_eq!(reply["model"], "claude-opus-5-5");
        let delegate_reply = hook_object(
            Channel::ClaudeCode,
            "delegate-reply",
            &payload(json!({"transcript_path": session, "agent_transcript_path": delegate})),
        );
        assert_eq!(delegate_reply["model"], "claude-haiku-5-5");
        // A model in the payload comes first, and only a reply event reads
        // the transcript.
        let named = hook_object(
            Channel::ClaudeCode,
            "reply",
            &payload(json!({"transcript_path": session, "model": "m"})),
        );
        assert_eq!(named["model"], "m");
        let prompt = hook_object(
            Channel::ClaudeCode,
            "prompt",
            &payload(json!({"transcript_path": session})),
        );
        assert_eq!(prompt["model"], Value::Null);
        let codex = hook_object(
            Channel::Codex,
            "reply",
            &payload(json!({"transcript_path": session})),
        );
        assert_eq!(codex["model"], Value::Null);
        let missing = hook_object(
            Channel::ClaudeCode,
            "reply",
            &payload(json!({"transcript_path": dir.path().join("absent").to_str().unwrap()})),
        );
        assert_eq!(missing["model"], Value::Null);
    }

    #[test]
    fn the_object_maps_the_native_payload_of_codex() {
        let patch = "*** Begin Patch\n*** Add File: notes/new.md\n+x\n*** Update File: src/a.rs\n\
                     @@\n-a\n+b\n*** Update File: old.md\n*** Move to: moved/new.md\n@@\n-c\n+d\n\
                     *** Delete File: gone.md\n*** Update File: /abs/z.md\n@@\n-e\n+f\n\
                     *** End Patch\n";
        let write = hook_object(
            Channel::Codex,
            "after-write",
            &payload(json!({"session_id": "s1", "cwd": "/w", "agent_id": "d1",
                            "tool_name": "apply_patch", "tool_input": {"command": patch},
                            "model": "gpt"})),
        );
        assert_eq!(
            write["paths"],
            json!([
                "/w/notes/new.md",
                "/w/src/a.rs",
                "/w/moved/new.md",
                "/abs/z.md"
            ])
        );
        assert_eq!(write["harness"], "codex");
        assert_eq!(write["delegateId"], "d1");
        assert_eq!(write["model"], "gpt");
        // A Claude Code payload names no patch, so Codex reads no file_path.
        let claude_style = hook_object(
            Channel::Codex,
            "after-write",
            &payload(json!({"cwd": "/w", "tool_input": {"file_path": "a.md"}})),
        );
        assert_eq!(claude_style["paths"], json!([]));
        let start = hook_object(
            Channel::Codex,
            "session-start",
            &payload(json!({"session_id": "s1", "cwd": "/w", "source": "clear"})),
        );
        assert_eq!(start["source"], "clear");
        let fork = hook_object(
            Channel::Codex,
            "session-start",
            &payload(json!({"source": "fork"})),
        );
        assert_eq!(fork["source"], "resume");
        let reply = hook_object(
            Channel::Codex,
            "delegate-reply",
            &payload(json!({"agent_id": "d2", "last_assistant_message": "ok"})),
        );
        assert_eq!(reply["reply"], "ok");
        assert_eq!(reply["delegateId"], "d2");
    }

    #[test]
    fn the_questions_of_each_harness_take_the_shape_of_the_form() {
        let input = json!({"tool_input": {"questions": [
            {"header": "Scope", "question": "Which scope?", "multiSelect": false, "id": "q1",
             "type": "choice",
             "options": [{"label": "All", "description": "Every file", "preview": "p"},
                         {"label": "One"}]},
            {"question": "Why?", "type": "text"}
        ]}});
        for channel in [Channel::ClaudeCode, Channel::Codex] {
            let object = hook_object(channel, "question", &payload(input.clone()));
            let preview = if channel == Channel::ClaudeCode {
                json!("p")
            } else {
                Value::Null
            };
            assert_eq!(
                object["questions"],
                json!([
                    {"header": "Scope", "question": "Which scope?", "options": [
                        {"label": "All", "description": "Every file", "preview": preview},
                        {"label": "One", "description": null, "preview": null}]},
                    {"header": null, "question": "Why?", "options": []}
                ]),
                "{channel:?}"
            );
            assert_eq!(object["texts"], Value::Null);
            assert_eq!(object["afterBlock"], Value::Null);
        }
        // A malformed question makes the field null, and another event has
        // no questions.
        let broken = hook_object(
            Channel::ClaudeCode,
            "question",
            &payload(json!({"tool_input": {"questions": [{"header": "h"}]}})),
        );
        assert_eq!(broken["questions"], Value::Null);
        let other = hook_object(Channel::ClaudeCode, "reply", &payload(input));
        assert_eq!(other["questions"], Value::Null);
    }

    #[test]
    fn a_block_joins_the_messages_after_ravels_line_in_each_native_form() {
        let messages = [
            ("a:one".to_owned(), "Fix the question.".to_owned()),
            ("b:two".to_owned(), "Shorter.".to_owned()),
        ];
        assert_eq!(
            block_message("question", &messages),
            "Ravel: an applied skill blocked this question.\n\na:one\nFix the question.\n\n\
             b:two\nShorter."
        );
        let reply = block_message("reply", &messages[..1]);
        assert!(reply.starts_with(REPLY_LINE), "{reply}");
        let parse = |text: String| -> Value { serde_json::from_str(&text).unwrap() };
        for channel in [Channel::ClaudeCode, Channel::Codex] {
            let denial = parse(native_block(
                channel,
                "question",
                &block_message("question", &messages),
            ));
            assert_eq!(denial["hookSpecificOutput"]["hookEventName"], "PreToolUse");
            assert_eq!(denial["hookSpecificOutput"]["permissionDecision"], "deny");
            assert_eq!(
                denial["hookSpecificOutput"]["permissionDecisionReason"],
                block_message("question", &messages)
            );
            let block = parse(native_block(
                channel,
                "reply",
                &block_message("reply", &messages),
            ));
            assert_eq!(
                block,
                json!({"decision": "block", "reason": block_message("reply", &messages)})
            );
        }
    }
}
