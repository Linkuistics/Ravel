//! `ravel inspect-config`: static inspection of a Lua configuration
//! (docs/specs/skill-discovery.md#ravel-inspect-config).
//!
//! The command reads the settings, runs the load phase of the configuration
//! in the Lua worker with its measured reads, and reads the skills in place.
//! It calls no function of the configuration, runs no harness, captures no
//! source, writes no cache object and creates no result channel.
//!
//! The report has seven sections: Configuration, Harness entries, Budgets
//! and Kinds, from the load phase and the settings, then Namespaces, Skills
//! and Invalid entries, from the listing of the skills. `inspect_kinds`
//! builds the Kinds section.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::catalog::{self, Catalog, Namespace, Skill};
use super::form::{Handler, Hook};
use super::inspect_kinds::{self, Context};
use crate::authority::{self, ConfigEntry};
use crate::cancellation::Handlers;
use crate::choice::lua_refusal;
use crate::config_worker::Reply;
use crate::config_worker::discovery;
use crate::config_worker::front::{self as shared_front, Admitted, Evaluated, Session};
use crate::config_worker::harness::RunSetup;
use crate::context;
use crate::environment::Grants;
use crate::languages;
use crate::limits::Limits;
use crate::preview::{settle, unavailable};
use crate::refusal::{EXIT_MALFORMED, EXIT_WORKER, Failure, Refusal, Stage};
use crate::settings::{Directory, Settings};
use crate::signal_state;

/// The command, as a remedy names it.
const COMMAND: &str = "inspect-config";

/// Inspect the configuration entry that `config` names, or the default entry,
/// and write the report to standard output. With `kind`, the Kinds section
/// shows the route of that kind only, and the Skills section the skills that
/// its skill selection names.
///
/// The handlers of INT, TERM and HUP stay installed through the load phase,
/// as they do for `start-session`, so that a signal stops the worker and the
/// command refuses with the code of a cancellation.
pub fn run(config: Option<&Path>, kind: Option<&str>, json: bool) -> Result<(), Failure> {
    if kind.is_some_and(str::is_empty) {
        return Err(Refusal::new(
            "malformed_input",
            Stage::Cli,
            EXIT_MALFORMED,
            "--kind must not be empty",
            "pass the kind to inspect, such as --kind impl, or omit --kind to inspect every kind",
        )
        .input("--kind")
        .into());
    }
    signal_state::recorded()?;
    let mut handlers = Handlers::new();
    let mut source = "the configuration".to_owned();
    let report = handlers
        .begin()
        .map_err(|error| {
            unavailable(COMMAND, "cancellation_unavailable", &error.to_string()).into()
        })
        .and_then(|()| inspect(config, kind, json, &mut source));
    let (signal, reports) = handlers.finalise(None);
    let report = settle(COMMAND, report, signal, &reports, &source)?;
    let mut stdout = std::io::stdout().lock();
    stdout
        .write_all(report.as_bytes())
        .and_then(|()| stdout.flush())
        .map_err(|error| {
            Refusal::new(
                "output_unavailable",
                Stage::Cli,
                EXIT_WORKER,
                format!("Ravel cannot write the inspection to standard output: {error}"),
                "give the command a writable standard output, then inspect again",
            )
            .into()
        })
}

fn inspect(
    config: Option<&Path>,
    kind: Option<&str>,
    json: bool,
    source: &mut String,
) -> Result<String, Failure> {
    let home = std::env::var_os("HOME");
    let cwd = std::env::current_dir().map_err(|error| {
        Refusal::new(
            "cwd_unavailable",
            Stage::Cli,
            EXIT_MALFORMED,
            format!("Ravel cannot read the current directory: {error}"),
            "run the command from a directory that exists and that you can read",
        )
    })?;
    // The language of the entry decides which settings version applies, so
    // an entry of a language that keeps the directory delivery refuses here,
    // with the command of its language, before its settings could refuse as
    // settings_invalid.
    let entry = authority::resolve(config, &cwd, home.as_deref())?;
    if !entry.engine.reads_skill_form {
        return Err(Refusal::new(
            "command_language_unsupported",
            Stage::Cli,
            EXIT_MALFORMED,
            format!(
                "inspect-config reads a Lua configuration, and the configuration entry {} is {}",
                entry.path,
                languages::name(entry.engine)
            ),
            "inspect the skill sources of that configuration with `ravel skills resolve`, or \
             move the configuration to config.lua",
        )
        .source(entry.path.clone())
        .into());
    }
    let settings = Settings::read_lua(home.as_deref())?;
    // The owner's bounds and grants, with no caller input over them.
    let limits = Limits::read(None, None, &settings)?;
    let grants = Grants::read(&settings.config_env, &[])?;
    let directory = settings.directory();
    *source = entry.display();
    let evaluated = load(&entry, &cwd, &limits, &grants, &directory)?;
    // What the script printed, and the reports of the worker, go to standard
    // error, as they do for `start-session`. Standard output holds only the
    // report.
    eprint!("{}", evaluated.diagnostics.to_text());
    for report in &evaluated.operational {
        eprintln!("ravel: {report}");
    }
    let (version, inspection) = match &evaluated.reply {
        Reply::Selection { version, result }
            if result.get("status") == Some(&json!("inspected")) =>
        {
            (version.clone(), result.clone())
        }
        _ => {
            return Err(Refusal::new(
                "worker_failed",
                Stage::Worker,
                EXIT_WORKER,
                "the Lua worker answered static inspection without an inspection document",
                "reinstall ravel; the Lua worker is the ravel binary itself",
            )
            .into());
        }
    };

    let config_dir = Path::new(&entry.path)
        .parent()
        .expect("a canonical configuration entry has a parent");
    let home = home.map(PathBuf::from).filter(|home| home.is_absolute());
    let catalog = match &home {
        Some(home) => catalog::list(
            home,
            &settings.lua_skills.unwrap_or_default(),
            &[config_dir],
        ),
        None => Catalog::default(),
    };
    let path = std::env::var_os("PATH");
    let report = Report {
        configuration: configuration(&entry, &version, &evaluated),
        harnesses: discovery::harnesses(&directory.harnesses, &cwd, path.as_deref(), true),
        budgets: json!({
            "harnessRuns": limits.budgets.bounds()[0].to_json(),
            "deadline": limits.selection.to_json(),
        }),
        kinds: inspect_kinds::facts(
            &Context {
                catalog: &catalog,
                directory: &directory,
                source,
                limits: &limits,
            },
            &inspection,
            kind,
        ),
        home: home.is_some(),
        catalog: &catalog,
    };
    let only = kind.map(|_| inspect_kinds::references(&report.kinds));
    Ok(if json {
        format!("{}\n", report.to_json(only.as_deref()))
    } else {
        report.to_text(only.as_deref())
    })
}

/// Run the load phase of `entry` in the Lua worker, which describes the
/// configuration table. A failure of the load phase refuses as a launch
/// refuses it.
fn load(
    entry: &ConfigEntry,
    cwd: &Path,
    limits: &Limits,
    grants: &Grants,
    directory: &Directory,
) -> Result<Evaluated, Failure> {
    let source = entry.display();
    let unreadable = |what: &str| entry.admitted.unreadable(what);
    let language = &crate::lua_worker::front::LANGUAGE;
    let program = shared_front::executable(language)?;
    let launch = shared_front::launch(language, &program, Vec::new());
    // The load phase reaches neither load_context nor a harness run: the
    // worker refuses a harness run in the load phase itself.
    let setup = RunSetup {
        entry: signal_state::entry(),
        exit_dir: None,
        skill_directories: None,
    };
    let mut judge = |value: Value, sources| context::deliver(value, sources, true, limits, &source);
    let reply_judge = |reply: &Reply| match reply {
        Reply::Selection { .. } => Ok(()),
        Reply::Failure(failure) => Err(lua_refusal(failure, &source, "", limits)),
    };
    shared_front::inspect(
        language,
        &Admitted {
            name: &entry.path,
            unreadable: &unreadable,
        },
        launch,
        limits,
        Session {
            cwd,
            grants,
            directory,
            caller: None,
            setup: &setup,
            judge: &mut judge,
            reply_judge: &reply_judge,
        },
    )
}

/// The Configuration member: the entry, its language and version, each
/// module with its digest, and the reads of the load phase.
fn configuration(entry: &ConfigEntry, version: &str, evaluated: &Evaluated) -> Value {
    json!({
        "entry": entry.path,
        "language": languages::name(entry.engine),
        "version": version,
        "modules": evaluated.modules.iter().map(crate::config_worker::Module::to_json).collect::<Vec<_>>(),
        "reads": evaluated.reads.iter().map(crate::config_worker::Read::to_json).collect::<Vec<_>>(),
    })
}

/// Everything that the report shows.
struct Report<'a> {
    configuration: Value,
    harnesses: Value,
    budgets: Value,
    kinds: Vec<Value>,
    /// Whether HOME is an absolute path, so that Ravel lists the skills.
    home: bool,
    catalog: &'a Catalog,
}

impl Report<'_> {
    /// The plain report. With `only`, the Skills section shows the skills
    /// that those references name.
    fn to_text(&self, only: Option<&[String]>) -> String {
        let mut text = String::new();
        let configuration = &self.configuration;
        let _ = writeln!(text, "Configuration");
        let _ = writeln!(
            text,
            "  entry: {} ({})",
            plain(&configuration["entry"]),
            plain(&configuration["language"])
        );
        let _ = writeln!(text, "  version: {}", plain(&configuration["version"]));
        for module in configuration["modules"].as_array().into_iter().flatten() {
            let _ = writeln!(
                text,
                "  module: {} ({} bytes, sha256 {})",
                plain(&module["name"]),
                module["bytes"],
                plain(&module["sha256"])
            );
        }
        let reads = configuration["reads"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        if reads.is_empty() {
            let _ = writeln!(text, "  reads: none");
        }
        for read in &reads {
            let _ = writeln!(
                text,
                "  read: {} {} ({} bytes, sha256 {})",
                plain(&read["via"]),
                plain(&read["name"]),
                read["bytes"],
                plain(&read["sha256"])
            );
        }
        if !self.home {
            let _ = writeln!(
                text,
                "  HOME is not an absolute path, so Ravel lists no namespace and no skill"
            );
        }

        let _ = writeln!(text, "\nHarness entries");
        let harnesses = self.harnesses.as_array().cloned().unwrap_or_default();
        if harnesses.is_empty() {
            let _ = writeln!(text, "  none");
        }
        for harness in &harnesses {
            let adapter = harness["adapter"]
                .as_str()
                .map_or_else(|| "no adapter".to_owned(), |name| format!("adapter {name}"));
            let found = match harness["resolved"].as_str() {
                Some(path) => format!("resolves to {path}"),
                None => format!("does not resolve ({})", plain(&harness["reason"])),
            };
            let _ = writeln!(
                text,
                "  {}: program {}, {adapter}, {found}",
                plain(&harness["name"]),
                plain(&harness["program"])
            );
        }

        let _ = writeln!(text, "\nBudgets");
        let bound = |value: &Value, unit: &str| -> String {
            let from = match value["from"].as_str() {
                Some("default") => "the default".to_owned(),
                Some(other) => other.to_owned(),
                None => String::new(),
            };
            format!("{} {unit} ({from})", value[unit])
        };
        let _ = writeln!(
            text,
            "  harnessRuns: {}",
            bound(&self.budgets["harnessRuns"], "runs")
        );
        let _ = writeln!(
            text,
            "  whole deadline: {}",
            bound(&self.budgets["deadline"], "ms")
        );

        text.push_str(&inspect_kinds::text(&self.kinds));
        text.push_str(&skills_text(self.catalog, only));
        text
    }

    /// The `--json` report.
    fn to_json(&self, only: Option<&[String]>) -> Value {
        let mut report = skills_json(self.catalog, only);
        report["configuration"] = self.configuration.clone();
        report["harnesses"] = self.harnesses.clone();
        report["budgets"] = self.budgets.clone();
        report["kinds"] = json!(self.kinds);
        report
    }
}

/// Whether `skill` is one that a reference of `only` names.
fn named(skill: &Skill, only: Option<&[String]>) -> bool {
    only.is_none_or(|references| {
        references.iter().any(|reference| {
            *reference == skill.identifier
                || reference
                    .strip_suffix(":*")
                    .is_some_and(|namespace| namespace == skill.namespace)
        })
    })
}

fn plain(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

/// The source of a namespace as a report shows it: its place and its path,
/// with the canonical path when a link leads there.
fn source_text(namespace: &Namespace) -> String {
    let mut text = format!("{} {}", namespace.place.describe(), namespace.path);
    if let Some(origin) = namespace
        .origin
        .as_ref()
        .filter(|origin| **origin != namespace.path)
    {
        let _ = write!(text, " -> {origin}");
    }
    text
}

fn hook_text(hook: &Hook) -> String {
    match &hook.handler {
        Handler::Inject(path) => format!("{} inject {path}", hook.event),
        Handler::Run { argv, timeout_ms } => {
            let blocks = if hook.can_block() { ", can block" } else { "" };
            format!(
                "{} run {} (timeout {timeout_ms} ms{blocks})",
                hook.event,
                argv.join(" ")
            )
        }
    }
}

/// The sections Namespaces, Skills and Invalid entries of the plain report.
fn skills_text(catalog: &Catalog, only: Option<&[String]>) -> String {
    let mut text = String::new();
    let _ = writeln!(text, "\nNamespaces");
    if catalog.namespaces.is_empty() {
        let _ = writeln!(text, "  none");
    }
    let mut shown = std::collections::BTreeSet::new();
    for namespace in &catalog.namespaces {
        if !shown.insert(namespace.name.clone()) {
            continue;
        }
        let places = catalog.conflict(&namespace.name);
        if !places.is_empty() {
            let sources: Vec<String> = places.iter().map(|place| source_text(place)).collect();
            let _ = writeln!(
                text,
                "  {}: conflict, refuses as skill_namespace_conflict; given by {}",
                namespace.name,
                sources.join(", and by ")
            );
            continue;
        }
        let _ = write!(text, "  {}: {}", namespace.name, source_text(namespace));
        if namespace.roots != ["."] && !namespace.roots.is_empty() {
            let _ = write!(text, ", roots {}", namespace.roots.join(", "));
        }
        match &namespace.refusal {
            Some(refusal) => {
                let _ = writeln!(text, "; refuses as {}: {}", refusal.code, refusal.message);
            }
            None => text.push('\n'),
        }
    }

    let _ = writeln!(text, "\nSkills");
    let valid: Vec<&Skill> = catalog
        .skills
        .iter()
        .filter(|skill| skill.valid() && named(skill, only))
        .collect();
    if valid.is_empty() {
        let _ = writeln!(text, "  none");
    }
    for skill in valid {
        let _ = writeln!(text, "  {}", skill.identifier);
        let _ = writeln!(
            text,
            "    file: {} ({} skill)",
            skill.file,
            skill.shape.as_str()
        );
        if let Some(namespace) = namespace_of(catalog, skill) {
            // The Namespaces section shows the path of the source.
            let _ = writeln!(text, "    source: {}", namespace.place.describe());
        }
        if let Some((description, origin)) = &skill.facts.description {
            let _ = writeln!(text, "    description ({}): {description}", origin.as_str());
        }
        for hook in &skill.facts.hooks {
            let _ = writeln!(text, "    hook: {}", hook_text(hook));
        }
        if !skill.facts.ignored.is_empty() {
            let _ = writeln!(text, "    ignored keys: {}", skill.facts.ignored.join(", "));
        }
    }

    let _ = writeln!(text, "\nInvalid entries");
    let mut none = true;
    for namespace in &catalog.namespaces {
        if let Some(refusal) = &namespace.refusal {
            none = false;
            let _ = writeln!(
                text,
                "  namespace {} at {}: {} ({})",
                namespace.name, namespace.path, refusal.message, refusal.code
            );
        }
    }
    for skill in catalog.skills.iter().filter(|skill| !skill.valid()) {
        none = false;
        let _ = writeln!(
            text,
            "  skill {} at {}: {} (skill_invalid)",
            skill.identifier,
            skill.file,
            skill.facts.problems.join("; ")
        );
    }
    for entry in &catalog.unrecognised {
        none = false;
        let _ = writeln!(text, "  {}: {} ({})", entry.path, entry.what, entry.code);
    }
    if none {
        let _ = writeln!(text, "  none");
    }
    text
}

fn namespace_of<'a>(catalog: &'a Catalog, skill: &Skill) -> Option<&'a Namespace> {
    catalog
        .namespaces
        .iter()
        .find(|namespace| namespace.name == skill.namespace)
}

/// The members `namespaces`, `skills` and `invalid` of the `--json` report,
/// with `schemaVersion`.
fn skills_json(catalog: &Catalog, only: Option<&[String]>) -> Value {
    let namespaces: Vec<Value> = catalog
        .namespaces
        .iter()
        .map(|namespace| {
            json!({
                "name": namespace.name,
                "place": namespace.place.kind(),
                "location": match namespace.place {
                    catalog::Place::Configured(index) => json!(format!("skills.sources[{index}]")),
                    _ => Value::Null,
                },
                "path": namespace.path,
                "origin": namespace.origin,
                "roots": namespace.roots,
                "conflict": !catalog.conflict(&namespace.name).is_empty(),
                "refusal": namespace.refusal.as_ref().map(|refusal| json!({
                    "code": refusal.code,
                    "message": refusal.message,
                })),
            })
        })
        .collect();
    let skills: Vec<Value> = catalog
        .skills
        .iter()
        .filter(|skill| skill.valid() && named(skill, only))
        .map(|skill| {
            let (description, origin) = skill
                .facts
                .description
                .as_ref()
                .map_or((None, None), |(text, origin)| {
                    (Some(text.clone()), Some(origin_key(*origin)))
                });
            json!({
                "identifier": skill.identifier,
                "namespace": skill.namespace,
                "bareName": skill.bare,
                "place": namespace_of(catalog, skill).map(|namespace| namespace.place.kind()),
                "file": skill.file,
                "form": skill.shape.as_str(),
                "description": description,
                "descriptionFrom": origin,
                "hooks": skill.facts.hooks.iter().map(hook_json).collect::<Vec<_>>(),
                "ignoredKeys": skill.facts.ignored,
            })
        })
        .collect();
    let mut invalid: Vec<Value> = Vec::new();
    for namespace in &catalog.namespaces {
        if let Some(refusal) = &namespace.refusal {
            invalid.push(json!({
                "kind": "namespace",
                "name": namespace.name,
                "place": namespace.place.kind(),
                "path": namespace.path,
                "code": refusal.code,
                "reasons": [refusal.message],
            }));
        }
    }
    for skill in catalog.skills.iter().filter(|skill| !skill.valid()) {
        invalid.push(json!({
            "kind": "skill",
            "identifier": skill.identifier,
            "path": skill.file,
            "code": "skill_invalid",
            "reasons": skill.facts.problems,
        }));
    }
    for entry in &catalog.unrecognised {
        invalid.push(json!({
            "kind": "entry",
            "path": entry.path,
            "code": entry.code,
            "reasons": [entry.what],
        }));
    }
    json!({
        "schemaVersion": 1,
        "namespaces": namespaces,
        "skills": skills,
        "invalid": invalid,
    })
}

fn origin_key(origin: super::form::Origin) -> &'static str {
    match origin {
        super::form::Origin::Metadata => "metadata",
        super::form::Origin::Paragraph => "paragraph",
    }
}

fn hook_json(hook: &Hook) -> Value {
    match &hook.handler {
        Handler::Inject(path) => json!({"event": hook.event, "inject": path}),
        Handler::Run { argv, timeout_ms } => json!({
            "event": hook.event,
            "run": argv,
            "timeoutMs": timeout_ms,
            "blocks": hook.can_block(),
        }),
    }
}
