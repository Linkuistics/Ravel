//! Ravel's two public verbs. Result stdout is an opaque byte stream.
use crate::refusal::{EXIT_MALFORMED, Refusal, Stage};
use clap::{ArgAction, ArgMatches, Args, Parser, Subcommand};
use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "ravel",
    version,
    disable_help_subcommand = true,
    about = "Route and supervise a session, returning its opaque result",
    after_help = "Examples:\n  ravel start-session --kind feature --prompt 'Implement the parser; finish with ravel end-session done'\n  ravel end-session done\n  ravel skills resolve"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Route the prompt, with any skill directories, through the owner's configuration script and supervise its selected process
    #[command(
        after_help = "Only the exact result is written to stdout, without a newline. Session output and diagnostics go to stderr. A child ending without a result exits 1; cancellation returns its signal with no result. Malformed input exits 2, configuration refusal 3, worker/supervision failure 5, selection timeout 124, program failures 126/127. After end-session, Ravel waits 2 seconds, sends TERM, waits up to 5 seconds, then KILL and reaps the process group.\n\nExamples:\n  ravel start-session --kind feature --prompt-file ./prompt.txt\n  ravel start-session --kind check --config ./config.lua --param profile=careful --prompt 'Check and end with a result'"
    )]
    StartSession(Box<RunArgs>),
    /// Send exactly one opaque result to Ravel and ask Ravel to end the enclosing session
    #[command(
        after_help = "The command uses the RAVEL_EXIT_FILE that it inherits. It has no session ID argument and no target argument. Ravel keeps the first result that it receives. If the context is missing or stale, the command exits with status 1. The command reads no settings and no configuration script.\n\nExamples:\n  ravel end-session done\n  ravel end-session -- '--help'\n  ravel end-session ''"
    )]
    EndSession {
        #[arg(value_name = "RESULT")]
        result: String,
    },
    /// Evaluate a Lua launch as start-session would, and show its route, command line, skill delivery, limitations and exact prompt, without launching it
    #[command(
        after_help = "The evaluated preview of a Lua launch. The command accepts exactly the options of start-session. It evaluates the configuration, lists the namespaces, captures the selected sources, checks the skill selection and publishes the delivery record, as a launch does. It allocates no result channel, creates no session home, writes no routing notice and launches nothing.

The preview has real effects. Each harness run of the evaluation runs and spends the owner's subscription usage. The capture publishes snapshots and the delivery record under ~/.cache/ravel/skills/v1.

Output: the report on stdout, in the sections Evaluation, Command line, Delivery, Limitations and Prompt. The Prompt section holds the exact bytes of each place of the prompt, with the unmodified caller task, between delimiter lines. The BEGIN line gives the byte count, and the newline before each END line belongs to the delimiter. The nonce of the caller block is new in each run, so a launch draws its own. With --json, one object with schemaVersion 1 and the members evaluation, commandLine, environment, delivery, limitations and prompt. What the configuration script prints goes to stderr.

The status is 0 when start-session would launch. Otherwise the command refuses with the code, the document and the exit status of start-session. Beside an entry in a language without the skill form, it refuses as command_language_unsupported, exit 2.

Examples:
  ravel preview-session --kind impl --prompt 'Implement the parser'
  ravel preview-session --kind check --config ./config.lua --prompt-file ./prompt.txt --json"
    )]
    PreviewSession(Box<RunArgs>),
    /// Show the routes and the skills of a Lua configuration from its load phase, without a function call, a harness run or a cache object
    #[command(
        after_help = "Static inspection of a Lua configuration. The command finds the configuration entry as start-session does, and it reads the settings with skills version 2. It runs the load phase of the configuration in the Lua worker, with its measured reads. It lists the namespaces of the owner skill directory ~/.config/ravel/skills, of the default skill directory and of the configured sources, and it reads each skill file in place.

It calls no function of the configuration, runs no harness, captures no source, writes no cache object and creates no result channel.

Output: the report on stdout, in the sections Configuration, Harness entries, Budgets, Kinds, Namespaces, Skills and Invalid entries. Configuration shows the entry, its language, its version, its modules with their digests and the reads of the load phase. Harness entries shows each entry with its program, its adapter and whether the program resolves. Budgets shows the harness-run budget and the whole deadline. Kinds shows each kind in name order, then otherwise, with its route value: a route table with its skill selection, its limitations, whether it gives full skill support and any refusal that a launch would give, \"computed by the function at FILE:LINE\", a decision with its menu, or a refusal. Skills shows each skill with its identifier, its source, its description, its hooks and each key outside the form. Invalid entries shows each invalid skill and each entry that is not a skill or a namespace, with the reason. With --kind, Kinds shows the route of that kind only, and Skills the skills that its skill selection names. With --json, one object with schemaVersion 1 and the members configuration, harnesses, budgets, kinds, namespaces, skills and invalid. What the configuration script prints goes to stderr.

The status is 0 when the command reports, also with invalid skills and refusals to come. It is 2 for a command-line or settings problem, or beside an entry in a language without the skill form, and 3 when the configuration entry cannot be found or read or its load phase fails.

Examples:
  ravel inspect-config
  ravel inspect-config --kind impl
  ravel inspect-config --config ./config.lua --json"
    )]
    InspectConfig {
        /// Inspect this configuration entry instead of the default entry in ~/.config/ravel; relative to the current directory
        #[arg(long, value_name = "PATH")]
        config: Option<PathBuf>,
        /// Show the route that a launch of this kind would take, and only the skills that its skill selection names
        #[arg(long, value_name = "TEXT")]
        kind: Option<String>,
        /// Print one JSON object, and render a failure as a JSON failure document on stderr
        #[arg(long)]
        json: bool,
    },
    /// Resolve the skill sources of the owner settings or of the default skill directory, without a configuration script or a harness
    Skills {
        #[command(subcommand)]
        command: SkillsCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum SkillsCommand {
    /// Capture the skill sources, store their snapshots and print the discovery instructions
    #[command(
        after_help = "The command reads the skills object of ~/.config/ravel/settings.json. When the settings name no sources, it reads the sources of the default skill directory, which the record share/ravel/installation.json of the installation names; \"sources\": [] turns that default off. It evaluates no configuration script, creates no result channel and launches no harness. It takes no skill name, task or source override.\n\nCache side effect: each run copies the current bytes of every local source and stores immutable snapshots and a directory descriptor under ~/.cache/ravel/skills/v1. Ravel never removes them automatically. A failure can leave complete snapshots, but never a partial descriptor.\n\nOutput: the discovery instructions, with a final newline. With --json, one object with schemaVersion 1 and status \"resolved\", and descriptorPath, sources, directories, mandatory and instructions. When delivery is disabled, the plain output is empty, --json prints {\"schemaVersion\":1,\"status\":\"disabled\"}, and the status is 0. A failure goes to stderr with a nonzero status and prints no instructions: 2 for a command-line or settings problem, 3 for a skill refusal, 5 for an internal failure.\n\nExamples:\n  ravel skills resolve\n  ravel skills resolve --json"
    )]
    Resolve {
        /// Print one JSON object, and render a failure as a JSON failure document on stderr
        #[arg(long)]
        json: bool,
    },
    /// Run the handlers of one hook event from a delivery record; the native hooks of an adapter run it, and an owner never writes it
    #[command(
        after_help = "Each native hook that an adapter declares runs this command, with the delivery record, the adapter and the event of the form. The command reads the native payload of the harness on stdin, up to 8 MiB. It builds the hook object of the form and runs each handler of the event in the order of applied. It joins the contexts with one blank line between them and writes them in the native output of the adapter. For question and reply, it joins the blocks of the handlers into one message and writes the native block of the adapter. It lets one block of reply act in each turn. A missing record, a malformed payload and a failing handler add nothing and block nothing. The exit status is always 0, also for a command line that does not parse, because a broken hook never stops the harness.\n\nThe adapters of this release: claude-code, codex and gemini-cli. The events: session-start, delegate-start, prompt, after-write, question, reply and delegate-reply."
    )]
    Hook {
        /// The absolute path of the delivery record
        #[arg(long, value_name = "PATH")]
        delivery: PathBuf,
        /// The adapter whose native payload and output the command uses
        #[arg(long, value_name = "ADAPTER")]
        adapter: String,
        /// The event of the form
        #[arg(long, value_name = "EVENT")]
        event: String,
    },
}
#[derive(Debug, Args)]
pub struct RunArgs {
    #[command(flatten)]
    pub selection: SelectionArgs,
    /// Withdrawn in 2.0.0. The flag parses in every form, with or without a
    /// value, so that [`withdrawn`] can refuse it after the parse.
    #[arg(long, hide = true, num_args = 0..=1, default_missing_value = "", action = ArgAction::Append, value_name = "VALUE")]
    pub confine: Vec<OsString>,
    /// Withdrawn in 2.0.0, as `--confine` is.
    #[arg(long, hide = true, num_args = 0..=1, default_missing_value = "", action = ArgAction::Append, value_name = "FILE")]
    pub runtime_read: Vec<OsString>,
    /// Allocate the private session channel beneath this existing writable directory
    #[arg(long, value_name = "DIR")]
    pub exit_dir: Option<PathBuf>,
    /// Render configuration refusals and routing notices as JSON on stderr
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct SelectionArgs {
    /// The caller's session kind: any nonempty token, given to the configuration script's select as it is
    #[arg(long, value_name = "TEXT")]
    pub kind: String,
    /// The harness prompt, given to the configuration script's select byte for byte as originalPrompt; run needs this or --prompt-file
    #[arg(
        long,
        value_name = "TEXT",
        allow_hyphen_values = true,
        conflicts_with = "prompt_file"
    )]
    pub prompt: Option<OsString>,
    /// Read the harness prompt from this file, relative to the current directory
    #[arg(long, value_name = "PATH")]
    pub prompt_file: Option<PathBuf>,
    /// The task's file, relative to the current directory; supplies no kind or identity
    #[arg(long, value_name = "PATH")]
    pub task_file: Option<PathBuf>,
    /// The task's stable identity: opaque UTF-8, at most 1024 bytes
    #[arg(long, value_name = "ID", allow_hyphen_values = true)]
    pub task_id: Option<OsString>,
    /// Evaluate this configuration entry instead of the default entry in ~/.config/ravel; relative to the current directory
    #[arg(long, value_name = "PATH")]
    pub config: Option<PathBuf>,
    /// Caller data for the configuration script's select, by name; repeatable. The name is nonempty and holds no =, the value is any UTF-8 text, a repeated name refuses, and all names and values together are at most 65536 bytes
    #[arg(long, value_name = "NAME=VALUE", allow_hyphen_values = true)]
    pub param: Vec<OsString>,
    /// A version-1 JSON context document for the configuration script, read as data; relative to the current directory
    #[arg(long, value_name = "PATH")]
    pub context: Option<PathBuf>,
    /// Stop the configuration script and launch nothing (exit 124) if selection takes longer; 1000 to 600000, replacing the timeoutMs owner setting [default: 30000]
    #[arg(long, value_name = "MS")]
    pub timeout_ms: Option<OsString>,
    /// Refuse a context delivered to selection that encodes to more bytes; 1 to 8388608, replacing the contextBytes owner setting [default: 262144]
    #[arg(long, value_name = "BYTES")]
    pub context_bytes: Option<OsString>,

    /// Let the configuration script read this environment variable with ravel::env, beyond HOME, PATH, TMPDIR, LANG and LC_*; repeatable, added to the configEnv setting. Names Ravel reserves refuse: LD_*, DYLD_*, RAVEL_* and HARNESS_DISPATCH_*. Diagnostics report each name and whether it is set, never a value
    #[arg(long, value_name = "NAME")]
    pub config_env: Vec<OsString>,
}

/// The withdrawn confinement flag that comes first on a parsed `start-session`
/// or `preview-session` command line, refused as `confinement_withdrawn`
/// (docs/specs/session-execution.md, "No confinement"). A word that clap took
/// as the value of another flag, such as the text of `--prompt --confine`, is
/// caller data and has no index here.
pub fn withdrawn(matches: &ArgMatches) -> Option<Refusal> {
    let (_, start) = matches
        .subcommand()
        .filter(|(name, _)| ["start-session", "preview-session"].contains(name))?;
    let flag = [("confine", "--confine"), ("runtime_read", "--runtime-read")]
        .into_iter()
        .filter_map(|(id, flag)| start.index_of(id).map(|at| (at, flag)))
        .min()
        .map(|(_, flag)| flag)?;
    Some(
        Refusal::new(
            "confinement_withdrawn",
            Stage::Cli,
            EXIT_MALFORMED,
            format!("{flag} was withdrawn in Ravel 2.0.0, which does not confine a session"),
            "remove --confine and --runtime-read, and select the sandbox of the harness in the \
             configuration script, such as codex --sandbox workspace-write; Ravel 1.1 keeps \
             --confine",
        )
        .input(flag),
    )
}

impl SelectionArgs {
    /// Refuse the empty values clap admits. The values themselves are read and
    /// checked by `inputs`.
    pub fn refuse_empty(&self) -> Result<(), Refusal> {
        if self.kind.is_empty() {
            return Err(Refusal::new(
                "malformed_input",
                Stage::Cli,
                EXIT_MALFORMED,
                "--kind must not be empty",
                "pass the caller's session kind, such as --kind impl",
            )
            .input("--kind"));
        }
        if self
            .config
            .as_ref()
            .is_some_and(|config| config.as_os_str().is_empty())
        {
            return Err(Refusal::new(
                "malformed_input",
                Stage::Cli,
                EXIT_MALFORMED,
                "--config must not be empty",
                "name a configuration entry, or omit --config to use the personal default",
            )
            .input("--config"));
        }
        Ok(())
    }
}
