//! `ravel inspect-config`: static inspection of a Lua configuration
//! (docs/specs/skill-discovery.md#ravel-inspect-config).
//!
//! The command reads the settings and the skills in place. It calls no
//! function of the configuration, runs no harness, captures no source, writes
//! no cache object and creates no result channel.
//!
//! The command shows the configuration entry and the sections Namespaces,
//! Skills and Invalid entries. The spec's sections of the harness entries, the
//! budgets and the kinds need the load phase of the configuration, which the
//! command does not run yet.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::catalog::{self, Catalog, Namespace, Skill};
use super::form::{Handler, Hook};
use crate::authority;
use crate::languages;
use crate::refusal::{EXIT_MALFORMED, EXIT_WORKER, Failure, Refusal, Stage};
use crate::settings::Settings;

/// Inspect the configuration entry that `config` names, or the default entry,
/// and write the report to standard output.
pub fn run(config: Option<&Path>, json: bool) -> Result<(), Failure> {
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
    let language = languages::name(entry.engine);
    let report = if json {
        format!("{}\n", to_json(&entry.path, language, &catalog))
    } else {
        to_text(&entry.path, language, home.is_some(), &catalog)
    };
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
            format!(
                "{} run {} (timeout {timeout_ms} ms)",
                hook.event,
                argv.join(" ")
            )
        }
    }
}

/// The plain report.
fn to_text(entry: &str, language: &str, home: bool, catalog: &Catalog) -> String {
    let mut text = String::new();
    let _ = writeln!(text, "Configuration");
    let _ = writeln!(text, "  entry: {entry} ({language})");
    if !home {
        let _ = writeln!(
            text,
            "  HOME is not an absolute path, so Ravel lists no namespace and no skill"
        );
    }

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
        .filter(|skill| skill.valid())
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

/// The `--json` report.
fn to_json(entry: &str, language: &str, catalog: &Catalog) -> Value {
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
        .filter(|skill| skill.valid())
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
        "configuration": {"entry": entry, "language": language},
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
        Handler::Run { argv, timeout_ms } => {
            json!({"event": hook.event, "run": argv, "timeoutMs": timeout_ms})
        }
    }
}
