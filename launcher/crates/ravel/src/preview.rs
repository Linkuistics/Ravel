//! `ravel preview-session`: the evaluated preview of a Lua launch
//! (docs/specs/skill-discovery.md#ravel-preview-session).
//!
//! The preview runs every step of the order of a Lua launch up to the result
//! channel, through the same code as `start-session`. It allocates no result
//! channel, writes no routing notice and launches
//! nothing. It is the one output that shows a prompt body.

use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::{self, Write as _};

use serde_json::{Value, json};

use crate::authority;
use crate::cancellation::{self, Handlers, Signal};
use crate::choice::{self, Choice, Selected};
use crate::cli::RunArgs;
use crate::config_worker::harness::RunSetup;
use crate::languages;
use crate::refusal::{EXIT_MALFORMED, EXIT_WORKER, Failure, Refusal, Stage};
use crate::run;
use crate::selection::Texts;
use crate::signal_state;
use crate::skills::delivery::SkillDelivery;
use crate::skills::native;

/// The command, as a remedy names it.
const COMMAND: &str = "preview-session";

/// The value that the preview shows for the result channel, which it never
/// allocates.
const RESULT_CHANNEL: &str = "<result channel>";

/// The code of the warning for an argument that holds the whole original
/// prompt.
const ORIGINAL_PROMPT_ARGUMENT: &str = "original_prompt_argument";

/// Preview the launch that `args` describes, and write the report to standard
/// output.
///
/// The handlers of INT, TERM and HUP stay installed through the evaluation
/// and the capture, as they do for `start-session`, so that a signal stops
/// the worker or the capture and the preview refuses with the same code.
pub fn run(args: &RunArgs) -> Result<(), Failure> {
    run::reentry(COMMAND)?;
    signal_state::recorded()?;
    let mut handlers = Handlers::new();
    let mut source = "selection".to_owned();
    let report = handlers
        .begin()
        .map_err(|error| {
            unavailable(COMMAND, "cancellation_unavailable", &error.to_string()).into()
        })
        .and_then(|()| preview(args, &mut source));
    let (signal, reports) = handlers.finalise(None);
    let report = settle(COMMAND, report, signal, &reports, &source)?;
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(report.as_bytes())
        .and_then(|()| stdout.flush())
        .map_err(|error| {
            unavailable(
                COMMAND,
                "output_unavailable",
                &format!("Ravel cannot write the preview to standard output: {error}"),
            )
            .into()
        })
}

/// Steps 1 to 5 of the order of a Lua launch, then the report.
fn preview(args: &RunArgs, source: &mut String) -> Result<String, Failure> {
    let exit_dir = args.exit_dir.as_deref().map(run::exit_dir).transpose()?;
    // The preview reads a Lua configuration only. The language of the entry
    // decides, so an entry of another language refuses here, before its
    // settings could refuse. An entry that cannot be found refuses in
    // `prepare`, after the settings and the inputs, as `start-session` does.
    let home = std::env::var_os("HOME");
    if let Ok(cwd) = std::env::current_dir()
        && let Ok(entry) =
            authority::resolve(args.selection.config.as_deref(), &cwd, home.as_deref())
        && !entry.engine.reads_skill_form
    {
        return Err(Refusal::new(
            "command_language_unsupported",
            Stage::Cli,
            EXIT_MALFORMED,
            format!(
                "preview-session previews a Lua launch, and the configuration entry {} is {}",
                entry.path,
                languages::name(entry.engine)
            ),
            "inspect the skill sources of that configuration with `ravel skills resolve`, or \
             move the configuration to config.lua",
        )
        .source(entry.path.clone())
        .into());
    }
    let prepared = choice::prepare(&args.selection)?;
    *source = prepared.entry.display();
    let setup = RunSetup {
        entry: signal_state::entry(),
        exit_dir,
        skill_directories: None,
    };
    let Selected { choice, .. } = choice::choose_prepared(prepared, &setup)?;
    // What the script printed, and the reports of the worker, go to standard
    // error, as they do for `start-session`. Standard output holds only the
    // report.
    eprint!("{}", choice.diagnostics.to_text());
    for report in &choice.operational {
        eprintln!("ravel: {report}");
    }
    let preview = Preview::of(&choice);
    Ok(if args.json {
        format!("{}\n", preview.to_json())
    } else {
        preview.to_text()
    })
}

/// A signal that arrived after the last look of the evaluation wins over the
/// report, and over a refusal, which the cancellation keeps. A report of the
/// signal state joins a refusal, or replaces the report. `command` names the
/// command to run again.
pub(crate) fn settle(
    command: &str,
    report: Result<String, Failure>,
    signal: Option<Signal>,
    reports: &[io::Error],
    source: &str,
) -> Result<String, Failure> {
    let report = match (report, signal) {
        (Err(failure), _) if failure.refusal.signal.is_some() => Err(failure),
        (Err(failure), Some(signal)) => Err(cancellation::refusal(signal, source)
            .report(
                &format!("original failure:\n{}", failure.to_text()),
                "correct the original failure if the signal was not meant",
            )
            .into()),
        (Ok(_), Some(signal)) => Err(cancellation::refusal(signal, source).into()),
        (report, None) => report,
    };
    let mut reports = reports.iter().map(ToString::to_string);
    match report {
        Ok(report) => match reports.next() {
            None => Ok(report),
            Some(first) => Err(reports
                .fold(
                    unavailable(command, "signal_state_unavailable", &first),
                    |refusal, report| {
                        refusal.report(&report, "inspect the signal state of the process")
                    },
                )
                .into()),
        },
        Err(mut failure) => {
            for report in reports {
                failure.refusal = failure
                    .refusal
                    .report(&report, "inspect the signal state of the process");
            }
            Err(failure)
        }
    }
}

/// A process or output error of `command`, which runs it again in the remedy.
pub(crate) fn unavailable(command: &str, code: &'static str, message: &str) -> Refusal {
    Refusal::new(
        code,
        Stage::Exec,
        EXIT_WORKER,
        message,
        format!("correct the named process or output error and run {command} again"),
    )
}

/// A text that the launch would place, at its place.
struct Placed<'a> {
    /// `prompt` for a harness route, or the name of a marker.
    place: &'static str,
    text: &'a str,
}

/// A limitation of the route: a gap of its delivery, or a warning.
struct Limitation {
    code: &'static str,
    warning: bool,
    message: String,
    alternative: String,
}

/// What the preview reports, taken from the choice that `start-session`
/// would launch.
struct Preview<'a> {
    choice: &'a Choice,
    delivery: Option<&'a SkillDelivery>,
    /// The arguments with a placeholder in each place of a text that Ravel
    /// places.
    shown: Vec<String>,
    /// The names that the managed process would receive, with their values.
    set: Vec<(String, String)>,
    /// The names that the managed process would not inherit.
    removed: Vec<String>,
    limitations: Vec<Limitation>,
    prompt: Vec<Placed<'a>>,
}

impl<'a> Preview<'a> {
    fn of(choice: &'a Choice) -> Self {
        let delivery = choice.delivery.as_ref();
        let original = choice.inputs.prompt.text.as_str();
        let texts = match delivery {
            Some(delivered) => Texts {
                prompt: &delivered.prompt,
                original,
                preamble: &delivered.preamble,
                options: &delivered.options,
                shown_options: &delivered.shown_options,
            },
            None => Texts::plain(original),
        };
        let shown = choice
            .command
            .shown
            .clone()
            .unwrap_or_else(|| choice.command.args.clone());

        // The environment of the launch, from the functions that the launch
        // itself calls. The result channel sets `RAVEL_EXIT_FILE` after the
        // scrub.
        let record = delivery.map(|delivered| OsString::from(&delivered.record_path));
        let mut granted = run::skill_environment(None, record.as_ref());
        if let Some(version) = &choice.notice {
            granted.extend(version.directories.describe(
                "<private OpenCode package>",
                delivery.and_then(|d| d.opencode.as_ref()),
            ));
        }
        if delivery.is_some_and(crate::skills::turn_state::needed) {
            granted.push((
                crate::skills::turn_state::VARIABLE.into(),
                "<private turn state>".into(),
            ));
        }
        let mut set = vec![(ravel_exit_file().to_owned(), RESULT_CHANNEL.to_owned())];
        set.extend(granted.iter().map(|(name, value)| {
            (
                name.to_string_lossy().into_owned(),
                value.to_string_lossy().into_owned(),
            )
        }));
        let removed = run::scrubbed(None, record.as_ref())
            .into_iter()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| !set.iter().any(|(set, _)| set == name))
            .collect();

        let mut limitations: Vec<Limitation> = match delivery {
            None => Vec::new(),
            Some(delivered) => delivered
                .gaps
                .iter()
                .map(|gap| Limitation {
                    code: gap.code,
                    warning: false,
                    message: gap.gap.clone(),
                    alternative: gap.alternative.to_owned(),
                })
                .collect(),
        };
        // A placeholder stands for each text that Ravel places, so an
        // argument that still holds the whole original prompt holds a copy
        // that the script wrote (docs/specs/skill-discovery.md#the-prepared-prompt-and-the-markers).
        limitations.extend(
            shown
                .iter()
                .enumerate()
                .filter(|(_, argument)| !original.is_empty() && argument.contains(original))
                .map(|(index, _)| Limitation {
                    code: ORIGINAL_PROMPT_ARGUMENT,
                    warning: true,
                    message: format!(
                        "argument {} holds the whole original prompt, so the routing notice and \
                         the process list show those bytes",
                        index + 1
                    ),
                    alternative: "place the task with ravel.original_prompt or ravel.prompt \
                                  instead of copying request.originalPrompt into an argument"
                        .to_owned(),
                }),
        );

        let harness = choice
            .notice
            .as_ref()
            .and_then(|notice| notice.form.get("form"))
            .and_then(Value::as_str)
            == Some("harness");
        let prompt = if harness {
            vec![Placed {
                place: "prompt",
                text: texts.prompt,
            }]
        } else {
            choice
                .command
                .markers
                .iter()
                .map(|marker| Placed {
                    place: marker.name(),
                    text: marker.text(&texts),
                })
                .collect()
        };
        Preview {
            choice,
            delivery,
            shown,
            set,
            removed,
            limitations,
            prompt,
        }
    }

    /// The line about full skill support, for a delivery whose applied
    /// skills declare a hook.
    fn full_support(&self) -> Value {
        self.delivery
            .and_then(|delivered| native::full_support(delivered.channel, delivered.handlers))
            .unwrap_or(Value::Null)
    }

    fn form(&self) -> serde_json::Map<String, Value> {
        self.choice
            .notice
            .as_ref()
            .map(|notice| notice.form.clone())
            .unwrap_or_default()
    }

    fn decision(&self) -> Value {
        self.choice
            .notice
            .as_ref()
            .map_or(Value::Null, |notice| notice.decision.clone())
    }

    fn to_json(&self) -> Value {
        let choice = self.choice;
        let command = &choice.command;
        let effort = Some(&command.effort).filter(|effort| !effort.is_empty());
        let mut route = json!({
            "provider": command.provider,
            "model": command.model,
            "effort": effort,
            "reason": command.reason,
        });
        if let Some(version) = &choice.notice
            && !version.directories.roots().is_empty()
        {
            route["directories"] = json!(version.directories.roots());
        }
        for (name, value) in self.form() {
            route[name] = value;
        }
        json!({
            "schemaVersion": 1,
            "evaluation": {
                "configuration": {
                    "path": choice.entry.path,
                    "language": "lua",
                    "version": choice.version,
                    "modules": choice.modules.iter().map(crate::config_worker::Module::to_json).collect::<Vec<_>>(),
                },
                "reads": choice.reads.iter().map(crate::config_worker::Read::to_json).collect::<Vec<_>>(),
                "harnessRuns": choice.runs.iter().map(crate::config_worker::harness::RunRecord::to_json).collect::<Vec<_>>(),
                "route": route,
                "decision": self.decision(),
            },
            "commandLine": {
                "program": command.program,
                "executable": choice.executable.path,
                "resolution": choice.executable.to_text(),
                "args": self.shown,
            },
            "environment": {
                "set": self.set.iter().map(|(name, value)| json!({"name": name, "value": value})).collect::<Vec<_>>(),
                "removed": self.removed,
            },
            "delivery": self.delivery.map(|delivered| {
                let [applied, available, bare_names] = delivered.channel.parts();
                json!({
                    "recordPath": delivered.record_path,
                    "mode": delivered.channel.name(),
                    "sources": delivered.sources.iter().map(|source| json!({
                        "namespace": source.namespace,
                        "place": source.place,
                        "resourceDigest": source.digest,
                    })).collect::<Vec<_>>(),
                    "parts": [
                        {"part": "applied", "skills": delivered.applied, "channel": applied.1},
                        {"part": "available", "skills": delivered.available, "channel": available.1},
                        {"part": "bareNames", "names": delivered.bare_names.iter().map(|(name, id)| json!({
                            "name": name,
                            "id": id,
                        })).collect::<Vec<_>>(), "channel": bare_names.1},
                    ],
                    "generatedFiles": delivered.generated.iter().map(|(path, holds)| json!({
                        "path": path,
                        "holds": holds,
                    })).collect::<Vec<_>>(),
                    "hooks": delivered.hooks.iter().map(|hook| json!({
                        "event": hook.event,
                        "native": hook.native,
                        "matcher": hook.matcher,
                        "skills": hook.skills,
                        "blocks": hook.blocks,
                    })).collect::<Vec<_>>(),
                    "fullSkillSupport": self.full_support(),
                })
            }),
            "limitations": self.limitations.iter().map(|limitation| json!({
                "code": limitation.code,
                "kind": if limitation.warning { "warning" } else { "gap" },
                "message": limitation.message,
                "alternative": limitation.alternative,
            })).collect::<Vec<_>>(),
            "prompt": self.prompt.iter().map(|placed| json!({
                "place": placed.place,
                "bytes": placed.text.len(),
                "text": placed.text,
            })).collect::<Vec<_>>(),
        })
    }

    fn to_text(&self) -> String {
        let choice = self.choice;
        let command = &choice.command;
        let mut text = String::new();

        let _ = writeln!(text, "Evaluation");
        let _ = writeln!(
            text,
            "  configuration: {} (lua), version {}",
            choice.entry.path, choice.version
        );
        for module in choice.modules.iter().skip(1) {
            let _ = writeln!(text, "  module: {} ({} bytes)", module.name, module.bytes);
        }
        if choice.reads.is_empty() {
            let _ = writeln!(text, "  reads: none");
        }
        for read in &choice.reads {
            let _ = writeln!(
                text,
                "  read: {} in the {} phase, {} bytes, sha256 {}",
                read.measured.name,
                read.phase.name(),
                read.measured.bytes,
                read.measured.sha256
            );
        }
        if choice.runs.is_empty() {
            let _ = writeln!(text, "  harness runs: none");
        }
        for run in &choice.runs {
            let mut line = format!("  harness run: {} {}", run.harness, run.status);
            if let Some(code) = run.exit_code {
                let _ = write!(line, ", exit {code}");
            }
            if let Some(signal) = &run.signal {
                let _ = write!(line, ", signal {signal}");
            }
            let _ = writeln!(text, "{line}, {} ms", run.elapsed_ms);
            if let Some(adapter) = run.adapter {
                text.push_str(&crate::adapters::account_text(
                    &crate::adapters::account_warnings(adapter),
                    "    ",
                ));
            }
        }
        let form = self.form();
        let route = match (
            form.get("harness").and_then(Value::as_str),
            form.get("adapter").and_then(Value::as_str),
        ) {
            (Some(harness), Some(adapter)) => {
                format!("the harness entry {harness} through the adapter {adapter}")
            }
            _ => format!("the command {}", command.program),
        };
        let _ = writeln!(text, "  route: {route}");
        if let Some(warnings) = form.get("accountWarnings") {
            text.push_str(&crate::adapters::account_text(warnings, "    "));
        }
        let effort = if command.effort.is_empty() {
            "none"
        } else {
            &command.effort
        };
        let _ = writeln!(
            text,
            "  provider {}, model {}, effort {effort}",
            command.provider, command.model
        );
        if let Some(version) = &choice.notice {
            for root in version.directories.roots() {
                let _ = writeln!(text, "  requested directory: {root:?}");
            }
        }
        let _ = writeln!(text, "  reason: {}", command.reason);
        if let Some(decision) = self.decision().as_object() {
            let _ = writeln!(
                text,
                "  warning decision_tools. {}",
                crate::adapters::DECISION_TOOLS
            );
            let field = |name: &str| {
                decision
                    .get(name)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned()
            };
            let _ = writeln!(
                text,
                "  decision: outcome {}, chosen name {}",
                field("outcome"),
                field("choice")
            );
        }

        let _ = writeln!(text, "\nCommand line");
        let _ = writeln!(text, "  program: {}", command.program);
        let _ = writeln!(text, "  executable: {}", choice.executable.to_text());
        if self.shown.is_empty() {
            let _ = writeln!(text, "  arguments: none");
        }
        for (index, argument) in self.shown.iter().enumerate() {
            let _ = writeln!(text, "  argument {}: {argument:?}", index + 1);
        }
        for (name, value) in &self.set {
            let _ = writeln!(text, "  environment: set {name} to {value}");
        }
        for name in &self.removed {
            let _ = writeln!(text, "  environment: remove {name}");
        }

        let _ = writeln!(text, "\nDelivery");
        match self.delivery {
            None => {
                let _ = writeln!(
                    text,
                    "  none: the skill selection is empty, so the prompt is the original prompt"
                );
            }
            Some(delivered) => {
                let _ = writeln!(text, "  record: {}", delivered.record_path);
                for source in &delivered.sources {
                    let _ = writeln!(
                        text,
                        "  source: the namespace {} from the {} place, captured as {}",
                        source.namespace, source.place, source.digest
                    );
                }
                let list = |items: &[String]| {
                    if items.is_empty() {
                        "none".to_owned()
                    } else {
                        items.join(", ")
                    }
                };
                let [applied, available, bare_names] = delivered.channel.parts();
                let mode = match delivered.channel {
                    native::Channel::Prompt => "through the prompt".to_owned(),
                    native::Channel::ClaudeCode => {
                        "native, through the channels of Claude Code".to_owned()
                    }
                    native::Channel::Codex => "native, through the channels of Codex".to_owned(),
                    native::Channel::OpenCode => {
                        "native, through the server context of OpenCode".to_owned()
                    }
                };
                let _ = writeln!(text, "  mode: {mode}");
                let _ = writeln!(
                    text,
                    "  applied skills, through the {}: {}",
                    applied.1,
                    list(&delivered.applied)
                );
                let _ = writeln!(
                    text,
                    "  available skills, through the {}: {}",
                    available.1,
                    list(&delivered.available)
                );
                let names: Vec<String> = delivered
                    .bare_names
                    .iter()
                    .map(|(name, id)| format!("{name} names {id}"))
                    .collect();
                let _ = writeln!(
                    text,
                    "  bare names, through the {}: {}",
                    bare_names.1,
                    list(&names)
                );
                if delivered.generated.is_empty() {
                    let _ = writeln!(text, "  generated files: none");
                }
                for (path, holds) in &delivered.generated {
                    let _ = writeln!(text, "  generated file: {path}, {holds}");
                }
                if delivered.hooks.is_empty() {
                    let _ = writeln!(text, "  hooks: none");
                }
                for hook in &delivered.hooks {
                    let skills = if hook.skills.is_empty() {
                        "Ravel's own hook alone".to_owned()
                    } else {
                        hook.skills.join(", ")
                    };
                    let matcher = hook
                        .matcher
                        .map(|matcher| format!(" with the matcher {matcher}"))
                        .unwrap_or_default();
                    let blocks = if hook.blocks {
                        ", with a handler that can block"
                    } else {
                        ""
                    };
                    let _ = writeln!(
                        text,
                        "  hook: {} as the native event {}{matcher}, for {skills}{blocks}",
                        hook.event, hook.native
                    );
                }
            }
        }

        let _ = writeln!(text, "\nLimitations");
        if self.limitations.is_empty() {
            let _ = writeln!(text, "  none");
        }
        let support = self.full_support();
        if !support.is_null() {
            let line = if support["given"] == true {
                format!(
                    "  full skill support: yes, because {}, on the condition that {}",
                    support["message"].as_str().unwrap_or_default(),
                    support["condition"].as_str().unwrap_or_default()
                )
            } else {
                format!(
                    "  full skill support: no, because {}",
                    support["message"].as_str().unwrap_or_default()
                )
            };
            let _ = writeln!(text, "{line}");
        }
        for limitation in &self.limitations {
            let kind = if limitation.warning { "warning" } else { "gap" };
            let _ = writeln!(
                text,
                "  {kind} {}: {}. Alternative: {}.",
                limitation.code, limitation.message, limitation.alternative
            );
        }

        let _ = writeln!(text, "\nPrompt");
        if self.prompt.is_empty() {
            let _ = writeln!(
                text,
                "  none: the route holds no prompt marker, so it receives no prompt and no skill \
                 text"
            );
        }
        // The exact bytes of each place. The newline before each END line
        // belongs to the delimiter, and the BEGIN line gives the byte count.
        for placed in &self.prompt {
            let _ = writeln!(
                text,
                "----- BEGIN {}, {} bytes -----",
                placed.place,
                placed.text.len()
            );
            text.push_str(placed.text);
            let _ = writeln!(text, "\n----- END {} -----", placed.place);
        }
        text
    }
}

/// `RAVEL_EXIT_FILE`, which the result channel of a launch sets.
fn ravel_exit_file() -> &'static str {
    #[cfg(test)]
    {
        crate::completion::EXIT_FILE_VARIABLE
    }
    #[cfg(not(test))]
    {
        ravel::EXIT_FILE_VARIABLE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::selection::Marker;

    #[test]
    fn a_late_signal_overrules_the_report_and_keeps_a_refusal() {
        let signal = Signal::of(libc::SIGTERM).unwrap();
        let cancelled = settle(
            COMMAND,
            Ok("report".to_owned()),
            Some(signal),
            &[],
            "config.lua",
        )
        .unwrap_err();
        assert_eq!(cancelled.refusal.code, "selection_cancelled");
        assert_eq!(cancelled.refusal.signal, Some(signal));

        let refused: Failure = Refusal::new(
            "skill_not_found",
            Stage::Skills,
            3,
            "the skill a:b does not exist",
            "name a skill that exists",
        )
        .into();
        let cancelled = settle(COMMAND, Err(refused), Some(signal), &[], "config.lua").unwrap_err();
        assert_eq!(cancelled.refusal.code, "selection_cancelled");
        let text = cancelled.to_text();
        assert!(text.contains("skill_not_found"), "{text}");
    }

    #[test]
    fn a_report_of_the_signal_state_replaces_the_report() {
        let reports = [io::Error::other("final mask release: failed")];
        let failure = settle(
            COMMAND,
            Ok("report".to_owned()),
            None,
            &reports,
            "config.lua",
        )
        .unwrap_err();
        assert_eq!(failure.refusal.code, "signal_state_unavailable");
        assert!(failure.refusal.message.contains("final mask release"));
    }

    #[test]
    fn each_marker_names_itself() {
        assert_eq!(
            [Marker::Prompt, Marker::Original, Marker::Preamble].map(Marker::name),
            ["ravel.prompt", "ravel.original_prompt", "ravel.preamble"]
        );
    }
}
