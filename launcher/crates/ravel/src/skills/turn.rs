//! The texts of a turn and whether a block already acted in it, for the
//! event `reply` (docs/specs/skill-discovery.md, "The texts of a turn",
//! "Hooks on each harness").
//!
//! Claude Code and Codex name a transcript. The OpenCode plugin supplies
//! its evidence directly to the hook command. A transcript reader reads at
//! most the last [`TRANSCRIPT_BYTES`] of the transcript. When it cannot read
//! the transcript, or cannot find in that window the entry that the texts
//! follow, `texts` is `None`.

use std::collections::HashMap;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::time::{Duration, Instant};

use serde_json::{Map, Value};

use super::native::Channel;
use super::turn_state::Boundary;

/// The bytes at the end of a transcript that a reader reads.
pub const TRANSCRIPT_BYTES: u64 = 8 * 1024 * 1024;

/// The prefix of the user entry in which Claude Code records the reason of
/// a block of `Stop`. The 2.1.322 bundle builds that entry with `isMeta`
/// `true` and the content `"Stop hook feedback: " + reason`.
const CLAUDE_STOP_FEEDBACK: &str = "Stop hook feedback:";

/// The opening of each text of a hook prompt of Codex, which records the
/// reason of a block of `Stop` (codex-rs/protocol/src/items.rs,
/// `build_hook_prompt_message`, at rust-v0.172.0).
const CODEX_HOOK_PROMPT: &str = "<hook_prompt";

/// What `reply` knows about its turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    /// Each text that the model showed the human in the turn, after the
    /// newest block, or `None` when Ravel cannot read them.
    pub texts: Option<Vec<String>>,
    /// Whether the harness reports an earlier block in this turn.
    pub after_block: bool,
}

/// The turn of a native payload of `reply` on `channel`.
pub fn read(channel: Channel, payload: &Map<String, Value>, boundary: Option<Boundary>) -> Turn {
    let (prompts, blocked) = match boundary {
        Some(Boundary::Lost) => {
            return Turn {
                texts: None,
                after_block: true,
            };
        }
        Some(Boundary::Known { prompts, blocked }) => (Some(prompts), blocked),
        None => (None, false),
    };
    let after_block = blocked || payload.get("stop_hook_active") == Some(&Value::Bool(true));
    let lines = payload
        .get("transcript_path")
        .and_then(Value::as_str)
        .and_then(tail);
    let texts = lines.and_then(|lines| match channel {
        Channel::ClaudeCode => {
            // A recorded block reset the count. With only a native block
            // flag the count still includes the opening prompt.
            let prompts = if after_block && !blocked {
                prompts.map(|n| n.saturating_sub(1))
            } else {
                prompts
            };
            claude_texts(&lines, payload, prompts, after_block)
        }
        Channel::Codex => codex_texts(&lines, payload.get("turn_id")?.as_str()?, after_block),
        Channel::Prompt | Channel::OpenCode => None,
    });
    Turn { texts, after_block }
}

/// The JSON objects on the lines of the last [`TRANSCRIPT_BYTES`] of the file
/// at `path`. A window that begins inside a line drops that line. A line
/// that does not parse counts as no entry.
fn tail(path: &str) -> Option<Vec<Value>> {
    let mut file = std::fs::File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    let start = length.saturating_sub(TRANSCRIPT_BYTES);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::new();
    file.take(TRANSCRIPT_BYTES).read_to_end(&mut bytes).ok()?;
    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    if start > 0 {
        let first = text.find('\n').map_or(text.len(), |end| end + 1);
        text.drain(..first);
    }
    Some(
        text.lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter(Value::is_object)
            .collect(),
    )
}

pub enum ChildActivity {
    Started,
    Completed,
    Interrupted,
}

// Codex 0.172.0 can record a spawn before SubagentStart, and an
// interruption without SubagentStop. Keep the latest activity per child.
// See docs/skill-discovery-design-evidence.md#direct-codex-child-trial.
pub fn codex_activity(payload: &Value) -> HashMap<String, ChildActivity> {
    payload["transcript_path"]
        .as_str()
        .and_then(tail)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|line| {
            let event = &line["payload"];
            let item = &event["item"];
            if line["type"] != "event_msg"
                || event["type"] != "item_completed"
                || event["thread_id"] != payload["session_id"]
                || event["turn_id"] != payload["turn_id"]
                || item["type"] != "SubAgentActivity"
            {
                return None;
            }
            let activity = match item["kind"].as_str()? {
                "started" => ChildActivity::Started,
                "completed" => ChildActivity::Completed,
                "interrupted" => ChildActivity::Interrupted,
                _ => return None,
            };
            Some((item["agent_thread_id"].as_str()?.to_owned(), activity))
        })
        .collect()
}

// Claude Code 2.1.322 can append the evidence after the callback. Wait
// outside the turn lock and reparse only on growth, within the hook slack.
// See docs/skill-discovery-design-evidence.md#direct-claude-code-settlement.
fn after_flush<T>(path: &str, mut read: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = Instant::now() + Duration::from_millis(500);
    let mut previous = None;
    loop {
        let length = std::fs::metadata(path).ok().map(|m| m.len());
        if length != previous {
            if let Some(value) = read() {
                return Some(value);
            }
            previous = length;
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

// Claude Code 2.1.322, docs/skill-discovery-design-evidence.md#direct-claude-code-child-trial.
// UserPromptSubmit also carries background messages. Never classify human
// input by the appearance of its text alone.
pub fn claude_notification(payload: &Value) -> bool {
    let Some(text) = payload["prompt"].as_str() else {
        return false;
    };
    if !text.starts_with("<agent-message ")
        && !text.starts_with("Background agent \"")
        && !text.starts_with("<task-notification>")
    {
        return false;
    }
    let Some(path) = payload["transcript_path"].as_str() else {
        return false;
    };
    if ["session_id", "prompt_id"]
        .iter()
        .any(|key| payload[*key].as_str().is_none_or(str::is_empty))
    {
        return false;
    }
    after_flush(path, || {
        let entries = tail(path)?;
        if let Some(entry) = origin(&entries, payload) {
            return Some(matches_notice(entry, text));
        }
        // Human input runs this hook on submission, before any dequeue.
        // A notification runs it on dequeue, before its origin is written.
        // Only accept the latest pair, never one from an earlier exchange.
        let mut queue = entries
            .iter()
            .rev()
            .take_while(|e| e["type"] != "user" && e["type"] != "assistant")
            .filter(|e| e["type"] == "queue-operation" && e["sessionId"] == payload["session_id"]);
        let take = queue.next()?;
        let put = queue.next()?;
        (take["operation"] == "dequeue" && put["operation"] == "enqueue" && put["content"] == text)
            .then_some(true)
    })
    .unwrap_or(false)
}

fn matches_notice(entry: &Value, text: &str) -> bool {
    let origin = &entry["origin"];
    match origin["kind"].as_str() {
        Some("task-notification") => entry["message"]["content"] == text,
        Some("peer") if origin["handback"] == true => {
            let (Some(id), Some(body)) = (origin["from"].as_str(), origin["body"].as_str()) else {
                return false;
            };
            origin["senderTaskId"] == id
                && text == format!("<agent-message from=\"{id}\">\n{body}\n</agent-message>")
        }
        _ => false,
    }
}

pub fn claude_origin(payload: &Value) -> Option<Value> {
    let entries = tail(payload["transcript_path"].as_str()?)?;
    origin(&entries, payload).cloned()
}

fn origin<'a>(entries: &'a [Value], payload: &Value) -> Option<&'a Value> {
    let id = payload["prompt_id"].as_str().filter(|id| !id.is_empty())?;
    let session = payload["session_id"].as_str()?;
    entries.iter().rev().find(|e| {
        e["type"] == "user"
            && e["sessionId"] == session
            && e["promptId"] == id
            && e["promptSource"] == "system"
            && !e["origin"].is_null()
    })
}

// The native stop can omit text because the answer was a tool input.
// Require a successful result for that exact call in this agent's history.
pub fn claude_handback(payload: &Value) -> Option<String> {
    let agent = payload["agent_id"].as_str()?;
    let session = payload["session_id"].as_str()?;
    let path = payload["agent_transcript_path"].as_str()?;
    after_flush(path, || handback(&tail(path)?, session, agent))
}

fn handback(entries: &[Value], session: &str, agent: &str) -> Option<String> {
    let mut history = entries.iter().rev().filter(|e| {
        e["agentId"] == agent
            && e["sessionId"] == session
            && matches!(e["type"].as_str(), Some("assistant" | "user"))
    });
    let result = history.next()?;
    let call = history.next()?;
    if result["type"] != "user"
        || result["toolUseResult"]["success"] != true
        || call["type"] != "assistant"
    {
        return None;
    }
    let tool = call["message"]["content"]
        .as_array()?
        .iter()
        .find(|t| t["type"] == "tool_use" && t["name"] == "SubagentHandback")?;
    let id = tool["id"].as_str()?;
    result["message"]["content"]
        .as_array()?
        .iter()
        .find(|r| r["type"] == "tool_result" && r["tool_use_id"] == id && r["is_error"] != true)?;
    Some(tool["input"]["message"].as_str()?.to_owned())
}

/// The texts of a turn of Claude Code: the text blocks of the assistant
/// entries after the opening prompt of the turn or the newest feedback of a
/// stop hook. A human prompt is a user entry with text and no `isMeta`. A
/// tool result is a user entry with `tool_result` blocks, and another
/// `isMeta` entry, such as the body of a skill, is no boundary either. An
/// assistant entry holds one content block, and a thinking block is no text.
/// Claude Code writes its transcript asynchronously, so
/// `last_assistant_message` ends the list when the transcript lacks it
/// (https://code.claude.com/docs/en/hooks, "Stop input").
fn claude_texts(
    lines: &[Value],
    payload: &Map<String, Value>,
    prompts: Option<usize>,
    blocked: bool,
) -> Option<Vec<String>> {
    let mut remaining = prompts.unwrap_or(1);
    let boundary = lines.iter().rposition(|entry| {
        // Claude Code 2.1.322 records its summary as a user message.
        // See docs/skill-discovery-design-evidence.md#direct-claude-code-pending-write-trial.
        if entry["type"] != "user"
            || entry["isCompactSummary"] == true
            || entry["origin"]["kind"] == "task-notification"
        {
            return false;
        }
        let Some(text) = user_text(&entry["message"]["content"]) else {
            return false;
        };
        if entry["isMeta"] == true {
            return text.starts_with(CLAUDE_STOP_FEEDBACK);
        }
        if remaining == 0 {
            return true;
        }
        remaining -= 1;
        !blocked && remaining == 0
    })?;
    // Never borrow feedback from a previous turn if the current one
    // has not reached the transcript yet.
    if blocked && lines[boundary]["isMeta"] != true {
        return None;
    }
    let mut texts: Vec<(Option<&str>, String)> = Vec::new();
    for entry in &lines[boundary + 1..] {
        if entry["type"] != "assistant" {
            continue;
        }
        let id = entry["message"]["id"].as_str();
        for block in entry["message"]["content"]
            .as_array()
            .map_or(&[][..], Vec::as_slice)
        {
            if block["type"] == "text"
                && let Some(text) = block["text"].as_str()
            {
                texts.push((id, text.to_owned()));
            }
        }
    }
    let last = payload
        .get("last_assistant_message")
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty());
    if let Some(last) = last {
        // One message can hold several text blocks, and the payload can join
        // them, so the last message counts whole.
        let id = texts.last().and_then(|(id, _)| *id);
        let message: Vec<&str> = texts
            .iter()
            .rev()
            .take_while(|(other, _)| id.is_some() && *other == id)
            .map(|(_, text)| text.as_str())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let present = texts.last().is_some_and(|(_, text)| text == last)
            || message.join("\n\n") == last
            || message.concat() == last;
        if !present {
            texts.push((None, last.to_owned()));
        }
    }
    Some(texts.into_iter().map(|(_, text)| text).collect())
}

/// The text of a user entry of Claude Code: its string content, or its text
/// blocks. A content with a `tool_result` block gives `None`.
fn user_text(content: &Value) -> Option<String> {
    if let Some(text) = content.as_str() {
        return Some(text.to_owned());
    }
    let blocks = content.as_array()?;
    if blocks.iter().any(|block| block["type"] == "tool_result") {
        return None;
    }
    let texts: Vec<&str> = blocks
        .iter()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .collect();
    (!texts.is_empty()).then(|| texts.concat())
}

/// The texts of the turn `turn` in a rollout of Codex: the `output_text` of
/// each assistant message of the turn, in every phase, after the last hook
/// prompt of the turn. Codex stamps each recorded item with its turn in
/// `internal_chat_message_metadata_passthrough.turn_id`, and the payload of
/// `Stop` names the same turn (codex-rs/core/src/session/mod.rs and
/// codex-rs/core/src/hook_runtime.rs at rust-v0.172.0). A reasoning item is
/// no message. A local summary can have the same turn and phase as a visible
/// answer. Codex marks it on the envelope:
/// https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/history/src/lib.rs#L187-L189
fn codex_texts(lines: &[Value], turn: &str, blocked: bool) -> Option<Vec<String>> {
    let mut feedback = false;
    let mut found = false;
    let mut texts = Vec::new();
    for line in lines {
        let item = &line["payload"];
        if line["type"] != "response_item"
            || line["metadata"]["compaction_output"] == true
            || item["type"] != "message"
            || item["internal_chat_message_metadata_passthrough"]["turn_id"] != turn
        {
            continue;
        }
        found = true;
        let content = item["content"].as_array().map_or(&[][..], Vec::as_slice);
        match item["role"].as_str() {
            Some("user")
                if !content.is_empty()
                    && content.iter().all(|part| {
                        part["type"] == "input_text"
                            && part["text"]
                                .as_str()
                                .is_some_and(|text| text.starts_with(CODEX_HOOK_PROMPT))
                    }) =>
            {
                feedback = true;
                texts.clear();
            }
            Some("assistant") => {
                let text: String = content
                    .iter()
                    .filter(|part| part["type"] == "output_text")
                    .filter_map(|part| part["text"].as_str())
                    .collect();
                if !text.is_empty() {
                    texts.push(text);
                }
            }
            _ => {}
        }
    }
    (found && (!blocked || feedback)).then_some(texts)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn lines(entries: &[Value]) -> Vec<Value> {
        entries.to_vec()
    }

    fn payload(value: Value) -> Map<String, Value> {
        value.as_object().unwrap().clone()
    }

    fn user(content: Value) -> Value {
        json!({"type": "user", "message": {"role": "user", "content": content}})
    }

    fn assistant(id: &str, block: Value) -> Value {
        json!({"type": "assistant", "message": {"id": id, "role": "assistant", "content": [block]}})
    }

    fn text(text: &str) -> Value {
        json!({"type": "text", "text": text})
    }

    #[test]
    fn claude_code_takes_the_texts_after_the_newest_prompt_or_stop_feedback() {
        let entries = lines(&[
            user(json!("An earlier prompt.")),
            assistant("m0", text("Old.")),
            user(json!("Do the work.")),
            assistant("m1", json!({"type": "thinking", "thinking": "hidden"})),
            assistant("m1", text("First, a look.")),
            assistant(
                "m1",
                json!({"type": "tool_use", "id": "t1", "name": "Bash"}),
            ),
            user(json!([{"type": "tool_result", "tool_use_id": "t1", "content": "ok"}])),
            json!({"type": "user", "isMeta": true,
                   "message": {"role": "user", "content": "Base directory for this skill"}}),
            assistant("m2", text("Done.")),
        ]);
        let texts = claude_texts(
            &entries,
            &payload(json!({"last_assistant_message": "Done."})),
            None,
            false,
        );
        assert_eq!(texts.unwrap(), ["First, a look.", "Done."]);

        // The transcript lags: the payload's last text ends the list.
        let lagging = claude_texts(
            &entries[..8],
            &payload(json!({"last_assistant_message": "Done."})),
            None,
            false,
        );
        assert_eq!(lagging.unwrap(), ["First, a look.", "Done."]);

        // After a block, the texts follow the feedback of the stop hook.
        let mut blocked = entries.clone();
        blocked.push(
            json!({"type": "user", "isMeta": true, "message": {"role": "user",
            "content": "Stop hook feedback: Ravel: an applied skill held the end of this turn."}}),
        );
        blocked.push(assistant("m3", text("Corrected.")));
        let texts = claude_texts(
            &blocked,
            &payload(json!({"last_assistant_message": "Corrected."})),
            None,
            false,
        );
        assert_eq!(texts.unwrap(), ["Corrected."]);

        // A message with two text blocks, which the payload joins, gains no
        // second copy.
        let joined = lines(&[
            user(json!([{"type": "text", "text": "Go."}])),
            assistant("m4", text("One.")),
            assistant("m4", text("Two.")),
        ]);
        let texts = claude_texts(
            &joined,
            &payload(json!({"last_assistant_message": "One.\n\nTwo."})),
            None,
            false,
        );
        assert_eq!(texts.unwrap(), ["One.", "Two."]);

        // A window without a prompt gives no texts.
        assert_eq!(
            claude_texts(&entries[3..6], &payload(json!({})), None, false),
            None
        );
    }

    #[test]
    fn claude_summary_preserves_the_open_turn_and_its_correction() {
        let mut summary = user(json!("This session is being continued"));
        summary["isCompactSummary"] = json!(true);
        let mut feedback = user(json!("Stop hook feedback: please write"));
        feedback["isMeta"] = json!(true);
        let mut entries = [
            user(json!("Go")),
            assistant("one", text("Ready")),
            feedback,
            assistant("two", text("Writing")),
            summary,
            assistant("three", text("Finished")),
        ];
        let stop = payload(json!({"last_assistant_message": "Finished"}));
        assert_eq!(
            claude_texts(&entries, &stop, Some(0), true).unwrap(),
            ["Writing", "Finished"]
        );
        entries[2] = user(json!("Continue"));
        assert_eq!(
            claude_texts(&entries, &stop, Some(2), false).unwrap(),
            ["Ready", "Writing", "Finished"]
        );
        entries[4]
            .as_object_mut()
            .unwrap()
            .remove("isCompactSummary");
        assert_eq!(claude_texts(&entries, &stop, Some(0), true), None);
        assert_eq!(
            claude_texts(&entries, &stop, Some(1), false).unwrap(),
            ["Finished"]
        );
    }

    fn codex_message(turn: &str, role: &str, kind: &str, text: &str) -> Value {
        json!({"timestamp": "t", "type": "response_item", "payload": {
            "type": "message", "role": role, "content": [{"type": kind, "text": text}],
            "phase": "commentary",
            "internal_chat_message_metadata_passthrough": {"turn_id": turn}}})
    }

    #[test]
    fn codex_excludes_compaction_output_between_visible_correction_texts() {
        let mut summary = codex_message("t1", "assistant", "output_text", "Summary.");
        summary["payload"]["phase"] = json!("final_answer");
        summary["metadata"] = json!({"compaction_output": true});
        let entries = [
            codex_message("t1", "assistant", "output_text", "Copper"),
            codex_message(
                "t1",
                "user",
                "input_text",
                "<hook_prompt>Correct.</hook_prompt>",
            ),
            codex_message("t1", "assistant", "output_text", "Silver"),
            summary,
            json!({"type": "compacted", "payload": {"message": "Summary."}}),
            codex_message("t1", "assistant", "output_text", "Gold"),
        ];
        assert_eq!(
            codex_texts(&entries, "t1", true).unwrap(),
            ["Silver", "Gold"]
        );
    }

    #[test]
    fn codex_takes_the_messages_of_the_turn_after_its_last_hook_prompt() {
        let entries = lines(&[
            codex_message("t0", "assistant", "output_text", "Old."),
            json!({"timestamp": "t", "type": "event_msg",
                   "payload": {"type": "task_started", "turn_id": "t1"}}),
            codex_message("t1", "user", "input_text", "Do the work."),
            json!({"timestamp": "t", "type": "response_item", "payload": {"type": "reasoning",
                   "summary": [{"type": "summary_text", "text": "hidden"}],
                   "internal_chat_message_metadata_passthrough": {"turn_id": "t1"}}}),
            codex_message("t1", "assistant", "output_text", "First, a look."),
            json!({"timestamp": "t", "type": "event_msg",
                   "payload": {"type": "agent_message", "message": "First, a look."}}),
            codex_message("t1", "assistant", "output_text", "Done."),
        ]);
        assert_eq!(
            codex_texts(&entries, "t1", false).unwrap(),
            ["First, a look.", "Done."]
        );
        let mut blocked = entries.clone();
        blocked.push(codex_message(
            "t1",
            "user",
            "input_text",
            "<hook_prompt hook_run_id=\"h\">Ravel: an applied skill held the end of this turn.</hook_prompt>",
        ));
        blocked.push(codex_message(
            "t1",
            "assistant",
            "output_text",
            "Corrected.",
        ));
        assert_eq!(codex_texts(&blocked, "t1", true).unwrap(), ["Corrected."]);
        assert_eq!(codex_texts(&entries, "t9", false), None);
    }

    #[test]
    fn a_missing_transcript_gives_no_texts() {
        let missing = payload(json!({"transcript_path": "/absent/t.jsonl", "prompt": "p",
                                     "turn_id": "t1", "stop_hook_active": false}));
        for channel in [Channel::ClaudeCode, Channel::Codex] {
            assert_eq!(
                read(channel, &missing, None),
                Turn {
                    texts: None,
                    after_block: false
                },
                "{channel:?}"
            );
        }
    }

    #[test]
    fn the_window_drops_the_line_that_it_cuts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.jsonl");
        let filler = format!("{{\"pad\":\"{}\"}}\n", "x".repeat(1024));
        let mut text = String::new();
        while (text.len() as u64) < TRANSCRIPT_BYTES + 10 {
            text.push_str(&filler);
        }
        text.push_str("{\"last\":true}\n");
        std::fs::write(&path, &text).unwrap();
        let lines = tail(path.to_str().unwrap()).unwrap();
        assert_eq!(lines.last().unwrap()["last"], true);
        assert!(
            lines
                .iter()
                .all(|line| line.get("pad").is_some() || line.get("last").is_some())
        );
        assert!((lines.len() as u64) < TRANSCRIPT_BYTES / 1024 + 2);
    }
}
