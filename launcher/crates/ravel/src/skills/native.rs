//! The channels of a Lua delivery on each route: which channel carries each
//! part, which hooks the route declares, and the gaps that remain
//! (docs/specs/skill-discovery.md, "Native delivery on a supported harness",
//! "Hooks on each harness" and "Gaps of each harness").
//!
//! A command route carries the whole preamble in the prompt and no hook. The
//! adapter
//! `claude-code` sends the preamble in an appended system-prompt file, the
//! available skills as session plugins and the hooks through `--settings`.
//! The adapter `codex` sends the whole preamble as the developer message and
//! the hooks with their trust record, each through `-c`. On both, the prompt
//! holds the short preamble and the caller block.

use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};

use super::delivery::Route;
use super::form::{Facts, Handler};
use crate::refusal::{EXIT_WORKER, Refusal, Stage};

/// The channel of a delivery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    /// The whole preamble in the prompt, with no hook.
    Prompt,
    /// The native channels of Claude Code.
    ClaudeCode,
    /// The native channels of Codex.
    Codex,
    /// The standalone server's context callback.
    OpenCode,
}

impl Channel {
    /// The channel of `route`, or `None` for a route that a function
    /// computes, which static inspection cannot know.
    pub fn of(route: Route<'_>) -> Option<Channel> {
        match route {
            Route::Harness {
                adapter: "claude-code",
                ..
            } => Some(Channel::ClaudeCode),
            Route::Harness {
                adapter: "codex", ..
            } => Some(Channel::Codex),
            Route::Harness {
                adapter: "opencode",
                ..
            } => Some(Channel::OpenCode),
            Route::Harness { .. } | Route::Command => Some(Channel::Prompt),
            Route::Computed => None,
        }
    }

    /// The name of the channel in the routing notice.
    pub fn name(self) -> &'static str {
        match self {
            Channel::Prompt => "prompt",
            Channel::ClaudeCode => "claude-code",
            Channel::Codex => "codex",
            Channel::OpenCode => "opencode",
        }
    }

    /// The channel of each part: the applied skills, the available skills
    /// and the bare-name map.
    pub fn parts(self) -> [(&'static str, &'static str); 3] {
        match self {
            Channel::Prompt => [
                ("applied", "prompt"),
                ("available", "prompt"),
                ("bareNames", "prompt"),
            ],
            Channel::ClaudeCode => [
                ("applied", SYSTEM_FILE_CHANNEL),
                ("available", PLUGINS_CHANNEL),
                ("bareNames", SYSTEM_FILE_CHANNEL),
            ],
            Channel::OpenCode => [
                ("applied", "server context"),
                ("available", "server context"),
                ("bareNames", "server context"),
            ],
            Channel::Codex => [
                ("applied", DEVELOPER_MESSAGE_CHANNEL),
                ("available", DEVELOPER_MESSAGE_CHANNEL),
                ("bareNames", DEVELOPER_MESSAGE_CHANNEL),
            ],
        }
    }

    /// The native event of a form event, and its matcher.
    pub fn native_event(self, event: &str) -> Option<(&'static str, Option<&'static str>)> {
        match self {
            Channel::Prompt => None,
            Channel::OpenCode => Some(match event {
                "session-start" => ("context", None),
                "delegate-start" | "prompt" => ("prompt + context", None),
                "after-write" => ("execute.before + execute.after", Some("write|edit|patch")),
                "question" => ("execute.before", Some("question")),
                "reply" | "delegate-reply" => ("experimental.idle", None),
                _ => return None,
            }),
            Channel::ClaudeCode => Some(match event {
                "session-start" => ("SessionStart", None),
                "delegate-start" => ("SubagentStart", None),
                "prompt" => ("UserPromptSubmit", None),
                "after-write" => ("PostToolUse", Some("Write|Edit|NotebookEdit")),
                // https://code.claude.com/docs/en/hooks, "PreToolUse": the
                // question tool of Claude Code is `AskUserQuestion`.
                "question" => ("PreToolUse", Some("AskUserQuestion")),
                "reply" => ("Stop", None),
                "delegate-reply" => ("SubagentStop", None),
                _ => return None,
            }),
            // Codex names its file tool `apply_patch` in a hook payload
            // (codex-rs/core/src/tools/hook_names.rs at rust-v0.172.0).
            Channel::Codex => Some(match event {
                "session-start" => ("SessionStart", None),
                "delegate-start" => ("SubagentStart", None),
                "prompt" => ("UserPromptSubmit", None),
                "after-write" => ("PostToolUse", Some("apply_patch")),
                // codex-rs/core/src/tools/handlers/request_user_input_spec.rs
                // at rust-v0.172.0 names the question tool.
                "question" => ("PreToolUse", Some("request_user_input")),
                "reply" => ("Stop", None),
                "delegate-reply" => ("SubagentStop", None),
                _ => return None,
            }),
        }
    }
}

/// The channel of the applied skills on Claude Code.
pub const SYSTEM_FILE_CHANNEL: &str = "appended system-prompt file";
/// The channel of the available skills on Claude Code.
pub const PLUGINS_CHANNEL: &str = "session plugins";
/// The channel of every part on Codex.
pub const DEVELOPER_MESSAGE_CHANNEL: &str = "developer message";

/// The native hook of one form event that a route declares: the event, its
/// native event, the applied skills whose handlers run there, the native
/// timeout in milliseconds, and whether a handler there can block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeHook {
    pub event: &'static str,
    pub native: &'static str,
    pub matcher: Option<&'static str>,
    pub skills: Vec<String>,
    pub timeout_ms: i64,
    pub blocks: bool,
}

/// The slack that the native timeout adds to the timeouts of the handlers
/// (docs/specs/skill-discovery.md#ravel-skills-hook).
const HOOK_SLACK_MS: i64 = 5_000;

/// The native hooks that `channel` declares for the applied skills, in the
/// order of the events of the form. Each adapter also declares
/// Ravel's own start hook, which gives each delegate the delegate
/// preamble, even when no applied skill declares `delegate-start`.
pub fn hooks(channel: Channel, applied: &[(&str, &Facts)]) -> Vec<NativeHook> {
    if channel == Channel::Prompt {
        return Vec::new();
    }
    let mut hooks = Vec::new();
    for (event, _) in super::form::EVENTS {
        let mut skills: Vec<String> = Vec::new();
        let mut timeout_ms = 0;
        let mut blocks = false;
        for (id, facts) in applied {
            for hook in facts.hooks.iter().filter(|hook| hook.event == event) {
                if !skills.iter().any(|skill| skill == id) {
                    skills.push((*id).to_owned());
                }
                blocks |= hook.can_block();
                if let Handler::Run {
                    timeout_ms: own, ..
                } = hook.handler
                {
                    timeout_ms += own;
                }
            }
        }
        // Track admission and pending children even for a reply-only skill.
        let tracks_turn = matches!(event, "prompt" | "delegate-reply")
            && matches!(channel, Channel::ClaudeCode | Channel::Codex)
            && declares(applied, &["reply"]);
        if skills.is_empty() && event != "delegate-start" && !tracks_turn {
            continue;
        }
        let Some((native, matcher)) = channel.native_event(event) else {
            continue;
        };
        hooks.push(NativeHook {
            event,
            native,
            matcher,
            skills,
            timeout_ms: timeout_ms + HOOK_SLACK_MS,
            blocks,
        });
    }
    hooks
}

/// Whether any applied skill declares a hook. Only then does a route say
/// whether it gives full skill support.
pub fn has_handlers(applied: &[(&str, &Facts)]) -> bool {
    applied.iter().any(|(_, facts)| !facts.hooks.is_empty())
}

/// A gap of a delivery: its code in the routing notice, what is missing, and
/// the explicit alternative (docs/specs/skill-discovery.md#gaps-of-each-harness).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gap {
    pub code: &'static str,
    pub gap: String,
    pub alternative: &'static str,
}

impl Gap {
    fn new(code: &'static str, gap: impl Into<String>, alternative: &'static str) -> Gap {
        Gap {
            code,
            gap: gap.into(),
            alternative,
        }
    }
}

fn after_write_shell() -> Gap {
    Gap::new(
        "after_write_shell",
        "after-write sees no write through a shell command",
        "the skill checks such files itself",
    )
}

fn shadowing() -> Gap {
    Gap::new(
        "native_skill_shadowing",
        "a native skill with the same bare name stays visible",
        "the bare-name map names the delivered skill; remove the native copy to avoid the choice",
    )
}

/// The gaps of the prompt delivery.
pub fn prompt_gaps() -> Vec<Gap> {
    vec![
        Gap::new(
            "prompt_compaction",
            "compaction can remove the preamble",
            "the agent reads the delivery record again from RAVEL_SKILL_DELIVERY; a command route \
             can also place ravel.preamble in a system-level option of the harness",
        ),
        Gap::new(
            "prompt_delegates",
            "a delegate receives nothing from the prompt",
            "the preamble obliges the agent to give each delegate the path of the delivery record",
        ),
        shadowing(),
    ]
}

/// What the gaps of a delivery depend on.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shape {
    /// The number of available skills.
    pub available: usize,
    /// The characters of the descriptions of the available skills.
    pub description_chars: usize,
    /// Whether an applied skill declares a hook.
    pub handlers: bool,
    /// Whether an applied skill declares a handler of `after-write`.
    pub after_write: bool,
    /// Whether an applied skill declares a handler of `question`.
    pub question: bool,
    /// Whether an applied skill declares a handler of `reply`.
    pub reply: bool,
    pub delegate_reply: bool,
}

impl Shape {
    pub fn of(applied: &[(&str, &Facts)], available: &[&Facts]) -> Shape {
        Shape {
            available: available.len(),
            description_chars: available
                .iter()
                .map(|facts| {
                    facts
                        .description
                        .as_ref()
                        .map_or(0, |(text, _)| text.chars().count())
                })
                .sum(),
            handlers: has_handlers(applied),
            after_write: declares(applied, &["after-write"]),
            question: declares(applied, &["question"]),
            reply: declares(applied, &["reply"]),
            delegate_reply: declares(applied, &["delegate-reply"]),
        }
    }
}

/// Whether an applied skill declares a handler of one of `events`.
fn declares(applied: &[(&str, &Facts)], events: &[&str]) -> bool {
    applied
        .iter()
        .any(|(_, facts)| facts.hooks.iter().any(|hook| events.contains(&hook.event)))
}

fn question_tool_offered(harness: &str, tool: &str, offered: &str) -> Gap {
    Gap::new(
        "question_tool_offered",
        format!(
            "question runs only where {harness} offers its question tool {tool}: {offered}; \
             elsewhere the model asks in a text"
        ),
        "the handlers of reply see a question in a text",
    )
}

/// The gaps of a delivery on `channel`, in the order of the gap table.
pub fn gaps(channel: Channel, shape: Shape) -> Vec<Gap> {
    match channel {
        Channel::Prompt => prompt_gaps(),
        Channel::ClaudeCode => {
            let mut gaps = vec![Gap::new(
                "hooks_turned_off",
                "the settings of Claude Code can turn hooks off, with disableAllHooks or the \
                 managed allowManagedHooksOnly; the text of each skill then arrives, and no hook \
                 runs",
                "turn hooks on in the settings of Claude Code, or route the kind to a harness \
                 entry whose hooks run",
            )];
            if shape.after_write {
                gaps.push(after_write_shell());
            }
            gaps.push(shadowing());
            if shape.available > 0 {
                gaps.push(Gap::new(
                    "native_plugin_replaced",
                    "a native plugin with the name of a delivered namespace does not load in \
                     this session",
                    "rename the namespace or the native plugin",
                ));
            }
            gaps.push(Gap::new(
                "workspace_trust_hooks",
                "the interactive mode runs the hooks of the session only after the owner \
                 accepts the workspace trust dialog",
                "accept the workspace trust dialog of the working directory",
            ));
            if shape.available > 0 {
                gaps.push(Gap::new(
                    "skill_listing_budget",
                    format!(
                        "over the budget of the skill listing, a delivered skill can lose its \
                         description there; the descriptions of the {} available skills hold {} \
                         characters",
                        shape.available, shape.description_chars
                    ),
                    "the system file sends the agent to the catalogue of the delivery record; \
                     raise skillListingBudgetFraction in the settings of Claude Code to keep \
                     the descriptions",
                ));
            }
            gaps.push(Gap::new(
                "resume_outside_ravel",
                "a resume of the session outside Ravel lacks the delivery options",
                "start a new session through Ravel",
            ));
            if shape.handlers {
                gaps.push(Gap::new(
                    "native_plugin_hooks_twice",
                    "a native plugin that also applies a delivered skill runs its hooks a second \
                     time",
                    "disable the native plugin",
                ));
            }
            if shape.question {
                gaps.push(question_tool_offered(
                    "Claude Code",
                    "AskUserQuestion",
                    "in the interactive mode, in -p only with a host for permission prompts, and \
                     never in a delegate",
                ));
            }
            if shape.reply {
                gaps.push(Gap::new(
                    "transcript_lag",
                    "Claude Code writes its transcript asynchronously, so the transcript can lack \
                     the last texts of a turn at Stop",
                    "Ravel adds last_assistant_message to texts when the transcript lacks it",
                ));
            }
            gaps
        }
        Channel::Codex => codex_gaps(shape),
        Channel::OpenCode => {
            let mut gaps = vec![Gap::new(
                "server_plugin_required",
                "the standalone server must load the plugin and supply context to every agent",
                "check plugin policy and the selected connection, or use a tested direct route",
            )];
            if shape.after_write {
                gaps.push(after_write_shell());
            }
            if shape.question {
                gaps.push(question_tool_offered(
                    "OpenCode",
                    "question",
                    "in interactive Mini",
                ));
            }
            if shape.reply || shape.delegate_reply {
                gaps.push(Gap::new(
                    "idle_callback_required",
                    "OpenCode must run experimental.idle before completion and accept corrections",
                    "check the callback on the selected version or use a tested direct route",
                ));
            }
            gaps.push(Gap::new(
                "resume_outside_ravel",
                "a separate OpenCode launch lacks the session plugin",
                "start a new Ravel session with the same selection",
            ));
            gaps
        }
    }
}

/// The gaps of a delivery on Codex, in the order of the gap table.
fn codex_gaps(shape: Shape) -> Vec<Gap> {
    let mut gaps = vec![Gap::new(
        "hooks_turned_off",
        "the setting features.hooks of Codex can turn hooks off; the text of each skill then \
         arrives, and no hook runs",
        "turn hooks on in the settings of Codex, or route the kind to a harness entry whose \
         hooks run",
    )];
    if shape.after_write {
        gaps.push(after_write_shell());
    }
    gaps.push(shadowing());
    gaps.push(Gap::new(
        "hook_trust_hash",
        "Codex runs a hook only when the trust record holds its hash, and a Codex release that \
         changes the hash skips the hooks of the session in silence",
        "run the opt-in Codex trial task after each Codex upgrade; a Ravel release then changes \
         the adapter",
    ));
    gaps.push(Gap::new(
        "login_shell_output",
        "Codex runs each hook command through the login shell of the owner, so a login profile \
         that writes to standard output corrupts the output of the hook",
        "keep the login profile silent on standard output, or give the harness a SHELL whose \
         login profile writes nothing",
    ));
    gaps.push(Gap::new(
        "resume_outside_ravel",
        "a resume of the session keeps its first developer message, and a resume outside Ravel \
         lacks the hooks of the session",
        "start a new session through Ravel",
    ));
    gaps.push(Gap::new(
        "delegate_developer_message",
        "a role of Codex or the setting multi_agent_v2.subagent_developer_instructions replaces \
         the developer message of a delegate",
        "Ravel's own SubagentStart hook gives that delegate the delegate preamble, and the \
         delegate reads the delivery record",
    ));
    gaps.push(Gap::new(
        "developer_message_argument",
        "the developer message is one argument of the command line, which the platform bounds",
        "a larger developer message refuses as skill_limit_exceeded before the launch; apply \
         fewer skills",
    ));
    gaps.push(Gap::new(
        "delegate_compaction",
        "after compaction a Codex delegate can lose fresh instructions or the skill selection",
        "ask the delegate to reread the delivery record and confirm its instructions before continuing",
    ));
    if shape.after_write {
        gaps.push(Gap::new(
            "pending_write_compaction",
            "compaction can remove a pending edit result and its writing feedback",
            "review the changed files and run the writing check again",
        ));
    }
    if shape.available > 0 {
        gaps.push(Gap::new(
            "native_skills_only",
            "the skill list of Codex holds its own native skills only, because no launch option \
             of Codex adds a skill directory",
            "the catalogue in the developer message names each delivered skill and its file",
        ));
    }
    if shape.question {
        gaps.push(question_tool_offered(
            "Codex",
            "request_user_input",
            "in Plan mode, which /plan selects, and never in a delegate or in codex exec",
        ));
        gaps.push(Gap::new(
            "revised_question",
            "the Codex trials did not confirm that the dialog shows only the revised question",
            "check the wording before answering or use a route with a verified question dialog",
        ));
    }
    if shape.reply {
        gaps.push(Gap::new(
            "block_message_spill",
            "Codex puts a block message of reply over about 2,500 tokens in a file, and the model \
             receives the path",
            "keep each block message short",
        ));
        gaps.push(Gap::new(
            "parent_reply",
            "a late or cancelled delegate can leave the parent reply unchecked, and new input \
             may take effect only after a pending check finishes",
            "wait for delegates and checks to finish before steering and review the final reply",
        ));
        gaps.push(Gap::new(
            "reply_compaction",
            "compaction can remove the instruction to correct a blocked reply",
            "verify the correction before accepting the reply",
        ));
    }
    gaps
}

/// The line about full skill support, for a route whose applied skills
/// declare a hook. `None` when no applied skill declares one
/// (docs/specs/skill-discovery.md#full-skill-support).
pub fn full_support(channel: Channel, handlers: bool) -> Option<Value> {
    if !handlers {
        return None;
    }
    Some(match channel {
        Channel::ClaudeCode => json!({
            "given": true,
            "message": "the adapter claude-code carries every handler of the applied skills",
            "condition": "Claude Code runs hooks: the settings of Claude Code do not turn them off, \
                          and the interactive mode runs them after the owner accepts the workspace \
                          trust dialog",
        }),
        Channel::Codex => json!({
            "given": true,
            "message": "the adapter codex carries every handler of the applied skills",
            "condition": "Codex runs hooks: the setting features.hooks does not turn them off, \
                          and the Codex release computes the trust hash as this Ravel release \
                          does, and the session stays outside the reported limitations",
        }),
        Channel::OpenCode => json!({
            "given": true,
            "message": "the adapter opencode carries every handler of the applied skills",
            "condition": "OpenCode loads the session plugin and runs its required callbacks before dependent work",
        }),
        Channel::Prompt => json!({
            "given": false,
            "message": "the route carries no handler",
            "condition": Value::Null,
        }),
    })
}

/// The files that the adapter `claude-code` generates for a record, relative
/// to the directory of the record.
pub const CLAUDE_DIR: &str = "claude-code";
pub const CLAUDE_SYSTEM_FILE: &str = "claude-code/system.md";
pub const CLAUDE_PLUGINS_DIR: &str = "claude-code/plugins";

/// The canonical path of the running `ravel`, which each native hook runs
/// (docs/specs/skill-discovery.md#ravel-skills-hook). A hook runs in a
/// process of the harness, so `/proc/self/exe` would name that process.
pub fn ravel_executable() -> Result<String, Refusal> {
    let unavailable = |message: String| {
        Refusal::new(
            "skill_delivery_unavailable",
            Stage::Skills,
            EXIT_WORKER,
            message,
            "run ravel from an installed executable whose path is UTF-8, then start the session \
             again",
        )
    };
    let path = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .map_err(|error| {
            unavailable(format!(
                "Ravel cannot find its own executable for the hooks of the session: {error}"
            ))
        })?;
    path.into_os_string().into_string().map_err(|path| {
        unavailable(format!(
            "the path {} of the ravel executable is not UTF-8, so no hook declaration can name it",
            path.to_string_lossy()
        ))
    })
}

/// The JSON of `--settings`: one command hook for each native hook, which
/// runs `ravel skills hook` with no shell. The timeout of Claude Code is in
/// whole seconds (https://code.claude.com/docs/en/hooks, "Command hook
/// fields"; the exec form with `args` is in Claude Code 2.1.322).
pub fn claude_settings(ravel: &str, record: &str, hooks: &[NativeHook]) -> String {
    let mut events = Map::new();
    for hook in hooks {
        let seconds = (hook.timeout_ms + 999) / 1_000;
        let mut group = json!({
            "hooks": [{
                "type": "command",
                "command": ravel,
                "args": [
                    "skills", "hook", "--delivery", record, "--adapter", "claude-code",
                    "--event", hook.event,
                ],
                "timeout": seconds,
            }],
        });
        if let Some(matcher) = hook.matcher {
            group["matcher"] = json!(matcher);
        }
        events.insert(hook.native.to_owned(), json!([group]));
    }
    json!({ "hooks": events }).to_string()
}

/// The delivery options of Claude Code, in their fixed order: the system
/// file, the folder of session plugins when an available skill exists, and
/// the settings with the hooks.
pub fn claude_options(
    directory: &str,
    available: usize,
    ravel: &str,
    record: &str,
    hooks: &[NativeHook],
) -> Vec<String> {
    let mut options = vec![
        "--append-system-prompt-file".to_owned(),
        format!("{directory}/{CLAUDE_SYSTEM_FILE}"),
    ];
    if available > 0 {
        options.extend([
            "--plugin-dir".to_owned(),
            format!("{directory}/{CLAUDE_PLUGINS_DIR}"),
        ]);
    }
    options.extend([
        "--settings".to_owned(),
        claude_settings(ravel, record, hooks),
    ]);
    options
}

/// The label of a native event of Codex in a trust key and in the identity
/// that Codex hashes (codex-rs/hooks/src/lib.rs, `hook_event_key_label`, at
/// rust-v0.172.0).
fn codex_label(native: &str) -> &'static str {
    match native {
        "SessionStart" => "session_start",
        "SubagentStart" => "subagent_start",
        "UserPromptSubmit" => "user_prompt_submit",
        "PreToolUse" => "pre_tool_use",
        "PostToolUse" => "post_tool_use",
        "Stop" => "stop",
        "SubagentStop" => "subagent_stop",
        _ => unreachable!("the adapter codex declares only the events of the form"),
    }
}

/// The key source of the session-flags layer of Codex on Unix
/// (codex-rs/hooks/src/engine/discovery.rs, `synthetic_layer_path`).
const CODEX_SESSION_FLAGS: &str = "/<session-flags>/config.toml";

/// The trusted hash of one command hook of Codex 0.172.0: `sha256:` and the
/// lowercase hexadecimal SHA-256 of the compact, key-sorted JSON of its
/// normalised identity (docs/specs/skill-discovery.md#codex). The member of
/// the timeout is `timeout`, as the handler declares it. Codex 0.172.0
/// reported the hash of the unit case through its request `hooks/list`.
pub fn codex_trust_hash(
    native: &str,
    matcher: Option<&str>,
    command: &str,
    seconds: i64,
) -> String {
    let mut identity = json!({
        "event_name": codex_label(native),
        "hooks": [{
            "type": "command",
            "command": command,
            "timeout": seconds,
            "async": false,
        }],
    });
    if let Some(matcher) = matcher {
        identity["matcher"] = json!(matcher);
    }
    // A serde_json object without `preserve_order` sorts its keys, and
    // `to_string` writes compact JSON.
    format!(
        "sha256:{}",
        super::snapshot::hex(&Sha256::digest(identity.to_string().as_bytes()))
    )
}

/// `words` as one command line for the shell of the owner, which Codex runs
/// with `-lc` (codex-rs/hooks/src/engine/command_runner.rs, `build_command`).
/// A word of safe characters stays as it is. Every other word goes in single
/// quotes, with each `'` and `\` outside them behind a backslash. That form
/// means the same word in sh, bash, zsh and fish.
pub fn shell_words(words: &[&str]) -> String {
    let safe = |character: char| {
        character.is_ascii_alphanumeric()
            || matches!(character, '_' | '.' | '/' | ':' | '@' | '+' | '-')
    };
    let mut line = String::new();
    for word in words {
        if !line.is_empty() {
            line.push(' ');
        }
        if !word.is_empty() && word.chars().all(safe) {
            line.push_str(word);
            continue;
        }
        let mut open = false;
        for character in word.chars() {
            if matches!(character, '\'' | '\\') {
                if open {
                    line.push('\'');
                    open = false;
                }
                line.push('\\');
                line.push(character);
            } else {
                if !open {
                    line.push('\'');
                    open = true;
                }
                line.push(character);
            }
        }
        if open {
            line.push('\'');
        } else if word.is_empty() {
            line.push_str("''");
        }
    }
    line
}

/// The option of the developer message of Codex: the whole preamble as a
/// TOML string.
pub fn codex_developer_option(preamble: &str) -> String {
    format!(
        "developer_instructions={}",
        crate::adapters::toml_string(preamble)
    )
}

/// What the routing notice shows for the option of the developer message
/// (docs/specs/skill-discovery.md#the-routing-notice-and-the-logs).
pub const CODEX_DEVELOPER_SHOWN: &str = "developer_instructions=<skill-text>";

/// The delivery options of Codex, in their fixed order: the developer
/// message, one `-c hooks.EVENT` for each native hook, and the trust record
/// of those hooks. Each hook runs `ravel skills hook` through the shell of
/// the owner. The timeout of Codex is in whole seconds, at least 1
/// (docs/specs/skill-discovery.md#codex).
pub fn codex_options(
    ravel: &str,
    record: &str,
    preamble: &str,
    hooks: &[NativeHook],
) -> Vec<String> {
    let mut options = vec!["-c".to_owned(), codex_developer_option(preamble)];
    let mut trusted = Vec::new();
    for hook in hooks {
        let seconds = ((hook.timeout_ms + 999) / 1_000).max(1);
        let command = shell_words(&[
            ravel,
            "skills",
            "hook",
            "--delivery",
            record,
            "--adapter",
            "codex",
            "--event",
            hook.event,
        ]);
        let matcher = hook
            .matcher
            .map(|matcher| format!("matcher={},", crate::adapters::toml_string(matcher)))
            .unwrap_or_default();
        options.extend([
            "-c".to_owned(),
            format!(
                "hooks.{}=[{{{matcher}hooks=[{{type=\"command\",command={},timeout={seconds}}}]}}]",
                hook.native,
                crate::adapters::toml_string(&command)
            ),
        ]);
        let key = format!("{CODEX_SESSION_FLAGS}:{}:0:0", codex_label(hook.native));
        trusted.push(format!(
            "{}={{trusted_hash=\"{}\"}}",
            crate::adapters::toml_string(&key),
            codex_trust_hash(hook.native, hook.matcher, &command, seconds)
        ));
    }
    if !trusted.is_empty() {
        options.extend([
            "-c".to_owned(),
            format!("hooks.state={{{}}}", trusted.join(",")),
        ]);
    }
    options
}

/// The delivery options as the routing notice shows them: the developer
/// message of Codex becomes `<skill-text>`.
pub fn shown_options(options: &[String]) -> Vec<String> {
    options
        .iter()
        .map(|option| {
            if option.starts_with("developer_instructions=") {
                CODEX_DEVELOPER_SHOWN.to_owned()
            } else {
                option.clone()
            }
        })
        .collect()
}

/// The largest argument that the platform passes to a program, with its
/// terminating byte (docs/specs/skill-discovery.md#bounds). Linux bounds one
/// argument at 32 pages of 4,096 bytes (`MAX_ARG_STRLEN`). Other systems bound
/// the arguments and the environment together at `ARG_MAX`, so the bound is
/// what the environment of Ravel leaves of it.
pub fn argument_limit() -> u64 {
    if cfg!(target_os = "linux") {
        return 131_072;
    }
    // SAFETY: sysconf takes a plain integer and has no memory effect.
    let total = unsafe { libc::sysconf(libc::_SC_ARG_MAX) };
    let total = u64::try_from(total).unwrap_or(1 << 20);
    let environment: u64 = std::env::vars_os()
        .map(|(name, value)| (name.len() + value.len() + 2 + size_of::<usize>()) as u64)
        .sum();
    total.saturating_sub(environment)
}

/// The short preamble: the text of the prompt of a route whose adapter sends
/// the whole preamble natively. It names the channels of its own harness
/// (docs/specs/skill-discovery.md#the-preamble-under-lua).
pub fn short_preamble(channel: Channel, record: &str) -> String {
    let quoted = serde_json::to_string(record).expect("a JSON string encodes");
    let channels = match channel {
        Channel::OpenCode => {
            "The server context holds the applied skills, the catalogue of the available skills, the bare-name map and the obligations."
        }
        Channel::Codex => {
            "The developer message holds the applied skills, the catalogue of the available \
             skills, the bare-name map and the obligations."
        }
        _ => {
            "The system prompt holds the applied skills, the bare-name map and the obligations. \
             The available skills are native skills of the harness."
        }
    };
    format!(
        "Ravel skill delivery\n\nThe owner's configuration selected skills for this session. \
         They reached the session through the channels of the harness. {channels}\n\nThe \
         delivery record is the file {quoted}, a JSON string literal. When you cannot see the \
         skills, read that record. Then follow its instructions before work continues."
    )
}

/// The delegate preamble: the text that Ravel's own start hook gives
/// each delegate (docs/specs/skill-discovery.md#the-preamble-under-lua).
/// Claude Code gives a delegate no appended system prompt, and a role of
/// Codex can replace the developer message of a delegate, so the text never
/// says that the delegate can already see the skills. The real trial of
/// `claude-code-trial-k51` saw a delegate that took the short preamble at its
/// word and never read the record.
pub fn delegate_preamble(record: &str) -> String {
    let quoted = serde_json::to_string(record).expect("a JSON string encodes");
    format!(
        "Ravel skill delivery for a delegate\n\nThe owner's configuration selected skills for the \
         session that started you, and they bind you too. Read the delivery record, the file \
         {quoted}, a JSON string literal, before you act. Then follow its instructions and each of \
         its applied skills for your whole task. Do not end the session that started you, and do \
         not send its result."
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skills::form::{Hook, Origin};

    fn facts(hooks: Vec<Hook>) -> Facts {
        Facts {
            description: Some(("D.".to_owned(), Origin::Metadata)),
            hooks,
            ..Facts::default()
        }
    }

    #[test]
    fn claude_code_tracks_prompts_and_children_for_a_reply_handler() {
        let one = facts(vec![
            Hook {
                event: "after-write",
                handler: Handler::Run {
                    argv: vec!["x".to_owned()],
                    timeout_ms: 2_500,
                },
            },
            Hook {
                event: "reply",
                handler: Handler::Run {
                    argv: vec!["log".to_owned()],
                    timeout_ms: 1_000,
                },
            },
        ]);
        let hooks = hooks(Channel::ClaudeCode, &[("a:one", &one)]);
        let shown: Vec<(&str, &str, Option<&str>, i64)> = hooks
            .iter()
            .map(|hook| (hook.event, hook.native, hook.matcher, hook.timeout_ms))
            .collect();
        assert_eq!(
            shown,
            [
                ("delegate-start", "SubagentStart", None, 5_000),
                ("prompt", "UserPromptSubmit", None, 5_000),
                (
                    "after-write",
                    "PostToolUse",
                    Some("Write|Edit|NotebookEdit"),
                    7_500
                ),
                ("reply", "Stop", None, 6_000),
                ("delegate-reply", "SubagentStop", None, 5_000),
            ]
        );
        assert!(hooks[0].skills.is_empty());
        assert!(hooks[1].skills.is_empty());
        assert_eq!(hooks[2].skills, ["a:one"]);
        assert!(hooks[4].skills.is_empty());
        assert_eq!(
            hooks.iter().map(|hook| hook.blocks).collect::<Vec<_>>(),
            [false, false, false, true, false]
        );
        assert!(super::hooks(Channel::Prompt, &[("a:one", &one)]).is_empty());
    }

    /// A skill whose only handler is `question` gives the hook of the
    /// question tool on each harness, with its matcher, and no other hook of
    /// a skill, so no other tool reaches the handler.
    #[test]
    fn a_question_handler_gives_the_hook_of_the_question_tool_alone() {
        let ask = facts(vec![Hook {
            event: "question",
            handler: Handler::Run {
                argv: vec!["ask".to_owned()],
                timeout_ms: 1_000,
            },
        }]);
        for (channel, expected) in [
            (
                Channel::ClaudeCode,
                vec![
                    ("delegate-start", "SubagentStart", None),
                    ("question", "PreToolUse", Some("AskUserQuestion")),
                ],
            ),
            (
                Channel::Codex,
                vec![
                    ("delegate-start", "SubagentStart", None),
                    ("question", "PreToolUse", Some("request_user_input")),
                ],
            ),
        ] {
            let hooks = hooks(channel, &[("a:ask", &ask)]);
            let shown: Vec<_> = hooks
                .iter()
                .map(|hook| (hook.event, hook.native, hook.matcher))
                .collect();
            assert_eq!(shown, expected, "{channel:?}");
            assert!(hooks.last().unwrap().blocks, "{channel:?}");
        }
        let hash = codex_trust_hash("PreToolUse", Some("request_user_input"), "/bin/ravel", 6);
        assert!(hash.starts_with("sha256:"), "{hash}");
        assert_eq!(codex_label("PreToolUse"), "pre_tool_use");
    }

    #[test]
    fn the_settings_run_ravel_without_a_shell_with_whole_seconds() {
        let hooks = [NativeHook {
            event: "after-write",
            native: "PostToolUse",
            matcher: Some("Write|Edit|NotebookEdit"),
            skills: vec!["a:one".to_owned()],
            timeout_ms: 7_500,
            blocks: false,
        }];
        let settings: Value =
            serde_json::from_str(&claude_settings("/bin/ravel", "/r/delivery.json", &hooks))
                .unwrap();
        assert_eq!(
            settings,
            json!({"hooks": {"PostToolUse": [{
                "matcher": "Write|Edit|NotebookEdit",
                "hooks": [{
                    "type": "command",
                    "command": "/bin/ravel",
                    "args": ["skills", "hook", "--delivery", "/r/delivery.json",
                             "--adapter", "claude-code", "--event", "after-write"],
                    "timeout": 8,
                }],
            }]}})
        );
    }

    #[test]
    fn the_gaps_of_claude_code_follow_the_delivery() {
        let codes = |shape: Shape| -> Vec<&str> {
            gaps(Channel::ClaudeCode, shape)
                .into_iter()
                .map(|gap| gap.code)
                .collect()
        };
        assert_eq!(
            codes(Shape::default()),
            [
                "hooks_turned_off",
                "native_skill_shadowing",
                "workspace_trust_hooks",
                "resume_outside_ravel"
            ]
        );
        let full = codes(Shape {
            available: 2,
            description_chars: 40,
            handlers: true,
            after_write: true,
            question: true,
            reply: true,
            delegate_reply: true,
        });
        assert_eq!(full.len(), 10, "{full:?}");
        assert_eq!(full[8..], ["question_tool_offered", "transcript_lag"]);
        let budget = gaps(
            Channel::ClaudeCode,
            Shape {
                available: 2,
                description_chars: 40,
                ..Shape::default()
            },
        )
        .into_iter()
        .find(|gap| gap.code == "skill_listing_budget")
        .unwrap();
        assert!(budget.gap.contains("2 available skills hold 40 characters"));
    }

    /// Codex 0.172.0 reported each hash through its app-server request
    /// `hooks/list` on 2026-11-28, for the same declaration as a session flag,
    /// with the trust status `trusted` for the second one. A Codex release
    /// that changes its recipe passes this case. Only the opt-in Codex trial
    /// task, which runs the real binary, finds it.
    #[test]
    fn the_trust_hash_is_the_hash_that_codex_reported() {
        assert_eq!(
            codex_trust_hash(
                "PostToolUse",
                Some("apply_patch"),
                "/bin/ravel skills hook",
                8
            ),
            "sha256:d00e9d332dfb8f9fe51ab25c8d53e5f0950831b848461cc9bb49689d4c70acd7"
        );
        let command = shell_words(&[
            "/bin/ra vel",
            "skills",
            "hook",
            "--delivery",
            "/r/it's.json",
        ]);
        assert_eq!(
            command,
            "'/bin/ra vel' skills hook --delivery '/r/it'\\''s.json'"
        );
        assert_eq!(
            codex_trust_hash("SessionStart", None, &command, 6),
            "sha256:123e1554ff80d61728cac0240bcd2470f766f4e7020fc0885befd390abc7490d"
        );
    }

    #[test]
    fn a_shell_word_keeps_its_bytes_in_every_supported_shell() {
        assert_eq!(shell_words(&["a", ""]), "a ''");
        assert_eq!(shell_words(&["a\\b"]), "'a'\\\\'b'");
        assert_eq!(shell_words(&["'"]), "\\'");
        assert_eq!(
            shell_words(&["$HOME", "~", "=x", "a b"]),
            "'$HOME' '~' '=x' 'a b'"
        );
        // The control: sh reads each line back as the same words.
        let words = ["/p a/ravel", "it's", "a\\b", "", "$x", "\\'"];
        let line = shell_words(&words);
        let output = std::process::Command::new("/bin/sh")
            .args([
                "-c",
                &format!("for w in {line}; do printf '%s\\n' \"[$w]\"; done"),
            ])
            .output()
            .unwrap();
        let expected: String = words.iter().map(|word| format!("[{word}]\n")).collect();
        assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
    }

    #[test]
    fn codex_receives_the_developer_message_the_hooks_and_their_trust_record() {
        let hooks = [
            NativeHook {
                event: "delegate-start",
                native: "SubagentStart",
                matcher: None,
                skills: Vec::new(),
                timeout_ms: 5_000,
                blocks: false,
            },
            NativeHook {
                event: "after-write",
                native: "PostToolUse",
                matcher: Some("apply_patch"),
                skills: vec!["a:one".to_owned()],
                timeout_ms: 7_500,
                blocks: false,
            },
        ];
        let options = codex_options("/bin/ravel", "/r/delivery.json", "P \"1\"\n", &hooks);
        let start = "/bin/ravel skills hook --delivery /r/delivery.json --adapter codex --event \
                     delegate-start";
        let write = "/bin/ravel skills hook --delivery /r/delivery.json --adapter codex --event \
                     after-write";
        assert_eq!(
            options,
            [
                "-c".to_owned(),
                "developer_instructions=\"P \\\"1\\\"\\n\"".to_owned(),
                "-c".to_owned(),
                format!(
                    "hooks.SubagentStart=[{{hooks=[{{type=\"command\",command=\"{start}\",timeout=5}}]}}]"
                ),
                "-c".to_owned(),
                format!(
                    "hooks.PostToolUse=[{{matcher=\"apply_patch\",hooks=[{{type=\"command\",\
                     command=\"{write}\",timeout=8}}]}}]"
                ),
                "-c".to_owned(),
                format!(
                    "hooks.state={{\"/<session-flags>/config.toml:subagent_start:0:0\"=\
                     {{trusted_hash=\"{}\"}},\"/<session-flags>/config.toml:post_tool_use:0:0\"=\
                     {{trusted_hash=\"{}\"}}}}",
                    codex_trust_hash("SubagentStart", None, start, 5),
                    codex_trust_hash("PostToolUse", Some("apply_patch"), write, 8)
                ),
            ]
        );
        assert_eq!(
            shown_options(&options)[1],
            "developer_instructions=<skill-text>"
        );
        assert_eq!(shown_options(&options)[3], options[3]);
    }

    #[test]
    fn the_gaps_of_codex_follow_the_delivery() {
        let codes = |shape: Shape| -> Vec<&str> {
            gaps(Channel::Codex, shape)
                .into_iter()
                .map(|gap| gap.code)
                .collect()
        };
        assert_eq!(
            codes(Shape::default()),
            [
                "hooks_turned_off",
                "native_skill_shadowing",
                "hook_trust_hash",
                "login_shell_output",
                "resume_outside_ravel",
                "delegate_developer_message",
                "developer_message_argument",
                "delegate_compaction"
            ]
        );
        let full = codes(Shape {
            available: 1,
            description_chars: 4,
            handlers: true,
            after_write: true,
            question: true,
            reply: true,
            delegate_reply: true,
        });
        assert_eq!(full[1], "after_write_shell");
        assert_eq!(
            full[9..],
            [
                "pending_write_compaction",
                "native_skills_only",
                "question_tool_offered",
                "revised_question",
                "block_message_spill",
                "parent_reply",
                "reply_compaction"
            ]
        );
        let write = codes(Shape {
            after_write: true,
            ..Shape::default()
        });
        assert!(write.contains(&"pending_write_compaction"));
        assert!(!write.contains(&"parent_reply"));
        assert!(!write.contains(&"reply_compaction"));
        let reply = codes(Shape {
            reply: true,
            ..Shape::default()
        });
        assert!(!reply.contains(&"pending_write_compaction"));
        assert!(reply.contains(&"parent_reply"));
        assert!(reply.contains(&"reply_compaction"));
        assert_eq!(full_support(Channel::Codex, true).unwrap()["given"], true);
        assert!(full_support(Channel::Codex, false).is_none());
    }

    #[test]
    fn the_short_preamble_names_the_channels_of_its_own_harness() {
        let codex = short_preamble(Channel::Codex, "/r/delivery.json");
        assert!(codex.contains("The developer message holds"), "{codex}");
        assert!(!codex.contains("system prompt"), "{codex}");
        assert!(!codex.contains("native skills"), "{codex}");
        let claude = short_preamble(Channel::ClaudeCode, "/r/delivery.json");
        assert!(claude.contains("The system prompt holds"), "{claude}");
    }
}
