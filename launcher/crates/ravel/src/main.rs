//! Route and supervise a session through the worker of its configuration language.
mod adapters;
mod authority;
mod cancellation;
mod choice;
mod cli;
mod config;
mod config_worker;
mod context;
mod environment;
mod frame;
mod harness_entries;
mod inputs;
mod languages;
mod limits;
mod lua_worker;
#[cfg(test)]
#[path = "../../keyed-launch/src/native_barrier.rs"]
mod native_barrier;
#[cfg(test)]
mod native_entry_tests;
mod preview;
mod program;
mod refusal;
mod run;
mod schema;
mod selection;
mod settings;
mod signal_state;
mod skills;
mod strict_json;
mod worker;

use std::ffi::OsString;
use std::process::ExitCode;

use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{CommandFactory as _, FromArgMatches as _};

use crate::cli::{Cli, Command, SkillsCommand};
use crate::refusal::{EXIT_MALFORMED, Failure, Refusal, Stage};

fn main() -> ExitCode {
    #[cfg(test)]
    if std::env::var_os("K28_NATIVE_ENTRY_MAIN").is_some() {
        native_entry_tests::run_role();
        unreachable!("the private main-thread fixture must exit explicitly");
    }
    // The internal role of a configuration worker is chosen by `arg0` alone,
    // because it accepts no command-line input. It never parses a command.
    if let Some(engine) = std::env::args_os()
        .next()
        .and_then(|arg0| languages::role(&arg0))
    {
        return (engine.role)();
    }
    let arguments: Vec<OsString> = std::env::args_os().collect();
    // Only a command line that did not parse, or whose words are never parsed,
    // is scanned for `--json`, so that it still honours the one-JSON-error
    // contract. Once a command parses, its own flag decides: a `--json` that
    // clap took as the value of `--prompt` or `--task-id` is caller data.
    let scanned = arguments
        .iter()
        .skip(1)
        .any(|argument| argument == "--json");

    let matches = match Cli::command().try_get_matches_from(&arguments) {
        Ok(matches) => matches,
        // A broken hook never stops the harness, so a hook command line that
        // does not parse ends with status 0, no output and no block
        // (docs/specs/skill-discovery.md#ravel-skills-hook).
        Err(error)
            if !matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
            ) && arguments
                .get(1..3)
                .is_some_and(|words| words == ["skills", "hook"]) =>
        {
            return ExitCode::SUCCESS;
        }
        Err(error) => return parse_failure(&error, &arguments, scanned),
    };
    let cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(error) => {
            let error = error.format(&mut Cli::command());
            return parse_failure(&error, &arguments, scanned);
        }
    };
    match &cli.command {
        Command::EndSession { result } => match end_session(result) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("ravel: end-session: {error}");
                ExitCode::from(1)
            }
        },
        // Before every other check of start-session: no settings, skill
        // source, worker or result channel precedes this refusal.
        Command::StartSession(args) if let Some(refusal) = cli::withdrawn(&matches) => {
            report_failure(&refusal.into(), args.json)
        }
        Command::StartSession(args) => match run::run(args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(failure) => report_failure(&failure, args.json),
        },
        // The preview refuses a withdrawn flag first, as start-session does.
        Command::PreviewSession(args) if let Some(refusal) = cli::withdrawn(&matches) => {
            report_failure(&refusal.into(), args.json)
        }
        Command::PreviewSession(args) => match preview::run(args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(failure) => report_failure(&failure, args.json),
        },
        Command::InspectConfig { config, kind, json } => {
            match skills::inspect::run(config.as_deref(), kind.as_deref(), *json) {
                Ok(()) => ExitCode::SUCCESS,
                Err(failure) => report_failure(&failure, *json),
            }
        }
        Command::Skills {
            command:
                SkillsCommand::Hook {
                    delivery,
                    adapter,
                    event,
                },
        } => {
            skills::hook::run(delivery, adapter, event);
            ExitCode::SUCCESS
        }
        Command::Skills {
            command: SkillsCommand::Resolve { json },
        } => match skills::command::run(*json) {
            Ok(()) => ExitCode::SUCCESS,
            Err(failure) => report_failure(&failure, *json),
        },
    }
}

/// A command line clap could not parse, as a refusal like any other: a stable
/// code, the stage, clap's message, the argument involved, and a remedy that
/// carries clap's own tip and usage line. Help and version requests, and the
/// help clap shows for a missing subcommand, are not refusals and print as
/// clap renders them.
fn parse_failure(error: &clap::Error, arguments: &[OsString], json: bool) -> ExitCode {
    let informational = matches!(
        error.kind(),
        ErrorKind::DisplayHelp
            | ErrorKind::DisplayVersion
            | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
    );
    if informational {
        let _ = error.print();
        return ExitCode::from(u8::try_from(error.exit_code()).unwrap_or(EXIT_MALFORMED));
    }
    // Clap renders paragraphs: the message, then any `tip:` lines, the usage
    // line and a pointer to --help.
    let rendered = error.render().to_string();
    let paragraphs: Vec<String> = rendered
        .split("\n\n")
        .map(|paragraph| {
            paragraph
                .lines()
                .map(str::trim)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|paragraph| !paragraph.is_empty())
        .collect();
    let message = paragraphs
        .first()
        .map_or("the command line cannot be parsed", |message| {
            message.trim_start_matches("error: ")
        });
    let mut remedy: Vec<String> = paragraphs
        .iter()
        .filter(|paragraph| paragraph.starts_with("tip: "))
        .map(|tip| tip.trim_start_matches("tip: ").to_owned())
        .collect();
    if let Some(usage) = paragraphs
        .iter()
        .find(|paragraph| paragraph.starts_with("Usage: "))
    {
        remedy.push(format!("usage: {}", usage.trim_start_matches("Usage: ")));
    }
    remedy.push(format!("see {} --help", command_path(arguments)));
    let refusal = Refusal::new(
        "malformed_input",
        Stage::Cli,
        EXIT_MALFORMED,
        message,
        remedy.join("; "),
    )
    .input(parse_input(error, arguments));
    report_failure(&refusal.into(), json)
}

/// The argument a parse failure is about. Clap names it as it renders it in
/// usage (`--task-file <PATH>`), and the refusal's input is the flag alone.
/// Clap names no argument for invalid UTF-8, so the first argument that is not
/// UTF-8 is found here, by the flag it is the value of when there is one. (With
/// two such arguments, one of them the value of a flag that accepts any bytes,
/// the first is named even if it was not the one refused.) Anything else clap
/// cannot name falls back to the whole command line.
fn parse_input(error: &clap::Error, arguments: &[OsString]) -> String {
    for kind in [ContextKind::InvalidArg, ContextKind::InvalidSubcommand] {
        let named = match error.get(kind) {
            Some(ContextValue::String(argument)) => Some(argument),
            Some(ContextValue::Strings(arguments)) => arguments.first(),
            _ => None,
        };
        if let Some(flag) = named.and_then(|argument| argument.split(' ').next()) {
            return flag.to_owned();
        }
    }
    let words = arguments.get(1..).unwrap_or_default();
    let invalid_utf8 = error.kind() == ErrorKind::InvalidUtf8;
    if let Some(at) = words
        .iter()
        .position(|word| invalid_utf8 && word.to_str().is_none())
    {
        let word = words[at].to_string_lossy();
        let flag = |word: &str| word.starts_with("--").then(|| word.to_owned());
        return match word.split_once('=') {
            Some((name, _)) if name.starts_with("--") => name.to_owned(),
            _ => at
                .checked_sub(1)
                .and_then(|before| words[before].to_str())
                .and_then(flag)
                .unwrap_or_else(|| word.into_owned()),
        };
    }
    words
        .iter()
        .map(|word| word.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The subcommand the caller reached, for pointing at its help.
fn command_path(arguments: &[OsString]) -> String {
    let words: Vec<&str> = arguments
        .iter()
        .skip(1)
        .map_while(|word| word.to_str())
        .collect();
    match words.as_slice() {
        [
            command @ ("start-session" | "preview-session" | "end-session" | "inspect-config"),
            ..,
        ] => {
            format!("ravel {command}")
        }
        ["skills", "resolve", ..] => "ravel skills resolve".to_owned(),
        ["skills", ..] => "ravel skills".to_owned(),
        _ => "ravel".to_owned(),
    }
}

fn report_failure(failure: &Failure, json: bool) -> ExitCode {
    if json {
        eprintln!("{}", failure.to_json());
    } else {
        eprint!("{}", failure.to_text());
    }
    // A cancelled selection ends as its signal would have ended it, under the
    // entry disposition that selection restored.
    if let Some(signal) = failure.refusal.signal {
        cancellation::reraise(signal);
    }
    ExitCode::from(failure.refusal.exit)
}

#[cfg(test)]
mod partial_acquisition_tests;

#[cfg(test)]
mod completion;

#[cfg(test)]
mod directory_control;

mod job_directory;
mod private_directory;

#[cfg(test)]
use completion::end_session;
#[cfg(not(test))]
use ravel::end_session;
