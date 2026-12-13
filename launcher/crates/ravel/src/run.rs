//! Compose the configuration script choice with its own ephemeral result channel and runner.
use std::ffi::{OsStr, OsString};
use std::io::{self, Write as _};
use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[cfg(test)]
use crate::completion::{EXIT_FILE_VARIABLE, SessionChannel};
use keyed_launch::{Argv, End, Escalation, Group, Launch, LaunchEvent};
#[cfg(not(test))]
use ravel::{EXIT_FILE_VARIABLE, SessionChannel};
use serde_json::json;

use crate::choice::{self, Selected};
use crate::cli::RunArgs;
use crate::config_worker::harness::RunSetup;
use crate::environment::{CONFIG_RUN, LAUNCH_CONTROLS};
use crate::refusal::{EXIT_MALFORMED, EXIT_REFUSED, EXIT_WORKER, Failure, Refusal, Stage};
use crate::signal_state;
use crate::skills::delivery::SKILL_DELIVERY;
use crate::skills::launch::SKILL_DIRECTORIES;
use crate::skills::turn_state;

/// The waits of the managed process and of each harness run.
pub(crate) const ESCALATION: Escalation = Escalation {
    grace: Duration::from_secs(2),
    kill_grace: Duration::from_secs(5),
};

fn failed(code: &'static str, message: impl std::fmt::Display) -> Refusal {
    Refusal::new(
        code,
        Stage::Exec,
        EXIT_WORKER,
        message.to_string(),
        "correct the named process or temporary-directory error and retry start-session",
    )
}

pub fn run(args: &RunArgs) -> Result<(), Failure> {
    // Before settings or a configuration script: a harness run executes its harness directly,
    // so a `start-session` inside one has no selection to make.
    reentry("start-session")?;
    signal_state::recorded()?;
    let mut handlers = crate::cancellation::Handlers::new();
    let mut source = "selection".to_owned();
    let mut channel = None;
    let mut output = None;
    let mut package = None;
    let mut started = false;
    let mut ended = None;
    let mut runner_signal = None;
    let mut selection_notice = None;
    // Every path through this closure joins explicit cleanup below, including
    // allocation/reservation failures and cancellation before runner startup.
    let result = (|| -> Result<String, Failure> {
        handlers
            .begin()
            .map_err(|error| failed("cancellation_unavailable", error))?;
        let exit_dir = args.exit_dir.as_deref().map(exit_dir).transpose()?;
        let prepared = choice::prepare(&args.selection)?;
        source = prepared.entry.display();
        let setup = RunSetup {
            entry: signal_state::entry(),
            exit_dir: exit_dir.clone(),
            skill_directories: prepared
                .skills
                .as_ref()
                .map(|skills| OsString::from(&skills.descriptor_path)),
        };
        let Selected {
            choice,
            source: selected_source,
        } = choice::choose_prepared(prepared, &setup)?;
        source = selected_source;
        for report in &choice.operational {
            eprintln!("ravel: {report}");
        }
        output =
            Some(ResultOutput::reserve().map_err(|error| failed("output_unavailable", error))?);
        let temporary = std::env::temp_dir();
        let allocated = channel.insert(
            SessionChannel::allocate(exit_dir.as_deref().unwrap_or(&temporary))
                .map_err(|error| failed("session_channel_unavailable", error))?,
        );
        if args.json {
            let worker = choice.worker.to_json();
            // A Lua harness route without an effort has none, and its notice
            // shows null.
            let effort = Some(&choice.command.effort).filter(|effort| !effort.is_empty());
            let mut notice = json!({"schemaVersion": 2, "selection": {
            "provider": choice.command.provider, "model": choice.command.model,
            "effort": effort, "reason": choice.command.reason,
        }, "config": {"path": choice.entry.path, "version": choice.version},
        "worker": worker,
        "selectionMs": choice.elapsed.as_millis(), "context": choice.context.as_ref().map(|context| context.to_json(true)),
        "bounds": choice.inputs.limits.to_json(), "configEnvironment": choice.inputs.grants.to_json(),
        "resolution": choice.executable.to_text(),
        "promptSource": match &choice.inputs.prompt.source {
            crate::inputs::PromptSource::Argument => "argument".to_owned(),
            crate::inputs::PromptSource::File(path) => path.display().to_string(),
        }, "diagnostics": choice.diagnostics.to_json()});
            // The entry and the modules it imported, and every measured read
            // with the phase that made it.
            notice["config"]["modules"] = choice
                .modules
                .iter()
                .map(crate::config_worker::Module::to_json)
                .collect();
            notice["reads"] = choice
                .reads
                .iter()
                .map(crate::config_worker::Read::to_json)
                .collect();
            notice["harnessRuns"] = choice
                .runs
                .iter()
                .map(crate::config_worker::harness::RunRecord::to_json)
                .collect();
            // Counts and digests of both prompts, never their text
            // (`docs/specs/skill-discovery.md`, *Diagnostics*).
            notice["skills"] = match (&choice.skills, &choice.delivery) {
                (Some(skills), _) => skills.notice(&choice.inputs.prompt.text),
                (None, Some(delivered)) => delivered.notice(&choice.inputs.prompt.text),
                (None, None) => serde_json::Value::Null,
            };
            // The budgets join the bounds of the notice.
            for bound in choice.inputs.limits.budgets.bounds() {
                notice["bounds"][bound.name] = bound.to_json();
            }
            // The arguments of a selection whose prompt Ravel places, with
            // `<prompt>` in each place and no prompt body.
            if let Some(shown) = &choice.command.shown {
                notice["selection"]["args"] = json!(shown);
            }
            // Version 3 adds the language, the form of the route and the
            // decision: the kind, the outcome and the chosen name of a
            // model-chosen route, never the model's answer or reason
            // (`docs/specs/configuration-evaluation.md`, *Diagnostics, notices
            // and results*).
            if let Some(version3) = &choice.notice {
                notice["schemaVersion"] = json!(3);
                notice["config"]["language"] = json!(version3.language);
                for (name, value) in &version3.form {
                    notice["selection"][name] = value.clone();
                }
                notice["decision"] = version3.decision.clone();
            }
            selection_notice = Some(notice);
        } else {
            eprint!("{}", choice.diagnostics.to_text());
            if let Some(notice) = &choice.notice {
                for run in &choice.runs {
                    if let Some(adapter) = run.adapter {
                        let warnings = crate::adapters::account_warnings(adapter);
                        eprint!(
                            "{}",
                            crate::adapters::account_text(
                                &warnings,
                                &format!("ravel: decision on {}: ", run.harness)
                            )
                        );
                    }
                }
                if let Some(warnings) = notice.form.get("accountWarnings") {
                    eprint!(
                        "{}",
                        crate::adapters::account_text(warnings, "ravel: selection: ")
                    );
                }
                if !notice.decision.is_null() {
                    eprintln!(
                        "ravel: warning decision_tools. {}",
                        crate::adapters::DECISION_TOOLS
                    );
                }
            }
            let effort = if choice.command.effort.is_empty() {
                "none"
            } else {
                &choice.command.effort
            };
            eprintln!(
                "ravel: starting provider {}, model {}, effort {} for kind {:?}",
                choice.command.provider, choice.command.model, effort, choice.inputs.kind
            );
        }

        #[cfg(test)]
        crate::native_entry_tests::barrier("selection-to-runner");
        let admission = handlers
            .try_block_and_check()
            .map_err(|error| failed("signal_state_unavailable", error))?;
        // Private break: admit the runner without joining cancellation here.
        #[cfg(test)]
        let admission = if crate::native_entry_tests::broken_join()
            == crate::native_entry_tests::Join::Selection
        {
            None
        } else {
            admission
        };
        if let Some(signal) = admission {
            return Err(crate::cancellation::refusal(signal, &source).into());
        }
        let argv = Argv::new(
            OsString::from(&choice.executable.path),
            choice.command.args.iter().map(OsString::from).collect(),
        )
        .with_arg0(OsString::from(&choice.executable.program));
        let directories = setup.skill_directories.as_ref();
        let delivery = choice
            .delivery
            .as_ref()
            .map(|delivered| OsString::from(&delivered.record_path));
        let mut environment = skill_environment(directories, delivery.as_ref());
        let opencode = choice.delivery.as_ref().and_then(|d| d.opencode.as_ref());
        if let Some(version) = &choice.notice {
            package = version
                .directories
                .install(&mut environment, opencode)
                .map_err(|e| failed("session_setup_failed", e))?;
        }
        if choice.delivery.as_ref().is_some_and(turn_state::needed) {
            package = Some(
                turn_state::install(&mut environment)
                    .map_err(|e| failed("session_setup_failed", e))?,
            );
        }
        let grant: Vec<_> = environment
            .iter()
            .map(|(name, value)| (name.as_os_str(), value.as_os_str()))
            .collect();
        let scrub = scrubbed(directories, delivery.as_ref());
        #[cfg(test)]
        crate::native_entry_tests::before_managed();
        let entry = signal_state::entry();
        #[cfg(test)]
        let entry = crate::native_entry_tests::entry_override(entry);
        let launch = Launch {
            argv: &argv,
            channel: Some((allocated.channel(), EXIT_FILE_VARIABLE)),
            scrub: &scrub,
            grant: &grant,
            transparent: {
                #[cfg(test)]
                {
                    if crate::native_entry_tests::broken_reinstatement() {
                        None
                    } else {
                        Some(&entry)
                    }
                }
                #[cfg(not(test))]
                {
                    Some(&entry)
                }
            },
            cwd: None,
            escalation: ESCALATION,
        };
        let mut observe = |event| {
            #[cfg(test)]
            crate::native_entry_tests::managed_event(event);
            #[cfg(test)]
            if event == LaunchEvent::Reaped {
                crate::native_entry_tests::barrier("after-reap-before-front");
            }
            if event == LaunchEvent::Started {
                started = true;
            }
        };
        // The parent-mask transition after spawn; the fixture barrier sits
        // before it so a signal is placed while the mask is still blocked.
        let mut start_check = || {
            #[cfg(test)]
            crate::native_entry_tests::barrier("started-before-mask-restore");
            signal_state::restore_mask_at("Started-parent-restore")
        };
        let supervised =
            keyed_launch::run_observed_with_start_check(launch, &mut observe, &mut start_check);
        let supervision = supervised.map_err(|error| {
            let (failure, observed) = supervision_failure(
                error.to_string(),
                error.raw_os_error(),
                error.consumed_signal(),
                started,
            );
            runner_signal = observed;
            failure
        })?;
        runner_signal = match supervision.end {
            End::Interrupted { signal } => crate::cancellation::Signal::of(signal),
            _ => None,
        };
        let ending = ended.insert(supervision);
        #[cfg(test)]
        crate::native_entry_tests::managed_ending(ending);
        let result = allocated
            .result_after(ending)
            .map_err(|error| failed("session_result_invalid", error))?;
        result.ok_or_else(|| {
            Refusal::new(
                "session_result_missing",
                Stage::Exec,
                1,
                format!(
                    "the managed process ended without a result ({})",
                    ending.status
                ),
                if opencode.is_some() {
                    "if the startup agent was unavailable, check OpenCode plugin registration and skill read permissions. Have the managed process call ravel end-session RESULT before it exits"
                } else {
                    "have the managed process call ravel end-session RESULT before it exits"
                },
            )
            .into()
        })
    })();
    if let Some(mut notice) = selection_notice {
        if let Some(ending) = &ended {
            notice["operationReports"] = json!(ending.operation_reports);
        }
        eprintln!("{notice}");
    } else if let Some(ending) = &ended {
        for report in &ending.operation_reports {
            eprintln!("ravel: {report}");
        }
    }
    // A runner that failed before its spawn may not have installed its
    // handlers. Restore while whichever handler owns the transition is still installed,
    // then inspect both latches after dispositions have returned to entry.
    let mask = handlers
        .restore_entry_mask()
        .map_err(|error| failed("signal_state_unavailable", error));
    let channel_cleanup = channel.map_or(Ok(()), |channel| {
        channel
            .close()
            .map_err(|error| failed("session_cleanup_failed", error))
    });
    let restore = output.as_ref().map_or(Ok(()), |output| {
        output
            .restore()
            .map_err(|error| failed("output_unavailable", error))
    });
    drop(output);
    #[cfg(test)]
    {
        crate::native_entry_tests::barrier("before-finalise");
        crate::native_entry_tests::barrier("selection-failure-before-finalise");
        crate::native_entry_tests::barrier("no-ending-error-before-finalise");
    }
    let (signal, signal_reports) = handlers.finalise(runner_signal);
    let mut cleanups = vec![mask, channel_cleanup, restore];
    let settled = !started
        || ended
            .as_ref()
            .is_some_and(|e| matches!(e.group, Group::Gone));
    cleanups.push(
        crate::private_directory::PrivateDirectory::finish_job(package, settled)
            .map_err(|e| failed("session_cleanup_failed", e)),
    );
    cleanups.extend(
        signal_reports
            .into_iter()
            .map(|error| Err(failed("signal_state_unavailable", error))),
    );
    let result = settle(
        result,
        ended.as_ref(),
        cleanups,
        signal,
        &source,
        &mut io::stderr(),
    )?;
    io::stdout()
        .write_all(result.as_bytes())
        .and_then(|()| io::stdout().flush())
        .map_err(|error| failed("result_write_failed", error))?;
    Ok(())
}

/// Refuse `command` inside a harness run of a configuration script, before
/// the settings or the script: a harness run executes its harness directly,
/// so it has no selection to make
/// (docs/specs/configuration-evaluation.md#re-entry-and-completion-authority).
pub(crate) fn reentry(command: &str) -> Result<(), Refusal> {
    if std::env::var_os(CONFIG_RUN).is_none() {
        return Ok(());
    }
    Err(Refusal::new(
        "config_reentry_refused",
        Stage::Authority,
        EXIT_REFUSED,
        format!(
            "{command} runs inside a harness run of a configuration script ({CONFIG_RUN} is in its \
             environment), where it cannot select"
        ),
        format!(
            "have the configuration script call its own route function for another question, and \
             run the harness directly; a nested {command} is not supported"
        ),
    ))
}

/// The descriptor path under `RAVEL_SKILL_DIRECTORIES`, and the path of the
/// delivery record of a Lua launch under `RAVEL_SKILL_DELIVERY`. Each
/// replaces a stale inherited value. Without a delivery, nothing is granted.
pub(crate) fn skill_environment(
    directories: Option<&OsString>,
    delivery: Option<&OsString>,
) -> Vec<(OsString, OsString)> {
    let directories = directories.map(|path| (OsString::from(SKILL_DIRECTORIES), path.clone()));
    let delivery = delivery.map(|path| (OsString::from(SKILL_DELIVERY), path.clone()));
    directories.into_iter().chain(delivery).collect()
}

/// The names that a managed process or a harness run never inherits: the
/// launch controls, `RAVEL_SKILL_DIRECTORIES` without a directory delivery,
/// and `RAVEL_SKILL_DELIVERY` without a Lua delivery. A harness run never
/// receives a delivery, because no skill selection exists during the
/// evaluation (docs/specs/skill-discovery.md#ravel_skill_delivery).
pub(crate) fn scrubbed(
    directories: Option<&OsString>,
    delivery: Option<&OsString>,
) -> Vec<&'static OsStr> {
    let mut scrub: Vec<&OsStr> = LAUNCH_CONTROLS.map(OsStr::new).into();
    use crate::adapters::opencode;
    if std::env::var_os(turn_state::VARIABLE).is_some() {
        scrub.push(OsStr::new(turn_state::VARIABLE));
    }
    if opencode::inherited() {
        scrub.extend([OsStr::new(opencode::CONTENT), OsStr::new(opencode::MARKER)]);
    }
    if directories.is_none() {
        scrub.push(OsStr::new(SKILL_DIRECTORIES));
    }
    if delivery.is_none() {
        scrub.push(OsStr::new(SKILL_DELIVERY));
    }
    scrub
}

// Keep runner outcome data before converting its opaque error. The numeric
// fields are the runner's accessors; tests exercise this same conversion.
fn supervision_failure(
    message: String,
    errno: Option<i32>,
    consumed_signal: Option<i32>,
    started: bool,
) -> (Refusal, Option<crate::cancellation::Signal>) {
    let exit = if started {
        EXIT_WORKER
    } else if errno == Some(libc::ENOENT) {
        127
    } else {
        126
    };
    (
        Refusal::new(
            "supervision_failed",
            Stage::Exec,
            exit,
            message,
            "check the selected program and its execution environment",
        ),
        consumed_signal.and_then(crate::cancellation::Signal::of),
    )
}

#[cfg(test)]
fn join_cancellation(
    front: Option<crate::cancellation::Signal>,
    outcome: Option<crate::cancellation::Signal>,
    late: Option<crate::cancellation::Signal>,
) -> Option<crate::cancellation::Signal> {
    front.or(outcome).or(late)
}

/// Report all cleanup/group failures before selecting cancellation or an error.
fn settle(
    result: Result<String, Failure>,
    ended: Option<&keyed_launch::Ended>,
    cleanups: Vec<Result<(), Refusal>>,
    signal: Option<crate::cancellation::Signal>,
    source: &str,
    diagnostics: &mut dyn io::Write,
) -> Result<String, Failure> {
    // A cancellation of the skill resolution names its own stage, so it
    // stays the primary outcome (docs/specs/skill-discovery.md#failures).
    let resolution = matches!(&result, Err(failure)
        if failure.refusal.signal.is_some() && failure.refusal.stage == Stage::Skills);
    if signal.is_some()
        && !resolution
        && let Err(error) = &result
    {
        let _ = diagnostics.write_all(error.to_text().as_bytes());
    }
    for error in cleanups.iter().filter_map(|cleanup| cleanup.as_ref().err()) {
        let _ = writeln!(diagnostics, "ravel: {}", error.message);
    }
    let group = ended.and_then(|ended| match ended.group {
        Group::Present { pgid } => Some(pgid),
        Group::Gone => None,
    });
    if let Some(pgid) = group {
        let _ = writeln!(diagnostics, "ravel: process group {pgid} survived cleanup");
    }
    if resolution {
        return result;
    }
    if let Some(signal) = signal {
        return Err(Refusal::new(
            "session_cancelled",
            Stage::Exec,
            signal.exit(),
            format!(
                "session selected by {source} was cancelled by {}",
                signal.name()
            ),
            "retry the same command if cancellation was unintended",
        )
        .signal(signal)
        .into());
    }
    let result = result?;
    if let Some(error) = cleanups.into_iter().find_map(Result::err) {
        return Err(error.into());
    }
    if let Some(pgid) = group {
        return Err(failed(
            "process_group_survived",
            format!("process group {pgid} survived cleanup"),
        )
        .into());
    }
    Ok(result)
}

pub(crate) fn exit_dir(path: &Path) -> Result<PathBuf, Refusal> {
    let refuse = |error: String| {
        Refusal::new(
            "exit_dir_unusable",
            Stage::Cli,
            EXIT_MALFORMED,
            format!("--exit-dir {}: {error}", path.display()),
            "name an existing writable directory or omit --exit-dir",
        )
    };
    let canonical = path
        .canonicalize()
        .map_err(|error| refuse(error.to_string()))?;
    if !canonical.is_dir() {
        return Err(refuse("not a directory".to_owned()));
    }
    Ok(canonical)
}

struct ResultOutput(OwnedFd);
impl ResultOutput {
    fn reserve() -> io::Result<Self> {
        io::stdout().flush()?;
        // SAFETY: inspect only the descriptor's access mode before opening
        // resources that could occupy a missing standard descriptor.
        let flags = unsafe { libc::fcntl(1, libc::F_GETFL) };
        if flags < 0 {
            return Err(io::Error::last_os_error());
        }
        if flags & libc::O_ACCMODE == libc::O_RDONLY {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "result stdout is not writable",
            ));
        }
        // SAFETY: duplicate valid stdio descriptors; the saved fd is owned
        // once, CLOEXEC, and never exposed to the managed process.
        let saved = unsafe { libc::fcntl(1, libc::F_DUPFD_CLOEXEC, 10) };
        if saved < 0 {
            return Err(io::Error::last_os_error());
        }
        let output = Self(unsafe { OwnedFd::from_raw_fd(saved) });
        if unsafe { libc::dup2(2, 1) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(output)
    }
    fn restore(&self) -> io::Result<()> {
        // SAFETY: this owned descriptor remains live until Drop.
        if unsafe { libc::dup2(self.0.as_raw_fd(), 1) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}
impl Drop for ResultOutput {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cancellation::Signal;
    use std::os::unix::process::ExitStatusExt as _;

    #[test]
    fn cancellation_overrides_prelaunch_failure_and_reports_every_cleanup_error() {
        let signal = Signal::of(libc::SIGTERM).unwrap();
        let mut diagnostics = Vec::new();
        let result = settle(
            Err(Failure::with_diagnostics(
                failed("output_unavailable", "stdout is closed"),
                crate::refusal::Diagnostics {
                    stdout: b"owner note".to_vec(),
                    stderr: b"owner warning".to_vec(),
                },
            )),
            None,
            vec![
                Err(failed("cleanup", "channel cannot be removed")),
                Err(failed("cleanup", "output cannot be restored")),
            ],
            Some(signal),
            "config.lua",
            &mut diagnostics,
        )
        .unwrap_err();
        assert_eq!(result.refusal.signal, Some(signal));
        let diagnostics = String::from_utf8(diagnostics).unwrap();
        assert!(diagnostics.contains("channel cannot be removed"));
        assert!(diagnostics.contains("output cannot be restored"));
        assert!(diagnostics.contains("stdout is closed"));
        assert!(diagnostics.contains("config stdout: owner note"));
        assert!(diagnostics.contains("config stderr: owner warning"));
    }

    #[test]
    fn a_cancelled_skill_resolution_stays_the_primary_outcome() {
        let signal = Signal::of(libc::SIGTERM).unwrap();
        let mut diagnostics = Vec::new();
        let cancelled = Refusal::new(
            "skill_resolution_cancelled",
            Stage::Skills,
            signal.exit(),
            "the skill resolution was cancelled by SIGTERM during capture",
            "run the same command again",
        )
        .signal(signal);
        let result = settle(
            Err(cancelled.into()),
            None,
            vec![Err(failed("cleanup", "channel cannot be removed"))],
            Some(signal),
            "config.lua",
            &mut diagnostics,
        )
        .unwrap_err();
        assert_eq!(result.refusal.code, "skill_resolution_cancelled");
        assert_eq!(result.refusal.stage, Stage::Skills);
        assert_eq!(result.refusal.exit, 143);
        let diagnostics = String::from_utf8(diagnostics).unwrap();
        assert!(diagnostics.contains("channel cannot be removed"));
        // The refusal is reported once, by the caller, and not here as well.
        assert!(!diagnostics.contains("during capture"), "{diagnostics}");
    }

    #[test]
    fn cancellation_reports_a_surviving_group_and_suppresses_the_result() {
        let mut diagnostics = Vec::new();
        let ended = keyed_launch::Ended {
            operation_reports: Vec::new(),
            end: End::Interrupted {
                signal: libc::SIGTERM,
            },
            status: std::process::ExitStatus::from_raw(libc::SIGTERM),
            elapsed: Duration::ZERO,
            signalled: true,
            group: Group::Present { pgid: 12345 },
        };
        let result = settle(
            Ok("must not escape".to_owned()),
            Some(&ended),
            vec![],
            crate::cancellation::Signal::of(libc::SIGTERM),
            "config.lua",
            &mut diagnostics,
        )
        .unwrap_err();
        assert_eq!(result.refusal.signal.unwrap().name(), "SIGTERM");
        assert!(String::from_utf8(diagnostics).unwrap().contains("12345"));
    }

    // Erasing the consumed signal during conversion, changing join order, or
    // dropping the primary error when cancellation wins must fail these cases.
    #[test]
    fn runner_error_conversion_joins_cancellation_before_no_ending_settlement() {
        for (front, runner, late, want) in [
            (
                Some(libc::SIGINT),
                Some(libc::SIGHUP),
                Some(libc::SIGTERM),
                Some(libc::SIGINT),
            ),
            (
                None,
                Some(libc::SIGHUP),
                Some(libc::SIGTERM),
                Some(libc::SIGHUP),
            ),
            (None, None, Some(libc::SIGTERM), Some(libc::SIGTERM)),
            (None, None, None, None),
        ] {
            let (failure, observed) = supervision_failure(
                "original observation failure; distinct emergency wait failure; reported recovery failure".into(),
                None, runner, true,
            );
            assert_eq!(observed, runner.and_then(Signal::of));
            let joined = join_cancellation(
                front.and_then(Signal::of),
                observed,
                late.and_then(Signal::of),
            );
            let mut diagnostics = Vec::new();
            let result = settle(
                Err(failure.into()),
                None,
                vec![
                    Err(failed("cleanup", "mask restore failure")),
                    Err(failed("cleanup", "channel close failure")),
                    Err(failed("cleanup", "output restore failure")),
                ],
                joined,
                "config.lua",
                &mut diagnostics,
            )
            .unwrap_err();
            assert_eq!(result.refusal.signal, want.and_then(Signal::of));
            assert_eq!(result.refusal.stage, Stage::Exec);
            let text = String::from_utf8(diagnostics).unwrap();
            for report in [
                "mask restore failure",
                "channel close failure",
                "output restore failure",
            ] {
                assert!(text.contains(report));
            }
            if want.is_some() {
                for report in [
                    "original observation failure",
                    "distinct emergency wait failure",
                    "reported recovery failure",
                ] {
                    assert!(text.contains(report));
                }
                assert_eq!(result.refusal.code, "session_cancelled");
                assert_eq!(
                    result.to_json()["error"]["signal"],
                    want.and_then(Signal::of).unwrap().name()
                );
            } else {
                assert_eq!(result.refusal.code, "supervision_failed");
                assert_eq!(result.refusal.exit, 5);
                assert!(
                    result
                        .refusal
                        .message
                        .contains("original observation failure")
                );
            }
            eprintln!(
                "checked front={front:?} runner={runner:?} late={late:?} selected={want:?}; no ending/result, original diagnostics and three cleanup reports asserted"
            );
        }
    }

    #[test]
    fn runner_error_conversion_preserves_start_classifications_and_success_settlement() {
        for (started, errno, exit) in [
            (false, Some(libc::ENOENT), 127),
            (false, Some(libc::EACCES), 126),
            (true, None, 5),
        ] {
            let (failure, signal) =
                supervision_failure("original failure".into(), errno, None, started);
            assert_eq!(signal, None);
            let failure = settle(
                Err(failure.into()),
                None,
                vec![],
                signal,
                "config.lua",
                &mut Vec::new(),
            )
            .unwrap_err();
            assert_eq!(failure.refusal.exit, exit);
            assert_eq!(failure.refusal.code, "supervision_failed");
            assert_eq!(failure.refusal.stage, Stage::Exec);
            assert_eq!(failure.refusal.message, "original failure");
        }
        let ended = keyed_launch::Ended {
            operation_reports: Vec::new(),
            end: End::Exited,
            status: std::process::ExitStatus::from_raw(0),
            elapsed: Duration::ZERO,
            signalled: true,
            group: Group::Gone,
        };
        for value in ["", "snowman ☃", "first\nsecond\n"] {
            assert_eq!(
                settle(
                    Ok(value.into()),
                    Some(&ended),
                    vec![Ok(())],
                    None,
                    "config.lua",
                    &mut Vec::new()
                )
                .unwrap(),
                value
            );
        }
    }
    // Receipts come from real runner PTY fixtures, preserving the exact
    // Display/errno/cancellation/Started values used by run's conversion.
    // The paired Taskfile task supplies them; no production fault API exists.
    #[test]
    #[ignore = "paired runner PTY receipts: task test:terminal-recovery"]
    fn terminal_recovery_consumes_pty_receipts() {
        use std::collections::HashMap;
        use std::os::unix::process::ExitStatusExt as _;
        let root = std::path::PathBuf::from(
            std::env::var_os("C4_RECEIPTS").expect("run task test:terminal-recovery"),
        );
        for (case, expected_errno, expected_signal, started) in [
            ("missing", libc::ENOENT, 0, false),
            ("before", libc::EACCES, 0, false),
            ("bad-record", libc::EBADF, 0, false),
            ("malformed", libc::ENOENT, 0, false),
            ("handoff-failure", libc::EBADF, 0, false),
            ("pipe-failure", 0, 0, false),
            ("background", libc::ENOENT, 0, false),
            ("foreign", libc::ENOENT, 0, false),
            ("query", libc::ENOENT, 0, false),
            ("handback", libc::ENOENT, 0, false),
            ("modes", libc::ENOENT, 0, false),
            ("ttou", libc::ENOENT, 0, false),
            ("combined", libc::ENOENT, 0, false),
            ("cancel", libc::ENOENT, libc::SIGHUP, false),
            ("success-fault", 0, 0, true),
            ("success-cancel-fault", 0, libc::SIGHUP, true),
        ] {
            let text = std::fs::read_to_string(root.join(format!("{case}.txt"))).unwrap();
            let fields: HashMap<_, _> = text
                .lines()
                .map(|line| line.split_once('=').unwrap())
                .collect();
            assert_eq!(fields["errno"].parse::<i32>().unwrap(), expected_errno);
            assert_eq!(fields["signal"].parse::<i32>().unwrap(), expected_signal);
            assert_eq!(fields["started"].parse::<bool>().unwrap(), started);
            let message = fields["error"];
            let expected_reports: &[&str] = match case {
                "query" => &["terminal foreground query failed"],
                "handback" => &["terminal handback failed"],
                "modes" => &["terminal mode restoration failed"],
                "ttou" => &["temporary SIGTTOU restoration failed"],
                "combined" | "cancel" | "success-fault" | "success-cancel-fault" => &[
                    "terminal handback failed",
                    "terminal mode restoration failed",
                    "temporary SIGTTOU restoration failed",
                ],
                "foreign" => &["unrelated foreground"],
                "before" | "bad-record" | "malformed" => &["record", "ownership missing"],
                "pipe-failure" => &["cannot prepare terminal attempted-group pipe"],
                _ => &[],
            };
            for report in expected_reports {
                assert!(
                    message.contains(report),
                    "{case} missing {report}: {message}"
                );
            }
            if matches!(
                case,
                "ttou" | "combined" | "cancel" | "success-fault" | "success-cancel-fault"
            ) {
                assert_eq!(
                    message
                        .matches("temporary SIGTTOU restoration failed")
                        .count(),
                    2
                );
            }
            for (front, late) in [
                (None, None),
                (None, Some(libc::SIGTERM)),
                (Some(libc::SIGINT), Some(libc::SIGTERM)),
            ] {
                let errno = (expected_errno != 0).then_some(expected_errno);
                let runner = (expected_signal != 0).then_some(expected_signal);
                let (failure, observed) =
                    supervision_failure(message.into(), errno, runner, started);
                let selected = front.or(runner).or(late).and_then(Signal::of);
                let signal = join_cancellation(
                    front.and_then(Signal::of),
                    observed,
                    late.and_then(Signal::of),
                );
                assert_eq!(signal, selected);
                let mut diagnostics = Vec::new();
                let failure = settle(
                    Err(failure.into()),
                    None,
                    vec![
                        Err(failed("cleanup", "outer mask restoration")),
                        Err(failed("cleanup", "outer channel cleanup")),
                        Err(failed("cleanup", "outer output restoration")),
                    ],
                    signal,
                    "C4 actual runner receipt",
                    &mut diagnostics,
                )
                .unwrap_err();
                let diagnostics = String::from_utf8(diagnostics).unwrap();
                assert_eq!(failure.refusal.signal, selected);
                if selected.is_some() {
                    assert!(
                        diagnostics.contains(message),
                        "lost original/secondary runner diagnostics"
                    );
                    assert_eq!(failure.refusal.code, "session_cancelled");
                } else {
                    assert_eq!(failure.refusal.message, message);
                    assert_eq!(
                        failure.refusal.exit,
                        if started {
                            5
                        } else if expected_errno == libc::ENOENT {
                            127
                        } else {
                            126
                        }
                    );
                }
                for label in [
                    "outer mask restoration",
                    "outer channel cleanup",
                    "outer output restoration",
                ] {
                    assert!(diagnostics.contains(label));
                }
                eprintln!(
                    "C4 front {case}: front={front:?} late={late:?} selected={selected:?}; exact runner message and three outer reports retained; no ending/result"
                );
            }
        }
        for case in ["success", "success-fds", "signal-death"] {
            let text = std::fs::read_to_string(root.join(format!("{case}.txt"))).unwrap();
            let fields: HashMap<_, _> = text
                .lines()
                .map(|line| line.split_once('=').unwrap())
                .collect();
            let status = std::process::ExitStatus::from_raw(fields["status"].parse().unwrap());
            assert_eq!(
                status.signal(),
                if case == "signal-death" {
                    Some(libc::SIGINT)
                } else {
                    None
                }
            );
            assert_eq!(fields["signalled"], "false");
            assert_eq!(fields["interrupted"], "false");
            let ended = keyed_launch::Ended {
                operation_reports: Vec::new(),
                end: End::Exited,
                status,
                elapsed: Duration::ZERO,
                signalled: false,
                group: Group::Gone,
            };
            let directory = tempfile::tempdir().unwrap();
            let channel = SessionChannel::allocate(directory.path()).unwrap();
            assert_eq!(channel.result_after(&ended).unwrap(), None);
            channel.close().unwrap();
            let failure = Refusal::new(
                "session_result_missing",
                Stage::Exec,
                1,
                "managed process ended without a result",
                "publish a result",
            );
            let result = settle(
                Err(failure.into()),
                Some(&ended),
                vec![Ok(())],
                None,
                "C4 receipt",
                &mut Vec::new(),
            )
            .unwrap_err();
            assert_eq!(result.refusal.exit, 1);
            assert_eq!(result.refusal.code, "session_result_missing");
            assert_eq!(result.refusal.signal, None);
            eprintln!(
                "C4 front {case}: actual runner status {status}; no publication refuses; no invented launcher cancellation"
            );
        }
    }
}
