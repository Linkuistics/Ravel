//! Direct adapters invoke a new command for each native event. Serialize
//! admission and settlement, but release the lock while skill programs run.
//! Keep counts and digests here. Visible text stays in the native transcript.
use std::collections::{HashMap, HashSet, VecDeque};
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read as _, Seek as _, Write as _};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::delivery::SkillDelivery;
use super::native::Channel;
use super::snapshot::hex;
use super::turn::ChildActivity;
use crate::private_directory::PrivateDirectory;

pub const VARIABLE: &str = "RAVEL_TURN_STATE";

pub fn needed(delivery: &SkillDelivery) -> bool {
    matches!(delivery.channel, Channel::ClaudeCode | Channel::Codex)
        && delivery
            .hooks
            .iter()
            .any(|h| matches!(h.event, "reply" | "after-write" | "delegate-reply"))
}

pub fn install(env: &mut Vec<(OsString, OsString)>) -> io::Result<PrivateDirectory> {
    let dir = PrivateDirectory::for_job("ravel-turn-", "turn")?;
    let initial = dir.path().join("new");
    let file = File::options()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&initial)?;
    serde_json::to_writer(&file, &State::default())?;
    let path = dir.path().join(identity(&file)?);
    std::fs::rename(initial, &path)?;
    env.push((VARIABLE.into(), path.into_os_string()));
    Ok(dir)
}

fn identity(file: &File) -> io::Result<String> {
    let meta = file.metadata()?;
    if !meta.is_file() || meta.nlink() != 1 || meta.mode() & 0o077 != 0 {
        return Err(io::Error::other("invalid private turn file"));
    }
    Ok(format!("{}-{}", meta.dev(), meta.ino()))
}

// A corrupt or incomplete record cannot establish a new allowance.
const MAX_STATE_BYTES: u64 = 1024 * 1024;

struct Locked {
    file: File,
    state: State,
}

impl Locked {
    fn open(path: &Path) -> io::Result<Self> {
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("missing turn directory"))?;
        if !parent.symlink_metadata()?.is_dir() {
            return Err(io::Error::other("turn directory replaced"));
        }
        let mut file = File::options()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path)?;
        if path.file_name() != Some(identity(&file)?.as_ref()) {
            return Err(io::Error::other("turn file replaced"));
        }
        // https://doc.rust-lang.org/std/fs/struct.File.html#method.lock
        file.lock()?;
        if file.metadata()?.len() > MAX_STATE_BYTES {
            return Err(io::Error::other("private turn state exceeds its limit"));
        }
        let state = serde_json::from_reader((&mut file).take(MAX_STATE_BYTES))?;
        Ok(Self { file, state })
    }

    fn save(mut self) -> io::Result<()> {
        let data = serde_json::to_vec(&self.state)?;
        if data.len() as u64 > MAX_STATE_BYTES {
            return Err(io::Error::other("private turn state exceeds its limit"));
        }
        self.file.rewind()?;
        self.file.set_len(0)?;
        self.file.write_all(&data)?;
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub enum Boundary {
    Lost,
    Known { prompts: usize, blocked: bool },
}

// Require the complete record, including the allowance, on recovery.
// https://serde.rs/derive.html
#[derive(Default, Serialize, Deserialize)]
struct State {
    generation: u64,
    turn: MainTurn,
    writes: VecDeque<String>,
    #[serde(default)]
    completed_children: VecDeque<String>,
}

#[derive(Default, Serialize, Deserialize)]
struct MainTurn {
    session: String,
    open: bool,
    prompts: usize,
    blocked: bool,
    children: HashSet<String>,
    #[serde(default)]
    codex_turn: Option<String>,
    // Agent digest to child assignment digest. An interruption names only the agent.
    #[serde(default)]
    codex_pending: HashMap<String, String>,
    // Child ID digest to the digest of its expected cancellation notice.
    #[serde(default)]
    background: HashMap<String, String>,
    checking: String,
    // A queued Claude prompt has already run its handlers under the old ID.
    queued_after: Option<(String, usize)>,
}

impl State {
    // Claude Code 2.1.322 can wake the parent on cancellation without
    // SubagentStop. An empty task list alone does not establish cancellation.
    // See docs/skill-discovery-design-evidence.md#direct-claude-code-child-trial.
    fn reconcile_background(&mut self, payload: &Value) {
        let Some(tasks) = payload["background_tasks"].as_array() else {
            return;
        };
        let mut active = Vec::new();
        for task in tasks.iter().filter(|task| task["type"] == "subagent") {
            let Some(id) = task["id"].as_str() else {
                return;
            };
            let key = child_key(&self.turn.session, id);
            if self.turn.children.contains(&key)
                && let Some(description) = task["description"].as_str()
            {
                let notice = format!("Background agent \"{description}\" was stopped by the user.");
                self.turn
                    .background
                    .insert(key.clone(), hex(&Sha256::digest(notice)));
            }
            active.push(key);
        }
        if self.turn.background.keys().all(|key| active.contains(key)) {
            return;
        }
        let Some(entry) = super::turn::claude_origin(payload) else {
            return;
        };
        if entry["origin"]["kind"] != "task-notification" {
            return;
        }
        let Some(text) = entry["message"]["content"].as_str() else {
            return;
        };
        // The panel stops one specific agent. The stop-all shortcut
        // instead names the agent by its description.
        if let Some(id) = killed_task(text) {
            let key = child_key(&self.turn.session, id);
            if self.turn.background.contains_key(&key) && !active.contains(&key) {
                self.child(key, false);
            }
            return;
        }
        let digest = hex(&Sha256::digest(text));
        let mut candidates = self
            .turn
            .background
            .iter()
            .filter(|(id, expected)| **expected == digest && !active.contains(id));
        if let Some((key, _)) = candidates.next()
            && candidates.next().is_none()
        {
            let key = key.clone();
            self.child(key, false);
        }
    }

    fn admit(&mut self, session: String, codex_turn: Option<String>) {
        if !self.turn.open
            || self.turn.session != session
            || matches!((&self.turn.codex_turn, &codex_turn), (Some(old), Some(new)) if old != new)
        {
            self.turn = MainTurn {
                session,
                codex_turn,
                open: true,
                ..MainTurn::default()
            };
        }
        self.turn.prompts = self.turn.prompts.saturating_add(1);
        self.generation = self.generation.saturating_add(1);
    }

    fn first_write(&mut self, payload: &Value, call: &str) -> bool {
        let key = hex(&Sha256::digest(
            json!([payload["session_id"], payload["agent_id"], call]).to_string(),
        ));
        if self.writes.contains(&key) {
            return false;
        }
        if self.writes.len() >= 1024 {
            self.writes.pop_front();
        }
        self.writes.push_back(key);
        true
    }

    // Codex reuses the child for later assignments. Each has its own
    // turn, and only the first gets a start. A cancelled turn is final too.
    // https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/hook_runtime.rs#L135-L161
    fn codex_child(&mut self, child: &str, turn: &str, starting: bool, session: &str) -> bool {
        let key = hex(&Sha256::digest(json!([session, child, turn]).to_string()));
        if self.completed_children.contains(&key) {
            return false;
        }
        let agent = hex(&Sha256::digest(child));
        if self.turn.open && self.turn.session == session {
            if starting {
                if self.turn.codex_pending.contains_key(&agent) {
                    return false;
                }
                self.turn.codex_pending.insert(agent, key);
                self.generation = self.generation.saturating_add(1);
                return true;
            }
            if self.turn.codex_pending.get(&agent) == Some(&key) {
                self.turn.codex_pending.remove(&agent);
            }
            self.generation = self.generation.saturating_add(1);
        }
        if !starting {
            self.remember_completion(key);
        }
        true
    }

    fn remember_completion(&mut self, key: String) {
        if self.completed_children.len() >= 1024 {
            self.completed_children.pop_front();
        }
        self.completed_children.push_back(key);
    }

    fn codex_waiting(&mut self, payload: &Value) -> bool {
        let mut waiting = false;
        for (child, activity) in super::turn::codex_activity(payload) {
            match activity {
                ChildActivity::Started => waiting = true,
                ChildActivity::Completed => {}
                ChildActivity::Interrupted => {
                    let agent = hex(&Sha256::digest(child));
                    if let Some(key) = self.turn.codex_pending.remove(&agent) {
                        self.remember_completion(key);
                        self.generation = self.generation.saturating_add(1);
                    }
                }
            }
        }
        waiting || !self.turn.codex_pending.is_empty()
    }

    // Internal agents such as the summariser also send SubagentStop.
    // Only a matching start establishes that a delegate can answer.
    // https://code.claude.com/docs/en/hooks#subagentstop-input
    fn child(&mut self, key: String, starting: bool) -> bool {
        if starting {
            if self.completed_children.contains(&key) || !self.turn.children.insert(key) {
                return false;
            }
        } else {
            if !self.turn.children.remove(&key) {
                return false;
            }
            self.turn.background.remove(&key);
            self.remember_completion(key);
        }
        self.generation = self.generation.saturating_add(1);
        true
    }
}

fn child_key(session: &str, child: &str) -> String {
    hex(&Sha256::digest(json!([session, child]).to_string()))
}

// Read only the native header. A report can quote another task's status.
// See docs/skill-discovery-design-evidence.md#direct-claude-code-settlement.
fn killed_task(text: &str) -> Option<&str> {
    let mut lines = text.lines();
    if lines.next()? != "<task-notification>" {
        return None;
    }
    let id = lines
        .next()?
        .strip_prefix("<task-id>")?
        .strip_suffix("</task-id>")?;
    for tag in ["tool-use-id", "output-file"] {
        lines
            .next()?
            .strip_prefix(&format!("<{tag}>"))?
            .strip_suffix(&format!("</{tag}>"))?;
    }
    (lines.next()? == "<status>killed</status>" && lines.next_back()? == "</task-notification>")
        .then_some(id)
}

pub fn dispatch(
    path: &Path,
    channel: Channel,
    event: &str,
    payload: &Value,
    run: impl FnOnce(Boundary) -> Option<String>,
) -> io::Result<Option<String>> {
    let Some(session) = payload["session_id"].as_str().filter(|id| !id.is_empty()) else {
        return Ok(run(Boundary::Lost));
    };
    let id = hex(&Sha256::digest(session));
    let mut record = match Locked::open(path) {
        Ok(record) => record,
        Err(error) => {
            eprintln!("ravel: cannot recover private turn state: {error}");
            return Ok(run(Boundary::Lost));
        }
    };
    let state = &mut record.state;
    let codex_turn = || {
        payload["turn_id"]
            .as_str()
            .filter(|t| channel == Channel::Codex && !t.is_empty())
            .map(|t| hex(&Sha256::digest(t)))
    };
    match event {
        "prompt" => state.admit(id, codex_turn()),
        "after-write" => {
            if let Some(call) = payload["tool_use_id"].as_str().filter(|id| !id.is_empty())
                && !state.first_write(payload, call)
            {
                return Ok(None);
            }
        }
        "delegate-start" | "delegate-reply" => {
            let starting = event == "delegate-start";
            if let Some(child) = payload["agent_id"].as_str().filter(|id| !id.is_empty()) {
                if channel == Channel::Codex
                    && let Some(turn) = payload["turn_id"].as_str().filter(|s| !s.is_empty())
                {
                    if !state.codex_child(child, turn, starting, &id) {
                        return Ok(None);
                    }
                } else if (channel == Channel::ClaudeCode
                    || (state.turn.session == id && state.turn.open))
                    && !state.child(child_key(&id, child), starting)
                {
                    return Ok(None);
                }
            }
            // A child interrupted without an answer releases the parent.
            // The harness must still call Stop on the parent.
            if !starting
                && payload["last_assistant_message"]
                    .as_str()
                    .is_none_or(str::is_empty)
            {
                record.save()?;
                return Ok(None);
            }
        }
        "reply" if state.turn.session == id => {
            if channel == Channel::Codex && state.turn.open {
                if let Some(current) = &state.turn.codex_turn
                    && codex_turn().as_ref() != Some(current)
                {
                    return Ok(None);
                }
                if state.codex_waiting(payload) {
                    record.save()?;
                    return Ok(None);
                }
            }
            if channel == Channel::ClaudeCode && state.turn.open {
                state.reconcile_background(payload);
            }
            // https://code.claude.com/docs/en/hooks#common-input-fields
            let prompt = payload["prompt_id"]
                .as_str()
                .filter(|s| channel == Channel::ClaudeCode && !s.is_empty())
                .map(|s| hex(&Sha256::digest(s)));
            if let (Some((old, count)), Some(current)) = (&state.turn.queued_after, &prompt)
                && old != current
            {
                if state.turn.open {
                    // Send now restarted the correction. Walk past the
                    // dequeued input to the block feedback, then forget
                    // this queue so a duplicate Stop cannot reopen it.
                    state.turn.prompts = state.turn.prompts.saturating_add(*count);
                    state.turn.queued_after = None;
                } else {
                    state.admit(id, None);
                }
            }
            return check(path, record, payload, prompt, run);
        }
        _ => {
            drop(record);
            return Ok(run(Boundary::Lost));
        }
    }
    record.save()?;
    Ok(run(Boundary::Lost))
}

/// Compare the same generation after dispatch. A prompt that arrived first
/// invalidates a pending verdict without consuming the allowance.
fn check(
    path: &Path,
    mut record: Locked,
    payload: &Value,
    prompt: Option<String>,
    run: impl FnOnce(Boundary) -> Option<String>,
) -> io::Result<Option<String>> {
    let generation = record.state.generation;
    let turn = &mut record.state.turn;
    if !turn.open {
        return Ok(None);
    }
    if !turn.children.is_empty() {
        record.save()?;
        return Ok(None);
    }
    // The correction can repeat the original text verbatim. Its position
    // in the transcript distinguishes it from a duplicate stop callback.
    let position = payload["transcript_path"]
        .as_str()
        .and_then(|path| std::fs::metadata(path).ok())
        .map(|meta| (meta.dev(), meta.ino(), meta.len()));
    let fingerprint = hex(&Sha256::digest(
        json!([generation, position, payload]).to_string(),
    ));
    if turn.checking == fingerprint {
        return Ok(None);
    }
    let prompts = turn.prompts;
    let boundary = Boundary::Known {
        prompts,
        blocked: turn.blocked,
    };
    turn.checking.clone_from(&fingerprint);
    record.save()?;
    let outcome = run(boundary);
    let mut record = Locked::open(path)?;
    let turn = &mut record.state.turn;
    if turn.checking != fingerprint {
        return Ok(None);
    }
    if record.state.generation != generation {
        // Claude runs UserPromptSubmit even while Stop is waiting. Only an
        // enqueue for every intervening prompt, with no other change, leaves
        // this verdict valid. Keep the old ID through a possible correction.
        let added = turn.prompts.saturating_sub(prompts);
        if prompt.is_none()
            || added == 0
            || record.state.generation.saturating_sub(generation) != added as u64
            || !position.is_some_and(|pos| still_queued(payload, pos, added))
        {
            return Ok(None);
        }
        turn.queued_after = prompt.map(|id| (id, added));
    }
    turn.open = outcome.is_some();
    turn.blocked = outcome.is_some();
    turn.prompts = 0;
    record.save()?;
    Ok(outcome)
}

// Claude Code 2.1.322, docs/skill-discovery-design-evidence.md#direct-claude-code-input-timing.
// Inspect only records appended during this check. A removal (including
// absorption into the turn), a dequeue or new work defeats the exception.
fn still_queued(payload: &Value, (dev, ino, offset): (u64, u64, u64), count: usize) -> bool {
    let Some(path) = payload["transcript_path"].as_str() else {
        return false;
    };
    let Ok(mut file) = File::options()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)
    else {
        return false;
    };
    let Ok(meta) = file.metadata() else {
        return false;
    };
    if !meta.is_file()
        || (meta.dev(), meta.ino()) != (dev, ino)
        || file.seek(io::SeekFrom::Start(offset)).is_err()
    {
        return false;
    }
    let mut bytes = Vec::new();
    let limit = super::turn::TRANSCRIPT_BYTES;
    if file.take(limit + 1).read_to_end(&mut bytes).is_err()
        || bytes.len() as u64 > limit
        || !bytes.ends_with(b"\n")
    {
        return false;
    }
    let mut queued = 0;
    for line in bytes.split_inclusive(|b| *b == b'\n') {
        let Ok(entry) = serde_json::from_slice::<Value>(line) else {
            return false;
        };
        match entry["type"].as_str() {
            Some("queue-operation")
                if entry["operation"] == "enqueue"
                    && entry["sessionId"] == payload["session_id"] =>
            {
                queued += 1
            }
            // The opening Stop can precede Claude's flush of session metadata.
            // See docs/skill-discovery-design-evidence.md#direct-claude-code-settlement.
            Some(
                "assistant" | "attachment" | "last-prompt" | "mode" | "permission-mode"
                | "session-owner" | "atis-latch",
            ) => (),
            _ => return false,
        }
    }
    queued == count
}
