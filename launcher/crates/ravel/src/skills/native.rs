//! The channels of a Lua delivery on each route: which channel carries each
//! part, which hooks the route declares, and the gaps that remain
//! (docs/specs/skill-discovery.md, "Native delivery on a supported harness",
//! "Hooks on each harness" and "Gaps of each harness").
//!
//! A command route, and a harness route whose adapter delivers through the
//! prompt, carry the whole preamble in the prompt and no hook. The adapter
//! `claude-code` sends the preamble in an appended system-prompt file, the
//! available skills as session plugins and the hooks through `--settings`.
//! The prompt then holds the short preamble and the caller block.

use serde_json::{Map, Value, json};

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
            Route::Harness { .. } | Route::Command => Some(Channel::Prompt),
            Route::Computed => None,
        }
    }

    /// The name of the channel in the routing notice.
    pub fn name(self) -> &'static str {
        match self {
            Channel::Prompt => "prompt",
            Channel::ClaudeCode => "claude-code",
        }
    }

    /// Whether the route carries the handler of `hook`. Claude Code carries
    /// every handler of the six events.
    pub fn carries(self, _hook: &Hook) -> bool {
        match self {
            Channel::Prompt => false,
            Channel::ClaudeCode => true,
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

/// The native hook of one form event that a route declares: the event, its
/// native event, the applied skills whose handlers run there, and the native
/// timeout in milliseconds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeHook {
    pub event: &'static str,
    pub native: &'static str,
    pub matcher: Option<&'static str>,
    pub skills: Vec<String>,
    pub timeout_ms: i64,
}

/// The slack that the native timeout adds to the timeouts of the handlers
/// (docs/specs/skill-discovery.md#ravel-skills-hook).
const HOOK_SLACK_MS: i64 = 5_000;

/// The native hooks that `channel` declares for the applied skills, in the
/// order of the events of the form. Claude Code also declares Ravel's own
/// `SubagentStart` hook, which gives each delegate the delegate preamble, also
/// when no applied skill declares `delegate-start`.
pub fn hooks(channel: Channel, applied: &[(&str, &Facts)]) -> Vec<NativeHook> {
    if channel == Channel::Prompt {
        return Vec::new();
    }
    let mut hooks = Vec::new();
    for (event, _) in super::form::EVENTS {
        let mut skills: Vec<String> = Vec::new();
        let mut timeout_ms = 0;
        for (id, facts) in applied {
            for hook in facts.hooks.iter().filter(|hook| hook.event == event) {
                if !skills.iter().any(|skill| skill == id) {
                    skills.push((*id).to_owned());
                }
                if let Handler::Run {
                    timeout_ms: own, ..
                } = hook.handler
                {
                    timeout_ms += own;
                }
            }
        }
        if skills.is_empty() && event != "delegate-start" {
            continue;
        }
        let (native, matcher) = channel
            .native_event(event)
            .expect("an adapter maps each event of the form");
        hooks.push(NativeHook {
            event,
            native,
            matcher,
            skills,
            timeout_ms: timeout_ms + HOOK_SLACK_MS,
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
            after_write: applied
                .iter()
                .any(|(_, facts)| facts.hooks.iter().any(|hook| hook.event == "after-write")),
        }
    }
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
                gaps.push(Gap::new(
                    "after_write_shell",
                    "after-write sees no write through a shell command",
                    "the skill checks such files itself",
                ));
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
            gaps
        }
    }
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

/// The short preamble: the text of the prompt of a route whose adapter sends
/// the whole preamble natively
/// (docs/specs/skill-discovery.md#the-preamble-under-lua).
pub fn short_preamble(record: &str) -> String {
    let quoted = serde_json::to_string(record).expect("a JSON string encodes");
    format!(
        "Ravel skill delivery\n\nThe owner's configuration selected skills for this session. \
         They reached the session through the channels of the harness. The system prompt holds \
         the applied skills, the bare-name map and the obligations. The available skills are \
         native skills of the harness.\n\nThe delivery record is the file {quoted}, a JSON \
         string literal. When you cannot see the skills, read that record. Then follow its \
         instructions before work continues."
    )
}

/// The delegate preamble: the text that Ravel's own `SubagentStart` hook gives
/// each delegate (docs/specs/skill-discovery.md#the-preamble-under-lua).
/// Claude Code gives a delegate no appended system prompt, so the text never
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
        assert!(super::hooks(Channel::Prompt, &[("a:one", &one)]).is_empty());
    }

    #[test]
    fn the_settings_run_ravel_without_a_shell_with_whole_seconds() {
        let hooks = [NativeHook {
            event: "after-write",
            native: "PostToolUse",
            matcher: Some("Write|Edit|NotebookEdit"),
            skills: vec!["a:one".to_owned()],
            timeout_ms: 7_500,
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
        });
        assert_eq!(full.len(), 8, "{full:?}");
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
}
