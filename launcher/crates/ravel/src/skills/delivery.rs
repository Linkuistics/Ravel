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
//! Every route receives the skills through the prompt in this release: the
//! whole preamble, then the caller block. The adapters of the supported
//! harnesses add their native channels later, and no route carries a hook
//! handler yet.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Instant;

use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::bounds::{self, Actual, Limits, Subject};
use super::cache::Cache;
use super::catalog::{self, Catalog, Namespace, Skill};
use super::form::{Facts, Handler, Hook, Shape};
use super::launch::{random_nonce, wrap_with};
use super::settings::LuaSkillSettings;
use super::snapshot::{self, Budget};
use super::watch::Watch;
use super::{Captured, capture_namespace, metadata, publish_record, record_path, refuse};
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

/// A gap of a delivery: its code in the routing notice, what is missing, and
/// the explicit alternative (docs/specs/skill-discovery.md#gaps-of-each-harness).
#[derive(Clone, Copy, Debug)]
pub struct Gap {
    pub code: &'static str,
    pub gap: &'static str,
    pub alternative: &'static str,
}

/// The gaps of the prompt delivery, which apply to every route in this
/// release. Each adapter adds the gaps of its own channels when it lands.
pub const PROMPT_GAPS: [Gap; 3] = [
    Gap {
        code: "prompt_compaction",
        gap: "compaction can remove the preamble",
        alternative: "the agent reads the delivery record again from RAVEL_SKILL_DELIVERY; a \
                      command route can also place ravel.preamble in a system-level option of \
                      the harness",
    },
    Gap {
        code: "prompt_delegates",
        gap: "a delegate receives nothing from the prompt",
        alternative: "the preamble obliges the agent to give each delegate the path of the \
                      delivery record",
    },
    Gap {
        code: "native_skill_shadowing",
        gap: "a native skill with the same bare name stays visible",
        alternative: "the bare-name map names the delivered skill; remove the native copy to \
                      avoid the choice",
    },
];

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
    /// The whole preamble, the label line and the caller block.
    pub prompt: String,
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
            "channel": "prompt",
            "hooks": [],
            "limitations": PROMPT_GAPS.iter().map(|gap| gap.code).collect::<Vec<_>>(),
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

    let preamble = render(&applied, &available, &selection.bare_names);
    bounded(PREAMBLE, PREAMBLE_BYTES, preamble.len(), "the preamble")?;
    let record = record(&applied, &available, &selection.bare_names, &preamble);
    let bytes = serde_json::to_vec(&record).expect("a JSON value encodes");
    bounded(RECORD, RECORD_BYTES, bytes.len(), "the delivery record")?;
    let prompt = wrap_with(&preamble, original, &mut random_nonce, PROMPT_REMEDY)?;
    let digest = snapshot::hex(&Sha256::digest(&bytes));
    watch.enter("the publication of the delivery record", None);
    watch.check()?;
    let expected = record_path(&cache, RECORD_FILE, &digest)?;
    let published = publish_record(&cache, RECORD_FILE, &bytes, &digest, watch)?;
    debug_assert_eq!(published, expected);
    Ok(Some(SkillDelivery {
        record_path: published,
        preamble,
        prompt,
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
/// route carries no handler. In this release every route delivers through
/// the prompt, so no route carries a handler yet
/// (docs/specs/skill-discovery.md#hooks-on-each-harness).
fn check_hooks(identifier: &str, facts: &Facts, route: Route<'_>) -> Result<(), Refusal> {
    let Some(hook) = facts.hooks.first() else {
        return Ok(());
    };
    let handler = handler_text(hook);
    let (carrier, remedy) = match route {
        Route::Command => (
            "a command route carries no handler".to_owned(),
            "route the kind to a harness route whose adapter carries the handler, as full skill \
             support states; no adapter of this Ravel release carries a handler yet, so until \
             one does, leave the skill out of applied. Ravel never drops a handler",
        ),
        Route::Computed => (
            "the route comes from a function, and no route of this Ravel release carries a \
             handler"
                .to_owned(),
            "route the kind to a harness route whose adapter carries the handler, as full skill \
             support states; no adapter of this Ravel release carries a handler yet, so until \
             one does, leave the skill out of applied. Ravel never drops a handler",
        ),
        Route::Harness { entry, adapter } => (
            format!(
                "the harness entry {entry:?} has the adapter {adapter}, which in this Ravel \
                 release delivers skills through the prompt and carries no handler"
            ),
            "route the kind to a harness route whose adapter carries the handler, as full skill \
             support states; no adapter of this Ravel release carries a handler yet, so until \
             one does, leave the skill out of applied. Ravel never drops a handler",
        ),
    };
    Err(refuse(
        "skill_hook_unsupported",
        format!(
            "the applied skill {identifier} declares the handler {handler} on the event {}, and \
             {carrier}",
            hook.event
        ),
        remedy,
    )
    .location(format!("hooks.{}", hook.event)))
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

/// The whole preamble, without a final newline. Each path and identifier is
/// a JSON string literal, so it cannot become prompt structure. The text
/// holds no path of the record, because the record holds this text.
fn render(applied: &[Entry], available: &[Entry], bare_names: &[(String, String)]) -> String {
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
        let text = render(&applied, &available, &names);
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
