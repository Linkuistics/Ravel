//! The skill selection of a Lua launch: its checks against the namespaces and
//! the skills, the capture of the sources that it names, the delivery record
//! and the prepared prompt (docs/specs/skill-discovery.md, "Skill selection in
//! a Lua configuration", "The order of a Lua launch" and "Delivery under
//! Lua").
//!
//! The Ravel CLI runs this after the evaluation. The worker reads no skill,
//! so a function chooses skills by their references, and this module checks
//! them afterwards. A source that the selection does not name is listed but
//! never captured, so a broken source refuses only a session that names it.
//!
//! A command route receives the whole preamble, then the caller block. The
//! adapters `claude-code`, `codex` and `gemini-cli` send the parts of the
//! record through their native channels, and the prompt holds the short
//! preamble and the caller block (`native.rs`). The adapter `gemini-cli`
//! also plans a session home, which a launch creates (`gemini_home.rs`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Instant;

use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::bounds::{self, Actual, Limits, Subject};
use super::cache::Cache;
use super::catalog::{self, Catalog, Namespace, Skill};
use super::form::{Facts, Handler, Hook, INJECT_CHARS, Shape};
use super::gemini_home;
use super::launch::{random_nonce, wrap_with};
use super::native::{self, Channel, Gap, NativeHook};
use super::settings::LuaSkillSettings;
use super::snapshot::{self, Budget, Generated};
use super::watch::Watch;
use super::{Captured, capture_namespace, metadata, publish_record, record_directory, refuse};
use crate::refusal::Refusal;

/// The environment variable that holds the path of the delivery record in
/// the managed process (docs/specs/skill-discovery.md#ravel_skill_delivery).
pub const SKILL_DELIVERY: &str = "RAVEL_SKILL_DELIVERY";

/// The file of the delivery record inside its retained directory.
pub const RECORD_FILE: &str = "delivery.json";

const MIB: u64 = 1024 * 1024;

/// The count and byte bounds of a Lua launch
/// (docs/specs/skill-discovery.md#bounds).
pub const APPLIED_LIMIT: u64 = 64;
pub const AVAILABLE_LIMIT: u64 = 1_024;
pub const BARE_NAMES_LIMIT: u64 = 64;
pub const NAMESPACES_LIMIT: u64 = 256;
pub const SOURCES_LIMIT: u64 = 64;
pub const APPLIED_FILE_BYTES: u64 = 65_536;
pub const RECORD_BYTES: u64 = MIB;
pub const PREAMBLE_BYTES: u64 = MIB;

const APPLIED_SKILLS: Subject = Subject {
    name: "appliedSkills",
    unit: "skills",
    remedy: "apply fewer skills, for example by naming skills one by one in place of a \
             pattern; Ravel never leaves out a selected skill",
};
const AVAILABLE_SKILLS: Subject = Subject {
    name: "availableSkills",
    unit: "skills",
    remedy: "offer fewer available skills, for example by naming skills one by one in place of \
             a pattern; Ravel never leaves out a selected skill",
};
const BARE_NAME_NAMESPACES: Subject = Subject {
    name: "bareNameNamespaces",
    unit: "namespaces",
    remedy: "list fewer namespaces in bare_names",
};
const LISTED_NAMESPACES: Subject = Subject {
    name: "listedNamespaces",
    unit: "namespaces",
    remedy: "give the session fewer namespaces: remove owner namespaces, configured sources or \
             installed sources that the sessions do not use, or set skills.defaults to false",
};
const LUA_SOURCES: Subject = Subject {
    name: "skillSources",
    unit: "sources",
    remedy: "select skills from fewer namespaces; Ravel never leaves out a selected skill",
};
const APPLIED_FILE: Subject = Subject {
    name: "appliedSkillFileBytes",
    unit: "bytes",
    remedy: "make the skill file smaller, and move its detail to supporting files that it \
             refers to; Ravel never truncates an applied skill",
};
const RECORD: Subject = Subject {
    name: "deliveryRecordBytes",
    unit: "bytes",
    remedy: "select fewer skills, or give them shorter descriptions and bodies; Ravel never \
             leaves out a selected skill",
};
const DEVELOPER_MESSAGE: Subject = Subject {
    name: "argumentBytes",
    unit: "bytes",
    remedy: "apply fewer skills, or make their bodies smaller, so that the developer message of \
             Codex fits one argument of the platform; Ravel never leaves out a selected skill",
};
const PREAMBLE: Subject = Subject {
    name: "preambleBytes",
    unit: "bytes",
    remedy: "apply fewer skills, or make their bodies smaller; Ravel never leaves out a \
             selected skill",
};

/// The remedy of a prepared prompt over its bound under Lua.
const PROMPT_REMEDY: &str = "give a smaller task that refers to supporting files, or apply fewer \
                             or smaller skills; Ravel never truncates the task or leaves out a \
                             selected skill";

/// The skill selection of a route, as the worker sent it: the references of
/// `applied` and `available`, and the namespaces of `bare_names`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Requested {
    pub applied: Vec<String>,
    pub available: Vec<String>,
    pub bare_names: Vec<String>,
}

impl Requested {
    /// The `skills` member of a selection document: an object of three
    /// arrays of strings, each present.
    pub fn from_document(value: &Value) -> Result<Requested, String> {
        let fields = value
            .as_object()
            .ok_or_else(|| "`skills` must be an object".to_owned())?;
        if let Some(unknown) = fields
            .keys()
            .find(|key| !["applied", "available", "bareNames"].contains(&key.as_str()))
        {
            return Err(format!(
                "`skills` holds the unknown member `{unknown}`: it has only applied, available \
                 and bareNames"
            ));
        }
        let strings = |name: &str| -> Result<Vec<String>, String> {
            fields
                .get(name)
                .and_then(Value::as_array)
                .ok_or_else(|| format!("`skills.{name}` must be an array of strings"))?
                .iter()
                .map(|item| {
                    item.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| format!("`skills.{name}` must be an array of strings"))
                })
                .collect()
        };
        Ok(Requested {
            applied: strings("applied")?,
            available: strings("available")?,
            bare_names: strings("bareNames")?,
        })
    }

    /// Whether the selection names no skill. A bare-name map alone delivers
    /// nothing, because it names only delivered skills.
    pub fn names_no_skill(&self) -> bool {
        self.applied.is_empty() && self.available.is_empty()
    }
}

/// The route that receives a delivery, as the check of hooks names it.
#[derive(Clone, Copy, Debug)]
pub enum Route<'a> {
    Command,
    Harness {
        entry: &'a str,
        adapter: &'a str,
    },
    /// A route that a function computes, which static inspection cannot
    /// know.
    Computed,
}

/// A source that the delivery captured, as the notice names it.
#[derive(Debug)]
pub struct Source {
    pub namespace: String,
    pub place: &'static str,
    pub digest: String,
}

/// The delivery of one Lua launch.
#[derive(Debug)]
pub struct SkillDelivery {
    /// The absolute path of the published delivery record.
    pub record_path: String,
    /// The whole preamble, without a final newline.
    pub preamble: String,
    /// The prepared prompt: the whole preamble on a prompt channel, or the
    /// short preamble on a native channel, then the label line and the
    /// caller block.
    pub prompt: String,
    /// The channel of the route.
    pub channel: Channel,
    /// The delivery options that the adapter adds after the directory
    /// options. Empty on a prompt channel.
    pub options: Vec<String>,
    /// The delivery options as the routing notice shows them, with
    /// `<skill-text>` in place of the skill text that an option holds.
    pub shown_options: Vec<String>,
    /// Each file that the route reads from the directory of the record, with
    /// what it holds.
    pub generated: Vec<(String, &'static str)>,
    /// The native hooks that the route declares.
    pub hooks: Vec<NativeHook>,
    /// The gaps of the delivery on its route.
    pub gaps: Vec<Gap>,
    /// Whether an applied skill declares a hook.
    pub handlers: bool,
    /// The session home that a launch on Gemini CLI creates, with the
    /// generated extension `ravel-skills`. `None` on every other channel.
    pub session_home: Option<gemini_home::Plan>,
    pub resolution_ms: u128,
    pub sources: Vec<Source>,
    pub applied: Vec<String>,
    pub available: Vec<String>,
    /// Each bare name of the map and the identifier that it names, in byte
    /// order of the names.
    pub bare_names: Vec<(String, String)>,
}

impl SkillDelivery {
    /// The `skills` member of the JSON routing notice of a Lua launch. It
    /// shows no prompt text, no skill body and no hook context
    /// (docs/specs/skill-discovery.md#the-routing-notice-and-the-logs).
    pub fn notice(&self, original: &str) -> Value {
        json!({
            "deliveryPath": self.record_path,
            "resolutionMs": self.resolution_ms,
            "sources": self.sources.iter().map(|source| json!({
                "namespace": source.namespace,
                "place": source.place,
                "resourceDigest": source.digest,
                "disposition": "captured",
            })).collect::<Vec<_>>(),
            "applied": self.applied,
            "available": self.available,
            "bareNames": self.bare_names.iter().map(|(name, id)| json!({
                "name": name,
                "id": id,
            })).collect::<Vec<_>>(),
            "channel": self.channel.name(),
            "hooks": self.hooks.iter().map(|hook| json!({
                "event": hook.event,
                "native": hook.native,
                "skills": hook.skills,
            })).collect::<Vec<_>>(),
            "limitations": self.gaps.iter().map(|gap| gap.code).collect::<Vec<_>>(),
            "originalPrompt": measure(original),
            "prompt": measure(&self.prompt),
        })
    }
}

fn measure(text: &str) -> Value {
    json!({
        "bytes": text.len(),
        "sha256": snapshot::hex(&Sha256::digest(text.as_bytes())),
    })
}

/// Check `requested` against the namespaces and the skills under `home`,
/// capture the sources that it names, and publish its delivery record. The
/// deadline of `settings` runs from this call, which follows the evaluation.
///
/// `None` means an empty skill selection: Ravel then delivers nothing, and
/// the prompt stays the original prompt.
pub fn deliver(
    home: Option<&Path>,
    settings: &LuaSkillSettings,
    config_dir: &Path,
    requested: &Requested,
    route: Route<'_>,
    original: &str,
) -> Result<Option<SkillDelivery>, Refusal> {
    if requested.names_no_skill() {
        return Ok(None);
    }
    let started = Instant::now();
    let watch = catalog::watch(settings);
    let delivered = watched(
        home, settings, config_dir, requested, route, original, &watch,
    )
    .and_then(|delivered| {
        watch.enter("the end of the resolution", None);
        watch.check().map(|()| delivered)
    })
    .map_err(|refusal| watch.overrule(refusal))?;
    Ok(delivered.map(|mut delivered| {
        delivered.resolution_ms = started.elapsed().as_millis();
        delivered
    }))
}

/// The selected skills in their delivered order.
#[derive(Debug)]
pub struct Selection<'c> {
    pub applied: Vec<&'c Skill>,
    pub available: Vec<&'c Skill>,
    /// Each bare name of the map and the identifier that it names, in byte
    /// order of the names.
    pub bare_names: Vec<(String, String)>,
}

/// Why a skill selection refuses before any capture: a refusal of the
/// check, or the refusal that the listing holds for a source that the
/// selection names.
#[derive(Debug)]
pub enum Blocked<'c> {
    Refused(Refusal),
    Source(&'c Namespace),
}

impl From<Refusal> for Blocked<'_> {
    fn from(refusal: Refusal) -> Self {
        Blocked::Refused(refusal)
    }
}

/// Check `requested` against `catalog`, before any capture: the bounds, the
/// namespaces that it names, the expansion of its references, the hooks of
/// the applied skills and the number of sources. A launch runs this check
/// on its listing, and static inspection runs it too, so both refuse with
/// the same code (docs/specs/skill-discovery.md, "Checks before the
/// launch").
///
/// `None` means that the selection delivers no skill.
pub fn check<'c>(
    catalog: &'c Catalog,
    requested: &Requested,
    route: Route<'_>,
) -> Result<Option<Selection<'c>>, Blocked<'c>> {
    bounds::count(
        BARE_NAME_NAMESPACES,
        BARE_NAMES_LIMIT,
        requested.bare_names.len(),
        "the namespaces of bare_names",
    )
    .map_err(|refusal| refusal.location("bare_names"))?;
    bounds::count(
        LISTED_NAMESPACES,
        NAMESPACES_LIMIT,
        catalog.namespaces.len(),
        "the namespaces of the three places",
    )?;
    for name in requested
        .applied
        .iter()
        .chain(&requested.available)
        .filter_map(|reference| reference.split_once(':').map(|(namespace, _)| namespace))
        .chain(requested.bare_names.iter().map(String::as_str))
    {
        namespace_of(catalog, name)?;
    }
    let selection = select(catalog, requested)?;
    if selection.applied.is_empty() && selection.available.is_empty() {
        return Ok(None);
    }
    for skill in &selection.applied {
        check_hooks(&skill.identifier, &skill.facts, route)?;
    }
    let namespaces: BTreeSet<&str> = selection
        .applied
        .iter()
        .chain(&selection.available)
        .map(|skill| skill.namespace.as_str())
        .collect();
    bounds::count(
        LUA_SOURCES,
        SOURCES_LIMIT,
        namespaces.len(),
        "the sources of the selected namespaces",
    )?;
    Ok(Some(selection))
}

fn watched(
    home: Option<&Path>,
    settings: &LuaSkillSettings,
    config_dir: &Path,
    requested: &Requested,
    route: Route<'_>,
    original: &str,
    watch: &Watch,
) -> Result<Option<SkillDelivery>, Refusal> {
    let home = home.filter(|home| home.is_absolute());
    watch.enter("the listing of the namespaces", None);
    let mut catalog = match home {
        Some(home) => catalog::list_watched(home, settings, &[config_dir], watch),
        None => Catalog::default(),
    };
    watch.check()?;
    // A source refusal of a named namespace refuses the session with its own
    // code, so the refusal leaves the listing.
    let selection = match check(&catalog, requested, route) {
        Ok(Some(selection)) => selection,
        Ok(None) => return Ok(None),
        Err(Blocked::Refused(refusal)) => return Err(refusal),
        Err(Blocked::Source(namespace)) => {
            let name = namespace.name.clone();
            return Err(catalog
                .namespaces
                .iter_mut()
                .find(|namespace| namespace.name == name)
                .and_then(|namespace| namespace.refusal.take())
                .expect("the check names a namespace whose source refused"));
        }
    };
    let Some(home) = home else {
        unreachable!("an empty listing selects no skill");
    };

    // Capture each namespace of a delivered skill, once, in byte order.
    let namespaces: BTreeSet<&str> = selection
        .applied
        .iter()
        .chain(&selection.available)
        .map(|skill| skill.namespace.as_str())
        .collect();
    watch.enter("the opening of the cache", None);
    watch.check()?;
    let cache = Cache::open(home)?;
    let mut budget = Budget {
        limits: Limits {
            sources: SOURCES_LIMIT,
            ..Limits::current()
        },
        total_bytes: 0,
    };
    let mut captured: BTreeMap<&str, Captured> = BTreeMap::new();
    let mut sources = Vec::with_capacity(namespaces.len());
    for name in namespaces {
        let namespace = catalog
            .namespaces
            .iter()
            .find(|namespace| namespace.name == name)
            .expect("a selected skill has its namespace");
        let boundary = namespace
            .origin
            .as_deref()
            .expect("the listing reached the boundary of a namespace that gives a skill");
        let snapshot =
            capture_namespace(namespace, Path::new(boundary), &cache, watch, &mut budget)?;
        sources.push(Source {
            namespace: name.to_owned(),
            place: namespace.place.kind(),
            digest: snapshot.digest.clone(),
        });
        captured.insert(name, snapshot);
    }

    // Each selected skill again, from its snapshot, so that the delivery
    // holds the bytes that it checked.
    watch.enter("the check of the selected skills", None);
    watch.check()?;
    let mut applied = Vec::with_capacity(selection.applied.len());
    for skill in &selection.applied {
        let tree = &captured[skill.namespace.as_str()].tree;
        let (facts, text) = retained(tree, skill)?;
        check_hooks(&skill.identifier, &facts, route)?;
        let text = text.expect("a valid skill has its text");
        if text.len() as u64 > APPLIED_FILE_BYTES {
            return Err(bounds::exceeded(
                APPLIED_FILE,
                APPLIED_FILE_BYTES,
                Actual::Exact(text.len() as u64),
                &format!("the skill file of the applied skill {}", skill.identifier),
            )
            .source(skill.file.clone()));
        }
        let body = metadata::split(&text)
            .map(|split| split.body.to_owned())
            .unwrap_or_default();
        applied.push(Entry::new(skill, tree, facts, body));
    }
    let mut available = Vec::with_capacity(selection.available.len());
    for skill in &selection.available {
        let tree = &captured[skill.namespace.as_str()].tree;
        let (facts, _) = retained(tree, skill)?;
        available.push(Entry::new(skill, tree, facts, String::new()));
    }

    let preamble = render(
        &applied,
        &available,
        &selection.bare_names,
        Catalogue::Whole,
    );
    bounded(PREAMBLE, PREAMBLE_BYTES, preamble.len(), "the preamble")?;
    let record = record(&applied, &available, &selection.bare_names, &preamble);
    let bytes = serde_json::to_vec(&record).expect("a JSON value encodes");
    bounded(RECORD, RECORD_BYTES, bytes.len(), "the delivery record")?;
    // The directory of the record also holds the files that the adapters
    // generate for it. They depend on the record alone, so one skill
    // selection over the same snapshots gives one directory on every route.
    let mut files: Vec<Generated> = vec![(RECORD_FILE.to_owned(), bytes)];
    files.extend(claude_files(&applied, &available, &selection.bare_names));

    let channel = Channel::of(route).expect("a launch knows its route");
    let applied_facts: Vec<(&str, &Facts)> = applied
        .iter()
        .map(|entry| (entry.id.as_str(), &entry.facts))
        .collect();
    let available_facts: Vec<&Facts> = available.iter().map(|entry| &entry.facts).collect();
    let hooks = native::hooks(channel, &applied_facts);
    let shape = native::Shape::of(&applied_facts, &available_facts);
    let directory = record_directory(&cache, &files)?;
    let record_path = format!("{directory}/{RECORD_FILE}");
    let mut session_home = None;
    let (short, options, generated) = match channel {
        Channel::Prompt => (None, Vec::new(), Vec::new()),
        Channel::ClaudeCode => {
            let ravel = native::ravel_executable()?;
            let options =
                native::claude_options(&directory, available.len(), &ravel, &record_path, &hooks);
            let generated = files
                .iter()
                .filter(|(path, _)| path.starts_with(native::CLAUDE_DIR))
                .map(|(path, _)| {
                    let holds = if path == native::CLAUDE_SYSTEM_FILE {
                        "the system file: the applied skills, the bare-name map and the obligations"
                    } else if path.ends_with("/plugin.json") {
                        "the manifest of a session plugin"
                    } else {
                        "the native skill of an available skill"
                    };
                    (format!("{directory}/{path}"), holds)
                })
                .collect();
            (
                Some(native::short_preamble(channel, &record_path)),
                options,
                generated,
            )
        }
        Channel::Codex => {
            let ravel = native::ravel_executable()?;
            let options = native::codex_options(&ravel, &record_path, &preamble, &hooks);
            // The developer message is one argument, with its terminating
            // byte (docs/specs/skill-discovery.md#bounds).
            let message = native::codex_developer_option(&preamble);
            bounded(
                DEVELOPER_MESSAGE,
                native::argument_limit(),
                message.len() + 1,
                "the argument of the developer message of Codex, with its terminating byte",
            )?;
            (
                Some(native::short_preamble(channel, &record_path)),
                options,
                Vec::new(),
            )
        }
        Channel::GeminiCli => {
            let ravel = native::ravel_executable()?;
            for path in [&ravel, &record_path] {
                substitution_free(path)?;
            }
            let extension = vec![
                (
                    native::GEMINI_MANIFEST_FILE,
                    native::gemini_manifest().into_bytes(),
                ),
                (
                    native::GEMINI_CONTEXT_FILE,
                    gemini_context(&preamble, &applied)?.into_bytes(),
                ),
                (
                    native::GEMINI_HOOKS_FILE,
                    native::gemini_hooks(&ravel, &record_path, &hooks).into_bytes(),
                ),
            ];
            let plan = gemini_home::plan(&gemini_home::owner_directory(home), extension)?;
            let generated = plan
                .files
                .iter()
                .map(|(path, _)| {
                    let holds = if *path == native::GEMINI_CONTEXT_FILE {
                        "the context file: the applied skills, the catalogue, the bare-name map, \
                         the obligations and the inject text of session-start and delegate-start"
                    } else if *path == native::GEMINI_HOOKS_FILE {
                        "the hooks of the extension ravel-skills"
                    } else {
                        "the manifest of the extension ravel-skills"
                    };
                    (format!("{}/{path}", native::SESSION_HOME_SHOWN), holds)
                })
                .collect();
            session_home = Some(plan);
            (
                Some(native::short_preamble(channel, &record_path)),
                Vec::new(),
                generated,
            )
        }
    };
    let prompt = wrap_with(
        short.as_deref().unwrap_or(&preamble),
        original,
        &mut random_nonce,
        PROMPT_REMEDY,
    )?;
    watch.enter("the publication of the delivery record", None);
    watch.check()?;
    let published = publish_record(&cache, &files, watch)?;
    debug_assert_eq!(published, directory);
    Ok(Some(SkillDelivery {
        record_path,
        preamble,
        prompt,
        channel,
        shown_options: native::shown_options(&options),
        options,
        generated,
        gaps: native::gaps(channel, shape),
        handlers: shape.handlers,
        hooks,
        session_home,
        resolution_ms: 0,
        sources,
        applied: selection
            .applied
            .iter()
            .map(|skill| skill.identifier.clone())
            .collect(),
        available: selection
            .available
            .iter()
            .map(|skill| skill.identifier.clone())
            .collect(),
        bare_names: selection.bare_names,
    }))
}

/// Refuse a session that names the namespace `name` when the listing gives
/// it no source: no place gives it, two places give it, or its source
/// refused. A source refusal stays in the listing, with its own code.
fn namespace_of<'c>(catalog: &'c Catalog, name: &str) -> Result<(), Blocked<'c>> {
    let places: Vec<&Namespace> = catalog
        .namespaces
        .iter()
        .filter(|namespace| namespace.name == name)
        .collect();
    match places.as_slice() {
        [] => Err(refuse(
            "skill_not_found",
            format!("the skill selection names the namespace {name:?}, which no place gives"),
            "run `ravel inspect-config` to list the namespaces and the skills, then correct the \
             skill selection or add the namespace",
        )
        .location(name.to_owned())
        .into()),
        [namespace] => match namespace.refusal {
            Some(_) => Err(Blocked::Source(namespace)),
            None => Ok(()),
        },
        [..] => {
            let shown: Vec<String> = places
                .iter()
                .map(|place| format!("{} {}", place.place.describe(), place.path))
                .collect();
            Err(refuse(
                "skill_namespace_conflict",
                format!(
                    "the skill selection names the namespace {name:?}, which {} give; no place \
                     wins",
                    shown.join(" and ")
                ),
                "rename the owner directory or the configured source, or set skills.defaults to \
                 false",
            )
            .location(name.to_owned())
            .into())
        }
    }
}

/// Expand the references of `requested` and check the selected skills
/// (docs/specs/skill-discovery.md, "Order and overlap" and "Checks before the
/// launch").
fn select<'c>(catalog: &'c Catalog, requested: &Requested) -> Result<Selection<'c>, Refusal> {
    let expand = |field: &str| -> Result<Vec<&'c Skill>, Refusal> {
        let references = match field {
            "applied" => &requested.applied,
            _ => &requested.available,
        };
        let mut skills: Vec<&'c Skill> = Vec::new();
        for (index, reference) in references.iter().enumerate() {
            let at = format!("{field}[{}]", index + 1);
            let (namespace, name) = reference
                .split_once(':')
                .expect("the worker checked the form of each reference");
            let found: Vec<&'c Skill> = if name == "*" {
                catalog
                    .skills
                    .iter()
                    .filter(|skill| skill.namespace == namespace)
                    .collect()
            } else {
                let skill = catalog
                    .skills
                    .iter()
                    .find(|skill| skill.identifier == *reference)
                    .ok_or_else(|| {
                        refuse(
                            "skill_not_found",
                            format!(
                                "the skill selection names the skill {reference:?} at {at}, \
                                 which the namespace {namespace:?} does not hold"
                            ),
                            "run `ravel inspect-config` to list the skills of each namespace, \
                             then correct the reference",
                        )
                        .location(at.clone())
                    })?;
                vec![skill]
            };
            for skill in found {
                if !skill.valid() {
                    return Err(refuse(
                        "skill_invalid",
                        format!(
                            "the selected skill {} at {} {}",
                            skill.identifier,
                            skill.file,
                            skill.facts.problems.join("; it ")
                        ),
                        "repair the skill, or leave it out of the skill selection by naming the \
                         other skills of its namespace one by one",
                    )
                    .source(skill.file.clone())
                    .location(at.clone()));
                }
                // A skill that an earlier reference gave keeps its first
                // place.
                if !skills
                    .iter()
                    .any(|seen| seen.identifier == skill.identifier)
                {
                    skills.push(skill);
                }
            }
        }
        Ok(skills)
    };
    let applied = expand("applied")?;
    let mut available: Vec<&'c Skill> = expand("available")?
        .into_iter()
        .filter(|skill| {
            !applied
                .iter()
                .any(|applied| applied.identifier == skill.identifier)
        })
        .collect();
    available.sort_by(|a, b| a.identifier.as_bytes().cmp(b.identifier.as_bytes()));
    bounds::count(
        APPLIED_SKILLS,
        APPLIED_LIMIT,
        applied.len(),
        "the applied skills after the expansion of patterns",
    )
    .map_err(|refusal| refusal.location("applied"))?;
    bounds::count(
        AVAILABLE_SKILLS,
        AVAILABLE_LIMIT,
        available.len(),
        "the available skills after the expansion of patterns",
    )
    .map_err(|refusal| refusal.location("available"))?;

    // Each delivered skill of a bare-name namespace answers its bare name,
    // and no namespace wins a shared one.
    let mut bare_names: BTreeMap<&str, &Skill> = BTreeMap::new();
    for skill in applied.iter().chain(&available) {
        if !requested.bare_names.contains(&skill.namespace) {
            continue;
        }
        if let Some(first) = bare_names.insert(&skill.bare, skill) {
            let (one, two) = if first.identifier < skill.identifier {
                (&first.identifier, &skill.identifier)
            } else {
                (&skill.identifier, &first.identifier)
            };
            return Err(refuse(
                "skill_bare_name_conflict",
                format!(
                    "the delivered skills {one} and {two} share the bare name {:?}, and both \
                     namespaces are in bare_names; no namespace wins",
                    skill.bare
                ),
                "remove one of the namespaces from bare_names, or leave one of the skills out \
                 of the skill selection",
            )
            .location("bare_names"));
        }
    }
    Ok(Selection {
        applied,
        available,
        bare_names: bare_names
            .into_iter()
            .map(|(name, skill)| (name.to_owned(), skill.identifier.clone()))
            .collect(),
    })
}

/// Refuse an applied skill whose hooks the route cannot carry. A command
/// route carries no handler, the adapters `claude-code` and `codex` carry
/// every handler, and the adapter `gemini-cli` carries some. Static
/// inspection cannot know a route that a function computes, so it refuses
/// nothing there (docs/specs/skill-discovery.md#hooks-on-each-harness).
fn check_hooks(identifier: &str, facts: &Facts, route: Route<'_>) -> Result<(), Refusal> {
    let Some(channel) = Channel::of(route) else {
        return Ok(());
    };
    let Some(hook) = facts.hooks.iter().find(|hook| !channel.carries(hook)) else {
        return Ok(());
    };
    let handler = handler_text(hook);
    let carrier = match (route, channel) {
        (Route::Harness { entry, .. }, Channel::GeminiCli) => format!(
            "the harness entry {entry:?} has the adapter gemini-cli, which carries inject on \
             session-start and delegate-start and every handler of prompt, after-write, \
             question and reply, but no other handler, because Gemini CLI has no compaction source of \
             SessionStart and no delegate event"
        ),
        (Route::Harness { entry, adapter }, _) => format!(
            "the harness entry {entry:?} has the adapter {adapter}, which carries no handler"
        ),
        _ => "a command route carries no handler".to_owned(),
    };
    Err(refuse(
        "skill_hook_unsupported",
        format!(
            "the applied skill {identifier} declares the handler {handler} on the event {}, and \
             {carrier}",
            hook.event
        ),
        "route the kind to a harness route whose adapter carries the handler, such as a route \
         to a harness entry with the adapter claude-code for Claude Code or codex for Codex, \
         which carry every handler, as full skill support states. Ravel never drops a handler",
    )
    .location(format!("hooks.{}", hook.event)))
}

/// Refuse a path that Gemini CLI would change inside a hook command. Gemini
/// CLI 0.71.1 replaces `${NAME}` in the hooks of an extension
/// (`recursivelyHydrateStrings`) and `$GEMINI_CWD` and its siblings in each
/// command (`expandCommand`), even inside quotes.
fn substitution_free(path: &str) -> Result<(), Refusal> {
    if !path.contains('$') {
        return Ok(());
    }
    Err(refuse(
        "skill_delivery_unavailable",
        format!(
            "the path {path:?} holds a $, and Gemini CLI substitutes variables in the command of \
             a hook, even inside quotes"
        ),
        "install ravel and keep the home directory at paths without a $, or route the kind to \
         Claude Code or Codex",
    )
    .source(path.to_owned()))
}

/// The context file of the extension `ravel-skills`: the whole preamble,
/// then the text of each `inject` handler of `session-start` and
/// `delegate-start`, in the order of `applied`. Gemini CLI sends the file to
/// the session and to each delegate, and it builds it again after a
/// compaction, so the text stays in the context
/// (docs/specs/skill-discovery.md#hooks-on-each-harness).
fn gemini_context(preamble: &str, applied: &[Entry]) -> Result<String, Refusal> {
    let quoted = |text: &str| serde_json::to_string(text).expect("a JSON string encodes");
    let mut text = preamble.to_owned();
    let mut index = 0;
    for entry in applied {
        let directory = entry.directory.as_deref().unwrap_or_default();
        for hook in &entry.facts.hooks {
            let Handler::Inject(path) = &hook.handler else {
                continue;
            };
            if !matches!(hook.event, "session-start" | "delegate-start") {
                continue;
            }
            let file = format!("{directory}/{path}");
            let injected = std::fs::read_to_string(&file)
                .ok()
                .filter(|injected| injected.chars().count() <= INJECT_CHARS)
                .ok_or_else(|| {
                    refuse(
                        "skill_invalid",
                        format!(
                            "the inject file {file} of the applied skill {} is not a UTF-8 file \
                             of at most {INJECT_CHARS} characters in its captured snapshot",
                            entry.id
                        ),
                        "repair the skill, or leave it out of the skill selection; keep the \
                         source quiet during a launch",
                    )
                    .source(file.clone())
                })?;
            index += 1;
            text.push_str(&format!(
                "\n\nThe applied skill {} injects this text at {}, up to the line \"End of injected \
                 text {index}.\"\n\n{}\n\nEnd of injected text {index}.",
                quoted(&entry.id),
                hook.event,
                injected.trim_end_matches('\n')
            ));
        }
    }
    Ok(text)
}

fn handler_text(hook: &Hook) -> String {
    match &hook.handler {
        Handler::Inject(path) => format!("inject {path}"),
        Handler::Run { argv, .. } => format!("run {}", argv.join(" ")),
    }
}

/// The facts and the text of `skill` in the snapshot tree `tree`. A skill
/// that changed into an invalid one between the listing and the capture
/// refuses as `skill_invalid`.
fn retained(tree: &str, skill: &Skill) -> Result<(Facts, Option<String>), Refusal> {
    let (facts, text) = catalog::read_again(Path::new(tree), skill);
    if !facts.problems.is_empty() {
        return Err(refuse(
            "skill_invalid",
            format!(
                "the selected skill {} {} in its captured snapshot",
                skill.identifier,
                facts.problems.join("; it ")
            ),
            "repair the skill, or leave it out of the skill selection; keep the source quiet \
             during a launch",
        )
        .source(skill.file.clone()));
    }
    Ok((facts, text))
}

fn bounded(subject: Subject, bound: u64, bytes: usize, what: &str) -> Result<(), Refusal> {
    let bytes = bytes as u64;
    if bytes > bound {
        return Err(bounds::exceeded(subject, bound, Actual::Exact(bytes), what));
    }
    Ok(())
}

/// One delivered skill at its retained paths.
struct Entry {
    id: String,
    file: String,
    directory: Option<String>,
    facts: Facts,
    body: String,
}

impl Entry {
    fn new(skill: &Skill, tree: &str, facts: Facts, body: String) -> Entry {
        let file = format!("{tree}/{}", skill.relative);
        let directory = match skill.shape {
            Shape::File => None,
            Shape::Directory => file.strip_suffix("/SKILL.md").map(str::to_owned),
        };
        Entry {
            id: skill.identifier.clone(),
            file,
            directory,
            facts,
            body,
        }
    }

    fn description(&self) -> &str {
        self.facts
            .description
            .as_ref()
            .map_or("", |(text, _)| text.as_str())
    }
}

/// The delivery record. Its member order is canonical, because a
/// `serde_json` object without `preserve_order` sorts its keys
/// (docs/specs/skill-discovery.md#the-delivery-record).
fn record(
    applied: &[Entry],
    available: &[Entry],
    bare_names: &[(String, String)],
    preamble: &str,
) -> Value {
    let mut hooks = Vec::new();
    for entry in applied {
        let directory = entry.directory.as_deref().unwrap_or_default();
        for hook in &entry.facts.hooks {
            hooks.push(match &hook.handler {
                Handler::Inject(path) => json!({
                    "event": hook.event,
                    "skill": entry.id,
                    "inject": format!("{directory}/{path}"),
                }),
                Handler::Run { argv, timeout_ms } => {
                    let mut argv = argv.clone();
                    argv[0] = format!("{directory}/{}", argv[0]);
                    json!({
                        "event": hook.event,
                        "skill": entry.id,
                        "run": argv,
                        "timeoutMs": timeout_ms,
                    })
                }
            });
        }
    }
    json!({
        "schemaVersion": 1,
        "applied": applied.iter().map(|entry| json!({
            "id": entry.id,
            "file": entry.file,
            "directory": entry.directory,
        })).collect::<Vec<_>>(),
        "available": available.iter().map(|entry| json!({
            "id": entry.id,
            "description": entry.description(),
            "file": entry.file,
            "directory": entry.directory,
        })).collect::<Vec<_>>(),
        "bareNames": bare_names.iter().map(|(name, id)| json!({
            "name": name,
            "id": id,
        })).collect::<Vec<_>>(),
        "hooks": hooks,
        "instructions": preamble,
    })
}

/// The obligations of the preamble under Lua
/// (docs/specs/skill-discovery.md#the-preamble-under-lua).
const OBLIGATIONS: &str = "\
Obligations:
1. Follow each applied skill for the whole session. When an applied skill needs a supporting file, read that file relative to the directory of the skill.
2. When the task needs an available skill, read its file before the work that the skill governs. Read its supporting files relative to its directory. Do not read every skill in advance.
3. A skill identifier above names that delivered skill. So does a bare name of the bare-name map. For any other skill name, with or without a plugin namespace such as \"plugin:skill\", use native skill discovery.
4. When the caller names a concrete native tool or command, use that mechanism first. When it reports no match, say so. Then look for the same guidance among the delivered skills before you report it missing. When it reports another error, report that error in a visible reply to the human. Reasoning alone is not a report, because the human may not see it. Give that reply as its own step, before dependent work and before any ending command call. Do not go around that mechanism.
5. When the caller names a concrete file path, read that path. When the read fails, report the failure before dependent work. Do not use another location.
6. When the caller permits only one mechanism, obey that restriction. When that mechanism cannot load the guidance, report the limit in a visible reply to the human. Give that reply as its own step, before dependent work and before any ending command call. Do not use another mechanism.
7. When two different skills match one request and nothing names one of them, report the ambiguity before dependent work. Do not load a delivered copy and a native copy of the same guidance only because both exist.
8. Report a missing or unreadable file, or an ambiguous reference, before dependent work. Do not use another revision.
9. After a compaction or in a fresh context, read the delivery record again. Then follow its instructions before work continues. The environment variable RAVEL_SKILL_DELIVERY holds the path of the record. Do not use another record. When the variable is not set, report that the delivery context is missing. Do not guess a path.
10. Give each delegate the path of the delivery record and these obligations. Do not give a delegate your ending instructions, and forbid it to send your result.";

/// Where the preamble puts the available skills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Catalogue {
    /// The whole catalogue: each identifier, description and file.
    Whole,
    /// The system file of Claude Code, whose session plugins list the
    /// available skills. It sends the agent to the catalogue of the record.
    Native,
}

/// The instruction that stands in place of the catalogue in the system file
/// of Claude Code (docs/specs/skill-discovery.md#claude-code).
const NATIVE_CATALOGUE: &str = "\
Available skills reach this session as native skills of the harness. Each native skill has the name of its skill identifier, and its body names the skill file.
The catalogue of the delivery record holds the description and the file of each available skill. When the native skill listing shows a delivered skill without its description, read that catalogue before you choose a skill.
The environment variable RAVEL_SKILL_DELIVERY and the prompt give the path of the delivery record.
";

/// The preamble, without a final newline. Each path and identifier is a
/// JSON string literal, so it cannot become prompt structure. The text holds
/// no path of the record, because the record and its directory hold this
/// text.
fn render(
    applied: &[Entry],
    available: &[Entry],
    bare_names: &[(String, String)],
    catalogue: Catalogue,
) -> String {
    let quoted = |text: &str| serde_json::to_string(text).expect("a JSON string encodes");
    let mut text = String::from(
        "Ravel skill delivery\n\nThe owner's configuration selected these skills for this \
         session. Each path and each skill identifier below is a JSON string literal.\n",
    );
    if applied.is_empty() {
        text.push_str("\nApplied skills: none.\n");
    }
    for (index, entry) in applied.iter().enumerate() {
        text.push_str(&format!(
            "\nApplied skill {}: {}\nFile: {}\n",
            index + 1,
            quoted(&entry.id),
            quoted(&entry.file)
        ));
        match &entry.directory {
            Some(directory) => text.push_str(&format!("Directory: {}\n", quoted(directory))),
            None => text.push_str("Directory: none, because the skill is one file.\n"),
        }
        text.push_str(&format!(
            "The body of the skill file follows, up to the line \"End of applied skill {}.\"\n\n",
            index + 1
        ));
        text.push_str(entry.body.trim_end_matches('\n'));
        text.push_str(&format!("\n\nEnd of applied skill {}.\n", index + 1));
    }
    if available.is_empty() {
        text.push_str("\nAvailable skills: none.\n");
    } else if catalogue == Catalogue::Native {
        text.push('\n');
        text.push_str(NATIVE_CATALOGUE);
    } else {
        text.push_str("\nAvailable skills. Read the file of one when the task needs it:\n");
        for entry in available {
            text.push_str(&format!(
                "- {}: {}\n  File: {}\n",
                quoted(&entry.id),
                entry.description(),
                quoted(&entry.file)
            ));
            if let Some(directory) = &entry.directory {
                text.push_str(&format!("  Directory: {}\n", quoted(directory)));
            }
        }
    }
    if bare_names.is_empty() {
        text.push_str("\nBare names: none. A bare name names no delivered skill.\n");
    } else {
        text.push_str("\nBare names. Each bare name below names one delivered skill:\n");
        for (name, id) in bare_names {
            text.push_str(&format!("- {} names {}.\n", quoted(name), quoted(id)));
        }
    }
    text.push('\n');
    text.push_str(OBLIGATIONS);
    text
}

/// The files that the adapter `claude-code` reads from the directory of the
/// record (docs/specs/skill-discovery.md#claude-code). They name no path of
/// the record, because the record's directory takes its name from them:
///
/// - The system file: the preamble with the native catalogue instruction.
/// - One session plugin for each namespace of an available skill, named by
///   the namespace. Each available skill is one native skill, named by its
///   bare name, so its native name equals its skill identifier. Its file
///   holds only `name`, `description` and a body that names the skill file.
fn claude_files(
    applied: &[Entry],
    available: &[Entry],
    bare_names: &[(String, String)],
) -> Vec<Generated> {
    let quoted = |text: &str| serde_json::to_string(text).expect("a JSON string encodes");
    let system = render(applied, available, bare_names, Catalogue::Native);
    let mut files = vec![(native::CLAUDE_SYSTEM_FILE.to_owned(), system.into_bytes())];
    let mut namespaces: BTreeSet<&str> = BTreeSet::new();
    for entry in available {
        let (namespace, bare) = entry
            .id
            .split_once(':')
            .expect("a skill identifier has a namespace");
        let plugin = format!("{}/{namespace}", native::CLAUDE_PLUGINS_DIR);
        if namespaces.insert(namespace) {
            let manifest = json!({
                "name": namespace,
                "description": format!(
                    "The skills of the namespace {namespace} that Ravel delivered for one session."
                ),
            });
            files.push((
                format!("{plugin}/.claude-plugin/plugin.json"),
                format!("{manifest}\n").into_bytes(),
            ));
        }
        // A JSON string is a YAML 1.2 double-quoted scalar.
        let mut skill = format!(
            "---\nname: {bare}\ndescription: {}\n---\n\nThis native skill stands for the skill {}, \
             which Ravel delivered for this session. Each path below is a JSON string literal.\n\n\
             Read the skill file {} before the work that the skill governs.\n",
            quoted(entry.description()),
            quoted(&entry.id),
            quoted(&entry.file)
        );
        match &entry.directory {
            Some(directory) => skill.push_str(&format!(
                "Read its supporting files relative to its directory {}.\n",
                quoted(directory)
            )),
            None => skill.push_str("The skill is one file, so it has no supporting files.\n"),
        }
        files.push((
            format!("{plugin}/skills/{bare}/SKILL.md"),
            skill.into_bytes(),
        ));
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skills::form::Origin;

    fn entry(id: &str, directory: bool, description: &str, body: &str) -> Entry {
        let file = if directory {
            format!("/t/{id}/SKILL.md")
        } else {
            format!("/t/{id}.md")
        };
        Entry {
            id: id.to_owned(),
            directory: directory.then(|| format!("/t/{id}")),
            file,
            facts: Facts {
                description: Some((description.to_owned(), Origin::Metadata)),
                ..Facts::default()
            },
            body: body.to_owned(),
        }
    }

    #[test]
    fn the_preamble_holds_applied_bodies_then_the_catalogue_then_the_map() {
        let applied = [entry("a:one", true, "One.", "Do one.\n")];
        let available = [entry("b:two", false, "Two \"quoted\".", "unused")];
        let names = [("two".to_owned(), "b:two".to_owned())];
        let text = render(&applied, &available, &names, Catalogue::Whole);
        let order = [
            "Ravel skill delivery",
            "Applied skill 1: \"a:one\"\nFile: \"/t/a:one/SKILL.md\"\nDirectory: \"/t/a:one\"\n",
            "Do one.\n\nEnd of applied skill 1.\n",
            "- \"b:two\": Two \"quoted\".\n  File: \"/t/b:two.md\"\n",
            "- \"two\" names \"b:two\".\n",
            "Obligations:\n1. Follow each applied skill",
        ];
        let mut at = 0;
        for part in order {
            let found = text[at..]
                .find(part)
                .unwrap_or_else(|| panic!("{part:?} in {text}"));
            at += found + part.len();
        }
        assert!(!text.contains("unused"), "an available body stays out");
        assert!(!text.ends_with('\n'));
    }

    #[test]
    fn the_record_names_absolute_hook_paths_and_holds_the_preamble() {
        let mut applied = entry("a:one", true, "One.", "body");
        applied.facts.hooks = vec![
            Hook {
                event: "session-start",
                handler: Handler::Inject("start.md".to_owned()),
            },
            Hook {
                event: "reply",
                handler: Handler::Run {
                    argv: vec!["bin/check".to_owned(), "--quiet".to_owned()],
                    timeout_ms: 5_000,
                },
            },
        ];
        let record = record(&[applied], &[], &[], "PRE");
        assert_eq!(
            record["hooks"],
            json!([
                {"event": "session-start", "skill": "a:one", "inject": "/t/a:one/start.md"},
                {"event": "reply", "skill": "a:one", "run": ["/t/a:one/bin/check", "--quiet"],
                 "timeoutMs": 5000},
            ])
        );
        assert_eq!(record["instructions"], "PRE");
        assert_eq!(record["schemaVersion"], 1);
        assert_eq!(record["applied"][0]["directory"], "/t/a:one");
    }

    #[test]
    fn the_skills_member_of_a_selection_document_is_strict() {
        let parsed = Requested::from_document(
            &json!({"applied": ["a:x"], "available": ["b:*"], "bareNames": ["b"]}),
        )
        .unwrap();
        assert_eq!(parsed.applied, ["a:x"]);
        assert!(!parsed.names_no_skill());
        assert!(
            Requested::from_document(&json!({"applied": [], "available": [], "bareNames": ["b"]}))
                .unwrap()
                .names_no_skill()
        );
        for bad in [
            json!({"applied": [], "available": []}),
            json!({"applied": [1], "available": [], "bareNames": []}),
            json!({"applied": [], "available": [], "bareNames": [], "extra": []}),
        ] {
            assert!(Requested::from_document(&bad).is_err(), "{bad}");
        }
    }
}
