//! The texts of a turn and whether a block already acted in it, for the
//! event `reply` (docs/specs/skill-discovery.md, "The texts of a turn",
//! "Hooks on each harness" and "A block on Gemini CLI").
//!
//! No harness reports the texts of a turn in its payload, so each reader
//! takes them from the transcript that the payload names. A reader reads at
//! most the last [`TRANSCRIPT_BYTES`] of the transcript. When it cannot read
//! the transcript, or cannot find in that window the entry that the texts
//! follow, `texts` is `None`.

use std::io::{Read as _, Seek as _, SeekFrom};

use serde_json::{Map, Value};

use super::hook::REPLY_LINE;
use super::native::Channel;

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
    /// Whether a block already acted in the turn, or Ravel cannot rule one
    /// out.
    pub after_block: bool,
}

/// The turn of a native payload of `reply` on `channel`.
pub fn read(channel: Channel, payload: &Map<String, Value>) -> Turn {
    let active = payload.get("stop_hook_active") == Some(&Value::Bool(true));
    let lines = payload
        .get("transcript_path")
        .and_then(Value::as_str)
        .and_then(tail);
    match channel {
        Channel::ClaudeCode => Turn {
            texts: lines.and_then(|lines| claude_texts(&lines, payload)),
            after_block: active,
        },
        Channel::Codex => Turn {
            texts: lines.and_then(|lines| {
                let turn = payload.get("turn_id").and_then(Value::as_str)?;
                codex_texts(&lines, turn)
            }),
            after_block: active,
        },
        Channel::GeminiCli => {
            let prompt = payload.get("prompt").and_then(Value::as_str);
            match lines
                .zip(prompt)
                .and_then(|(lines, prompt)| gemini_turn(&lines, prompt))
            {
                Some((texts, blocked)) => Turn {
                    texts: Some(texts),
                    after_block: active || blocked,
                },
                // Without the transcript, Ravel cannot rule out an earlier
                // block, so no block acts.
                None => Turn {
                    texts: None,
                    after_block: true,
                },
            }
        }
        Channel::Prompt => Turn {
            texts: None,
            after_block: active,
        },
    }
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

/// The texts of a turn of Claude Code: the text blocks of the assistant
/// entries after the newest prompt of the human or the newest feedback of a
/// stop hook. A human prompt is a user entry with text and no `isMeta`. A
/// tool result is a user entry with `tool_result` blocks, and another
/// `isMeta` entry, such as the body of a skill, is no boundary either. An
/// assistant entry holds one content block, and a thinking block is no text.
/// Claude Code writes its transcript asynchronously, so
/// `last_assistant_message` ends the list when the transcript lacks it
/// (https://code.claude.com/docs/en/hooks, "Stop input").
fn claude_texts(lines: &[Value], payload: &Map<String, Value>) -> Option<Vec<String>> {
    let boundary = lines.iter().rposition(|entry| {
        if entry["type"] != "user" {
            return false;
        }
        let Some(text) = user_text(&entry["message"]["content"]) else {
            return false;
        };
        entry["isMeta"] != true || text.starts_with(CLAUDE_STOP_FEEDBACK)
    })?;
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
/// no message. The rollout also keeps an `agent_message` event of each text,
/// which holds no turn, so the reader takes only the `response_item` lines.
fn codex_texts(lines: &[Value], turn: &str) -> Option<Vec<String>> {
    let mut found = false;
    let mut texts = Vec::new();
    for line in lines {
        let item = &line["payload"];
        if line["type"] != "response_item"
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
    found.then_some(texts)
}

/// The texts of the turn of `prompt` in a transcript of Gemini CLI, and
/// whether a block record exists in it. `None` when the window holds no
/// prompt record (docs/specs/skill-discovery.md#a-block-on-gemini-cli).
///
/// The reader loads the records as Gemini CLI 0.71.1 loads them
/// (packages/core/src/services/chatRecordingService.ts, the reader of its
/// JSON Lines). A later record with the same `id` replaces the earlier one in
/// its place. `$rewindTo` removes its record and every later one, or every
/// record when it names none. `$patch` replaces the content of a record,
/// removes records and moves records to the end.
fn gemini_turn(lines: &[Value], prompt: &str) -> Option<(Vec<String>, bool)> {
    let records = gemini_records(lines);
    let is_user = |record: &Value| record["type"] == "user";
    let prompt_at = records.iter().rposition(|record| {
        is_user(record)
            && gemini_user_text(&record["content"])
                .is_some_and(|text| text.starts_with(prompt) && !text.starts_with(REPLY_LINE))
    })?;
    let after = &records[prompt_at + 1..];
    let block_at = after.iter().rposition(|record| {
        is_user(record)
            && gemini_user_text(&record["content"]).is_some_and(|text| text.starts_with(REPLY_LINE))
    });
    let start = block_at.map_or(0, |at| at + 1);
    let texts = after[start..]
        .iter()
        .filter(|record| record["type"] == "gemini")
        .map(|record| gemini_text(&record["content"]))
        .filter(|text| !text.is_empty())
        .collect();
    Some((texts, block_at.is_some()))
}

/// The message records of a transcript of Gemini CLI, in their order, after
/// each replacement, patch and rewind.
fn gemini_records(lines: &[Value]) -> Vec<Value> {
    let mut records: Vec<(String, Value)> = Vec::new();
    let position =
        |records: &[(String, Value)], id: &str| records.iter().position(|(other, _)| other == id);
    for line in lines {
        if let Some(rewind) = line.get("$rewindTo") {
            let at = rewind.as_str().and_then(|id| position(&records, id));
            records.truncate(at.unwrap_or(0));
        } else if let Some(patch) = line.get("$patch") {
            let mut patches: Vec<&Value> = vec![patch];
            patches.extend(patch["updates"].as_array().into_iter().flatten());
            for patch in patches {
                if let Some(id) = patch["id"].as_str()
                    && let Some(content) = patch.get("content")
                    && let Some(at) = position(&records, id)
                {
                    records[at].1["content"] = content.clone();
                }
            }
            for id in patch["removeIds"].as_array().into_iter().flatten() {
                if let Some(at) = id.as_str().and_then(|id| position(&records, id)) {
                    records.remove(at);
                }
            }
            if let Some(order) = patch["orderIds"].as_array() {
                let mut moved = Vec::new();
                for id in order.iter().filter_map(Value::as_str) {
                    if let Some(at) = position(&records, id) {
                        moved.push(records.remove(at));
                    }
                }
                records.extend(moved);
            }
        } else if let Some(id) = line.get("id").and_then(Value::as_str) {
            match position(&records, id) {
                Some(at) => records[at].1 = line.clone(),
                None => records.push((id.to_owned(), line.clone())),
            }
        }
    }
    records.into_iter().map(|(_, record)| record).collect()
}

/// The text of the content of a user record of Gemini CLI, as `partToString`
/// joins the text of each part. A record with a `functionResponse` part
/// holds the response of a tool, so it gives `None`.
fn gemini_user_text(content: &Value) -> Option<String> {
    if let Some(parts) = content.as_array()
        && parts
            .iter()
            .any(|part| part.get("functionResponse").is_some())
    {
        return None;
    }
    Some(gemini_text(content))
}

/// The text of a content of Gemini CLI: a string, or the joined text of each
/// part.
fn gemini_text(content: &Value) -> String {
    match content {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part["text"].as_str())
            .collect(),
        _ => String::new(),
    }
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
        );
        assert_eq!(texts.unwrap(), ["First, a look.", "Done."]);

        // The transcript lags: the payload's last text ends the list.
        let lagging = claude_texts(
            &entries[..8],
            &payload(json!({"last_assistant_message": "Done."})),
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
        );
        assert_eq!(texts.unwrap(), ["One.", "Two."]);

        // A window without a prompt gives no texts.
        assert_eq!(claude_texts(&entries[3..6], &payload(json!({}))), None);
    }

    fn codex_message(turn: &str, role: &str, kind: &str, text: &str) -> Value {
        json!({"timestamp": "t", "type": "response_item", "payload": {
            "type": "message", "role": role, "content": [{"type": kind, "text": text}],
            "phase": "commentary",
            "internal_chat_message_metadata_passthrough": {"turn_id": turn}}})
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
            codex_texts(&entries, "t1").unwrap(),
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
        assert_eq!(codex_texts(&blocked, "t1").unwrap(), ["Corrected."]);
        assert_eq!(codex_texts(&entries, "t9"), None);
    }

    fn gemini_record(id: &str, kind: &str, content: Value) -> Value {
        json!({"id": id, "timestamp": "t", "type": kind, "content": content})
    }

    #[test]
    fn gemini_cli_finds_the_prompt_record_and_each_block_record() {
        let prompt = "Do the work.";
        let base = lines(&[
            json!({"sessionId": "s", "projectHash": "p", "kind": "main"}),
            gemini_record("u0", "user", json!([{"text": REPLY_LINE}])),
            gemini_record(
                "u1",
                "user",
                json!([{"text": prompt}, {"text": "<hook context>"}]),
            ),
            gemini_record("g1", "gemini", json!("")),
            gemini_record("g1", "gemini", json!("First, a look.")),
            gemini_record("r1", "user", json!([{"functionResponse": {"name": "ls"}}])),
            gemini_record("g2", "gemini", json!("Done.")),
        ]);
        // A record with Ravel's line before the prompt record belongs to an
        // earlier turn.
        assert_eq!(
            gemini_turn(&base, prompt).unwrap(),
            (vec!["First, a look.".to_owned(), "Done.".to_owned()], false)
        );
        // A block record after the prompt record: the texts follow it, also
        // when the correction calls a tool.
        let mut blocked = base.clone();
        blocked.push(gemini_record(
            "u2",
            "user",
            json!([{"text": format!("{REPLY_LINE}\n\na:b\nFix.")}]),
        ));
        blocked.push(gemini_record("g3", "gemini", json!("Looking again.")));
        blocked.push(gemini_record(
            "r2",
            "user",
            json!([{"functionResponse": {"name": "ls"}}]),
        ));
        blocked.push(gemini_record("g4", "gemini", json!("Corrected.")));
        assert_eq!(
            gemini_turn(&blocked, prompt).unwrap(),
            (
                vec!["Looking again.".to_owned(), "Corrected.".to_owned()],
                true
            )
        );
        // A patch changes a content, and a rewind removes records.
        let mut patched = base.clone();
        patched.push(json!({"$patch": {"id": "g2", "content": [{"text": "Done, patched."}]}}));
        assert_eq!(
            gemini_turn(&patched, prompt).unwrap().0[1],
            "Done, patched."
        );
        let mut rewound = base.clone();
        rewound.push(json!({"$rewindTo": "u1"}));
        assert_eq!(gemini_turn(&rewound, prompt), None);
        assert_eq!(gemini_turn(&base, "Another prompt."), None);
    }

    #[test]
    fn a_missing_transcript_gives_no_texts_and_on_gemini_cli_rules_out_no_block() {
        let missing = payload(json!({"transcript_path": "/absent/t.jsonl", "prompt": "p",
                                     "turn_id": "t1", "stop_hook_active": false}));
        for channel in [Channel::ClaudeCode, Channel::Codex] {
            assert_eq!(
                read(channel, &missing),
                Turn {
                    texts: None,
                    after_block: false
                },
                "{channel:?}"
            );
        }
        assert_eq!(
            read(Channel::GeminiCli, &missing),
            Turn {
                texts: None,
                after_block: true
            }
        );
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
