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
//! the hooks with their trust record, each through `-c`. The adapter
//! `gemini-cli` sends the whole preamble as the context file of a generated
//! extension and the hooks in that extension, inside a session home
//! (`gemini_home.rs`). On each, the prompt holds the short preamble and the
//! caller block.

use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};

use super::delivery::Route;
use super::form::{Facts, Handler, Hook};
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
    /// The native channels of Gemini CLI: the extension `ravel-skills` in a
    /// session home.
    GeminiCli,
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
                adapter: "gemini-cli",
                ..
            } => Some(Channel::GeminiCli),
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
            Channel::GeminiCli => "gemini-cli",
        }
    }

    /// Whether the route carries the handler of `hook`. Claude Code and
    /// Codex carry every handler of the seven events. Gemini CLI has no
    /// compaction source of `SessionStart` and no delegate event, so it
    /// carries `inject` on `session-start` and `delegate-start` through the
    /// context file, and every handler of `prompt`, `after-write`, `question`
    /// and `reply` (docs/specs/skill-discovery.md#hooks-on-each-harness).
    pub fn carries(self, hook: &Hook) -> bool {
        match self {
            Channel::Prompt => false,
            Channel::ClaudeCode | Channel::Codex => true,
            Channel::GeminiCli => match hook.event {
                "session-start" | "delegate-start" => matches!(hook.handler, Handler::Inject(_)),
                "prompt" | "after-write" | "question" | "reply" => true,
                _ => false,
            },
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
            Channel::Codex => [
                ("applied", DEVELOPER_MESSAGE_CHANNEL),
                ("available", DEVELOPER_MESSAGE_CHANNEL),
                ("bareNames", DEVELOPER_MESSAGE_CHANNEL),
            ],
            Channel::GeminiCli => [
                ("applied", CONTEXT_FILE_CHANNEL),
                ("available", CONTEXT_FILE_CHANNEL),
                ("bareNames", CONTEXT_FILE_CHANNEL),
            ],
        }
    }

    /// The native event of a form event, and its matcher.
    pub fn native_event(self, event: &str) -> Option<(&'static str, Option<&'static str>)> {
        match self {
            Channel::Prompt => None,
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
            // Gemini CLI names its file tools `write_file` and `replace`
            // (`WRITE_FILE_TOOL_NAME` and `EDIT_TOOL_NAME` in the bundle of
            // 0.71.1). `session-start` and `delegate-start` have no native
            // hook: their `inject` text goes into the context file.
            Channel::GeminiCli => Some(match event {
                "prompt" => ("BeforeAgent", None),
                "after-write" => ("AfterTool", Some("write_file|replace")),
                // packages/core/src/tools/ask-user.ts at v0.71.1 names the
                // question tool. Gemini CLI reads a matcher as a regular
                // expression, so the anchors keep every other tool out.
                "question" => ("BeforeTool", Some("^ask_user$")),
                "reply" => ("AfterAgent", None),
                _ => return None,
            }),
        }
    }

    /// Whether Ravel declares its own `SubagentStart` hook on this channel,
    /// which gives each delegate the delegate preamble. Gemini CLI has no
    /// delegate event, and it sends the context file to each delegate.
    fn own_delegate_hook(self) -> bool {
        matches!(self, Channel::ClaudeCode | Channel::Codex)
    }
}

/// The channel of the applied skills on Claude Code.
pub const SYSTEM_FILE_CHANNEL: &str = "appended system-prompt file";
/// The channel of the available skills on Claude Code.
pub const PLUGINS_CHANNEL: &str = "session plugins";
/// The channel of every part on Codex.
pub const DEVELOPER_MESSAGE_CHANNEL: &str = "developer message";
/// The channel of every part on Gemini CLI.
pub const CONTEXT_FILE_CHANNEL: &str = "extension context file";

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
/// order of the events of the form. Claude Code and Codex also declare
/// Ravel's own `SubagentStart` hook, which gives each delegate the delegate
/// preamble, also when no applied skill declares `delegate-start`. Gemini CLI
/// declares no hook for an event without a native event: the check of hooks
/// refuses a handler there, except an `inject` that the context file holds.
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
        if skills.is_empty() && !(event == "delegate-start" && channel.own_delegate_hook()) {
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
    /// Whether an applied skill declares a handler of `prompt`,
    /// `after-write`, `question` or `reply`, which Gemini CLI runs as a
    /// native hook.
    pub turn_handlers: bool,
    /// Whether an applied skill declares a handler of `prompt`,
    /// `after-write` or `reply`, whose output reaches the model as hook
    /// context or as a message on Gemini CLI.
    pub context_handlers: bool,
    /// Whether an applied skill declares an `inject` handler of
    /// `session-start` or `delegate-start`, whose text the context file of
    /// Gemini CLI holds.
    pub context_injects: bool,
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
            turn_handlers: declares(applied, &["prompt", "after-write", "question", "reply"]),
            context_handlers: declares(applied, &["prompt", "after-write", "reply"]),
            context_injects: applied.iter().any(|(_, facts)| {
                facts.hooks.iter().any(|hook| {
                    matches!(hook.event, "session-start" | "delegate-start")
                        && matches!(hook.handler, Handler::Inject(_))
                })
            }),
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
        Channel::GeminiCli => gemini_gaps(shape),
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
    }
    if shape.reply {
        gaps.push(Gap::new(
            "block_message_spill",
            "Codex puts a block message of reply over about 2,500 tokens in a file, and the model \
             receives the path",
            "keep each block message short",
        ));
    }
    gaps
}

/// The gaps of a delivery on Gemini CLI, in the order of the gap table.
fn gemini_gaps(shape: Shape) -> Vec<Gap> {
    let mut gaps = Vec::new();
    if shape.turn_handlers {
        gaps.push(Gap::new(
            "hooks_turned_off",
            "the setting hooksConfig.enabled of Gemini CLI, or a hook name in hooksConfig.disabled, \
             can turn hooks off; the text of each skill then arrives, and no hook runs",
            "turn hooks on in the settings of Gemini CLI, or route the kind to a harness entry \
             whose hooks run",
        ));
    }
    if shape.after_write {
        gaps.push(after_write_shell());
    }
    gaps.push(shadowing());
    gaps.push(Gap::new(
        "extension_not_loaded",
        "an option -e or --extensions in the arguments of the route, or the setting \
         admin.extensions.enabled or security.allowedExtensions of Gemini CLI, can keep the \
         extension ravel-skills from loading; then no skill and no hook reaches the session",
        "leave the extensions of the kind unrestricted, or name ravel-skills in the option -e",
    ));
    gaps.push(Gap::new(
        "extension_context_omitted",
        "an agent whose definition omits extension context, such as the extraction agent of the \
         experimental auto memory, receives no skill, and Gemini CLI has no delegate hook",
        "leave the experimental auto memory off for a kind that needs its skills there",
    ));
    gaps.push(Gap::new(
        "agents_skills_unloaded",
        "the skills in ~/.agents/skills do not load, because the session home replaces the home \
         of Gemini CLI",
        "deliver such a skill through a skill source and the skill selection",
    ));
    gaps.push(Gap::new(
        "session_home_replaced_file",
        "a file that Gemini CLI replaces whole, such as a refreshed sign-in or its list of \
         trusted folders, changes only in the session home, which Ravel removes after the session",
        "repeat that change in Gemini CLI alone",
    ));
    if shape.context_handlers {
        gaps.push(Gap::new(
            "hook_context_data",
            "Gemini CLI frames hook context as data inside <hook_context> and escapes its angle \
             brackets, so the model gives a rule there less weight",
            "put a lasting rule in an inject handler of session-start, which goes into the context \
             file",
        ));
    }
    if shape.context_injects {
        gaps.push(Gap::new(
            "inject_every_agent",
            "the context file holds the inject text of session-start and of delegate-start, so \
             each text reaches the session and every delegate alike",
            "write such a text so that it holds for the session and for each delegate",
        ));
    }
    gaps.push(Gap::new(
        "resume_outside_ravel",
        "a resume of the session outside Ravel lacks the extension ravel-skills, because Ravel \
         removes the session home after the session",
        "start a new session through Ravel",
    ));
    if shape.question {
        gaps.push(question_tool_offered(
            "Gemini CLI",
            "ask_user",
            "in the interactive mode, and never in -p or ACP",
        ));
    }
    if shape.reply {
        gaps.push(Gap::new(
            "transcript_comments_removed",
            "Gemini CLI removes HTML comments from each text in its transcript, so texts holds \
             each text without them",
            "a handler that needs the comments reads reply, which holds every text of the turn \
             on Gemini CLI",
        ));
    }
    if shape.question {
        gaps.push(Gap::new(
            "delegate_question_unmarked",
            "the payload of a question in a delegate does not mark the delegate, so delegateId \
             is null",
            "a handler treats a question with a null delegateId as one that may come from a \
             delegate",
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
                          does",
        }),
        Channel::GeminiCli => json!({
            "given": true,
            "message": "the adapter gemini-cli carries every handler of the applied skills",
            "condition": "Gemini CLI loads the extension ravel-skills and runs its hooks: no \
                          extension selection or setting keeps the extension out, and \
                          hooksConfig.enabled and hooksConfig.disabled do not turn its hooks off",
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

/// The extension that the adapter `gemini-cli` generates in the session
/// home, and its files relative to the session home
/// (docs/specs/skill-discovery.md#gemini-cli).
pub const GEMINI_EXTENSION: &str = "ravel-skills";
pub const GEMINI_MANIFEST_FILE: &str = ".gemini/extensions/ravel-skills/gemini-extension.json";
pub const GEMINI_CONTEXT_FILE: &str = ".gemini/extensions/ravel-skills/GEMINI.md";
pub const GEMINI_HOOKS_FILE: &str = ".gemini/extensions/ravel-skills/hooks/hooks.json";
/// The variable that names the home of Gemini CLI.
pub const GEMINI_CLI_HOME: &str = "GEMINI_CLI_HOME";
/// What the preview shows in place of the path of the session home.
pub const SESSION_HOME_SHOWN: &str = "<session home>";

/// The manifest of the extension `ravel-skills`. Gemini CLI 0.71.1 needs
/// `name` and `version`, and it reads the context file `GEMINI.md` of the
/// extension by default (`loadExtensionConfig` and `getContextFileNames` in
/// its bundle).
pub fn gemini_manifest() -> String {
    format!(
        "{}\n",
        json!({
            "name": GEMINI_EXTENSION,
            "version": env!("CARGO_PKG_VERSION"),
            "description": "The skills that Ravel delivered for one session.",
        })
    )
}

/// The command of a native hook of Gemini CLI. Gemini CLI 0.71.1 runs it
/// with `bash -c` and no login profile (`getShellConfiguration` in its
/// bundle), so the quoting of `shell_words` holds.
pub fn gemini_command(ravel: &str, record: &str, event: &str) -> String {
    shell_words(&[
        ravel,
        "skills",
        "hook",
        "--delivery",
        record,
        "--adapter",
        "gemini-cli",
        "--event",
        event,
    ])
}

/// `hooks/hooks.json` of the extension: one command hook for each native
/// hook, which runs `ravel skills hook`. The timeout of Gemini CLI is in
/// milliseconds (docs/hooks/reference.md of the bundle of 0.71.1, "Hook
/// configuration"). Each hook has a name, so the owner can turn it off by
/// name in `hooksConfig.disabled`.
pub fn gemini_hooks(ravel: &str, record: &str, hooks: &[NativeHook]) -> String {
    let mut events = Map::new();
    for hook in hooks {
        let mut group = json!({
            "hooks": [{
                "type": "command",
                "name": format!("{GEMINI_EXTENSION}:{}", hook.event),
                "command": gemini_command(ravel, record, hook.event),
                "timeout": hook.timeout_ms,
            }],
        });
        if let Some(matcher) = hook.matcher {
            group["matcher"] = json!(matcher);
        }
        events.insert(hook.native.to_owned(), json!([group]));
    }
    format!("{}\n", json!({ "hooks": events }))
}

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
        Channel::Codex => {
            "The developer message holds the applied skills, the catalogue of the available \
             skills, the bare-name map and the obligations."
        }
        Channel::GeminiCli => {
            "The context file of the extension ravel-skills holds the applied skills, the \
             catalogue of the available skills, the bare-name map and the obligations."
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

/// The delegate preamble: the text that Ravel's own `SubagentStart` hook gives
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
    use crate::skills::form::Origin;

    fn facts(hooks: Vec<Hook>) -> Facts {
        Facts {
            description: Some(("D.".to_owned(), Origin::Metadata)),
            hooks,
            ..Facts::default()
        }
    }

    #[test]
    fn claude_code_declares_each_event_with_a_handler_and_always_subagent_start() {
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
                (
                    "after-write",
                    "PostToolUse",
                    Some("Write|Edit|NotebookEdit"),
                    7_500
                ),
                ("reply", "Stop", None, 6_000),
            ]
        );
        assert!(hooks[0].skills.is_empty());
        assert_eq!(hooks[1].skills, ["a:one"]);
        assert_eq!(
            hooks.iter().map(|hook| hook.blocks).collect::<Vec<_>>(),
            [false, false, true]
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
            (
                Channel::GeminiCli,
                vec![("question", "BeforeTool", Some("^ask_user$"))],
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
            ..Shape::default()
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
                "developer_message_argument"
            ]
        );
        let full = codes(Shape {
            available: 1,
            description_chars: 4,
            handlers: true,
            after_write: true,
            question: true,
            reply: true,
            ..Shape::default()
        });
        assert_eq!(full[1], "after_write_shell");
        assert_eq!(
            full[8..],
            [
                "native_skills_only",
                "question_tool_offered",
                "block_message_spill"
            ]
        );
        assert_eq!(full.len(), 11, "{full:?}");
        assert_eq!(full_support(Channel::Codex, true).unwrap()["given"], true);
        assert!(full_support(Channel::Codex, false).is_none());
    }

    #[test]
    fn gemini_cli_carries_inject_at_the_start_and_every_handler_of_a_turn() {
        let inject = |event| Hook {
            event,
            handler: Handler::Inject("a.md".to_owned()),
        };
        let run = |event| Hook {
            event,
            handler: Handler::Run {
                argv: vec!["x".to_owned()],
                timeout_ms: 1_000,
            },
        };
        let gemini = Channel::GeminiCli;
        for event in ["session-start", "delegate-start"] {
            assert!(gemini.carries(&inject(event)), "{event}");
            assert!(!gemini.carries(&run(event)), "{event}");
        }
        for event in ["prompt", "after-write", "question", "reply"] {
            assert!(gemini.carries(&run(event)), "{event}");
        }
        for channel in [Channel::ClaudeCode, Channel::Codex] {
            assert!(channel.carries(&run("question")));
        }
        assert!(!Channel::Prompt.carries(&run("question")));
        assert!(!gemini.carries(&run("delegate-reply")));
        let route = Route::Harness {
            entry: "g",
            adapter: "gemini-cli",
        };
        assert_eq!(Channel::of(route), Some(Channel::GeminiCli));
        assert_eq!(gemini.parts()[1], ("available", CONTEXT_FILE_CHANNEL));
    }

    #[test]
    fn gemini_cli_declares_a_hook_for_each_turn_event_and_none_of_its_own() {
        let one = facts(vec![
            Hook {
                event: "session-start",
                handler: Handler::Inject("start.md".to_owned()),
            },
            Hook {
                event: "after-write",
                handler: Handler::Run {
                    argv: vec!["x".to_owned()],
                    timeout_ms: 2_500,
                },
            },
            Hook {
                event: "reply",
                handler: Handler::Inject("unused.md".to_owned()),
            },
        ]);
        let hooks = hooks(Channel::GeminiCli, &[("a:one", &one)]);
        let shown: Vec<(&str, &str, Option<&str>, i64)> = hooks
            .iter()
            .map(|hook| (hook.event, hook.native, hook.matcher, hook.timeout_ms))
            .collect();
        assert_eq!(
            shown,
            [
                (
                    "after-write",
                    "AfterTool",
                    Some("write_file|replace"),
                    7_500
                ),
                ("reply", "AfterAgent", None, 5_000),
            ]
        );
        // No applied hook gives no native hook, because Ravel has no
        // delegate hook of its own there.
        assert!(super::hooks(Channel::GeminiCli, &[("a:one", &facts(Vec::new()))]).is_empty());

        let json: Value =
            serde_json::from_str(&gemini_hooks("/bin/ravel", "/r/delivery.json", &hooks)).unwrap();
        assert_eq!(
            json["hooks"]["AfterTool"],
            json!([{
                "matcher": "write_file|replace",
                "hooks": [{
                    "type": "command",
                    "name": "ravel-skills:after-write",
                    "command": "/bin/ravel skills hook --delivery /r/delivery.json --adapter \
                                gemini-cli --event after-write",
                    "timeout": 7_500,
                }],
            }])
        );
        assert_eq!(json["hooks"]["AfterAgent"][0].get("matcher"), None);
        let manifest: Value = serde_json::from_str(&gemini_manifest()).unwrap();
        assert_eq!(manifest["name"], "ravel-skills");
        assert!(manifest["version"].is_string());
    }

    #[test]
    fn the_gaps_of_gemini_cli_follow_the_delivery() {
        let codes = |shape: Shape| -> Vec<&str> {
            gaps(Channel::GeminiCli, shape)
                .into_iter()
                .map(|gap| gap.code)
                .collect()
        };
        assert_eq!(
            codes(Shape::default()),
            [
                "native_skill_shadowing",
                "extension_not_loaded",
                "extension_context_omitted",
                "agents_skills_unloaded",
                "session_home_replaced_file",
                "resume_outside_ravel"
            ]
        );
        let full = codes(Shape {
            handlers: true,
            after_write: true,
            question: true,
            reply: true,
            turn_handlers: true,
            context_handlers: true,
            context_injects: true,
            ..Shape::default()
        });
        assert_eq!(full[..2], ["hooks_turned_off", "after_write_shell"]);
        assert!(full.contains(&"hook_context_data"), "{full:?}");
        assert!(full.contains(&"inject_every_agent"), "{full:?}");
        assert_eq!(
            full[10..],
            [
                "question_tool_offered",
                "transcript_comments_removed",
                "delegate_question_unmarked"
            ]
        );
        assert_eq!(full.len(), 13, "{full:?}");
        // A skill whose only handler is question turns hooks on, but it adds
        // no hook context.
        let question = codes(Shape {
            handlers: true,
            question: true,
            turn_handlers: true,
            ..Shape::default()
        });
        assert_eq!(question[0], "hooks_turned_off");
        assert!(!question.contains(&"hook_context_data"), "{question:?}");
        let support = full_support(Channel::GeminiCli, true).unwrap();
        assert_eq!(support["given"], true);
        assert!(
            support["condition"]
                .as_str()
                .unwrap()
                .contains("hooksConfig.enabled")
        );
    }

    #[test]
    fn the_short_preamble_names_the_channels_of_its_own_harness() {
        let codex = short_preamble(Channel::Codex, "/r/delivery.json");
        assert!(codex.contains("The developer message holds"), "{codex}");
        assert!(!codex.contains("system prompt"), "{codex}");
        assert!(!codex.contains("native skills"), "{codex}");
        let claude = short_preamble(Channel::ClaudeCode, "/r/delivery.json");
        assert!(claude.contains("The system prompt holds"), "{claude}");
        let gemini = short_preamble(Channel::GeminiCli, "/r/delivery.json");
        assert!(
            gemini.contains("The context file of the extension ravel-skills"),
            "{gemini}"
        );
        assert!(!gemini.contains("system prompt"), "{gemini}");
    }
}
