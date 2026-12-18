//! The skills of a Lua configuration: the namespaces of each source and
//! each skill of each namespace, read in place
//! (docs/specs/skill-discovery.md, "The skill form" and "Namespaces and
//! sources").
//!
//! The catalog captures nothing and writes no cache object. Static inspection
//! shows it whole. A launch checks its skill selection against it, and it
//! captures only the sources of the namespaces that the selection names.
//!
//! Every read stays inside the boundary of its source. A link counts only
//! when its whole chain stays inside, by the rules of capture
//! (`snapshot::follow`). The owner skill directory follows no link at its top
//! two levels, so no read reaches the rest of `~/.config/ravel`
//! (docs/specs/skill-discovery.md#protection-of-the-configuration-directory).

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::io::{ErrorKind, Read as _};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use super::form::{self, Facts, Need, Shape};
use super::settings::{ID_GRAMMAR, LuaSkillSettings, SkillSettings, source_id};
use super::snapshot::{self, Chain};
use super::watch::Watch;
use super::{Place as SourcePlace, Protected, Source, installed, origin, refuse};
use crate::authority::ConfigEntry;
use crate::refusal::Refusal;

/// The owner skill directory, relative to HOME.
pub const OWNER_DIRECTORY: &str = ".config/ravel/skills";

/// The most bytes of one skill file that Ravel reads in place: the bound of
/// one regular supporting resource.
const SKILL_FILE_BYTES: u64 = 16 * 1024 * 1024;

/// The place that gives a namespace.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// A directory of the owner skill directory.
    Owner,
    /// An entry of the default skill directory.
    Installed,
    /// The record at this index of `skills.sources`.
    Configured(usize),
    /// Rank among directories with project skills, nearest first.
    Project(usize),
}

impl Place {
    /// The kind of place, as the JSON names it.
    pub fn kind(&self) -> &'static str {
        match self {
            Place::Owner => "owner",
            Place::Installed => "installed",
            Place::Configured(_) => "configured",
            Place::Project(_) => "project",
        }
    }

    /// The place, as a report names it.
    pub fn describe(&self) -> String {
        match self {
            Place::Owner => "the owner skill directory".to_owned(),
            Place::Installed => "the default skill directory".to_owned(),
            Place::Project(_) => "the project skill directory".to_owned(),
            Place::Configured(index) => format!("the configured source skills.sources[{index}]"),
        }
    }
}

/// One namespace and the source that gives it.
#[derive(Debug)]
pub struct Namespace {
    pub name: String,
    pub place: Place,
    /// The path of the source as Ravel lists it: the owner directory, the
    /// entry of the default skill directory or the configured path.
    pub path: String,
    /// The roots, relative to the source. The owner directory is its own
    /// root, `.`.
    pub roots: Vec<String>,
    /// The canonical source boundary, once Ravel reached it.
    pub origin: Option<String>,
    /// Why a session that names this namespace refuses, apart from a
    /// conflict.
    pub refusal: Option<Refusal>,
}

/// An entry that is not a skill or not a namespace.
#[derive(Debug)]
pub struct Unrecognised {
    pub path: String,
    /// Why the entry gives nothing, as a sentence that follows its path.
    pub what: String,
    /// The code with which a session that names what the owner meant
    /// refuses.
    pub code: &'static str,
}

/// One skill entry and what its file says.
#[derive(Debug)]
pub struct Skill {
    pub identifier: String,
    pub namespace: String,
    pub bare: String,
    /// The skill file at its path in the source, as Ravel lists it.
    pub file: String,
    /// The skill file relative to the source boundary, through the real path
    /// of its root. A capture keeps this path in its snapshot tree.
    pub relative: String,
    pub shape: Shape,
    pub facts: Facts,
}

impl Skill {
    pub fn valid(&self) -> bool {
        self.facts.problems.is_empty()
    }
}

/// The namespaces and the skills of one listing.
#[derive(Debug, Default)]
pub struct Catalog {
    /// In byte order of their names, then in the order of their places.
    pub namespaces: Vec<Namespace>,
    /// In byte order of their identifiers. A namespace with a conflict or a
    /// refusal gives no skill.
    pub skills: Vec<Skill>,
    /// In the order of the listing.
    pub unrecognised: Vec<Unrecognised>,
}

impl Catalog {
    /// The places of `name` when two or more give it.
    pub fn conflict(&self, name: &str) -> Vec<&Namespace> {
        let places: Vec<&Namespace> = self
            .namespaces
            .iter()
            .filter(|namespace| namespace.name == name)
            .collect();
        if places.len() > 1 { places } else { Vec::new() }
    }
}

/// List the namespaces of `settings` under `home` and read their skills.
pub fn list(home: &Path, settings: &LuaSkillSettings, entry: &ConfigEntry) -> Catalog {
    list_watched(home, settings, entry, &watch(settings))
}

/// The watch of one resolution under `settings`, with its deadline from now.
pub fn watch(settings: &LuaSkillSettings) -> Watch {
    Watch::start(&SkillSettings {
        resolution_timeout_ms: settings.resolution_timeout_ms,
        resolution_timeout_set: settings.resolution_timeout_set,
        ..SkillSettings::default()
    })
}

/// List as [`list`] does, under the deadline of `watch`.
pub fn list_watched(
    home: &Path,
    settings: &LuaSkillSettings,
    entry: &ConfigEntry,
    watch: &Watch,
) -> Catalog {
    let mut catalog = Catalog::default();
    owner_namespaces(home, &mut catalog);
    if settings.defaults {
        installed_namespaces(watch, &mut catalog);
    }
    for (index, source) in settings.sources.iter().enumerate() {
        catalog.namespaces.push(Namespace {
            name: source.id.clone(),
            place: Place::Configured(index),
            path: source.path.clone(),
            roots: source.roots.clone(),
            origin: None,
            refusal: None,
        });
    }
    for (rank, path) in entry.project_skills.iter().enumerate() {
        catalog.namespaces.push(Namespace {
            name: format!("project-{}", rank + 1),
            place: Place::Project(rank),
            path: path.to_string_lossy().into_owned(),
            roots: vec![".".into()],
            origin: None,
            refusal: None,
        });
    }
    catalog
        .namespaces
        .sort_by(|a, b| (a.name.as_bytes(), &a.place).cmp(&(b.name.as_bytes(), &b.place)));

    let config_dir = Path::new(&entry.path)
        .parent()
        .expect("a canonical entry has a parent");
    let protected = Protected::new(home, &[config_dir]);
    // The sibling skills directory is the sole project source allowed
    // inside the selected configuration directory.
    let project_protected = std::cell::LazyCell::new(|| Protected::new(home, &[]));
    let owner_protected = Protected::owner(home);
    let mut skills = Vec::new();
    for index in 0..catalog.namespaces.len() {
        let conflicted = !catalog.conflict(&catalog.namespaces[index].name).is_empty();
        let namespace = &mut catalog.namespaces[index];
        if namespace.refusal.is_some() {
            continue;
        }
        let reached = match namespace.place {
            Place::Owner => owner_origin(namespace, &owner_protected),
            Place::Project(_) if Path::new(&namespace.path).parent() == Some(config_dir) => {
                source_origin(namespace, &project_protected)
            }
            _ => source_origin(namespace, &protected),
        };
        let boundary = match reached {
            Ok(boundary) => boundary,
            Err(refusal) => {
                namespace.refusal = Some(refusal);
                continue;
            }
        };
        namespace.origin = Some(boundary.to_string_lossy().into_owned());
        // No place wins a conflict, so neither place gives a skill.
        if conflicted {
            continue;
        }
        match read_namespace(namespace, &boundary, &mut catalog.unrecognised) {
            Ok(read) => skills.extend(read),
            Err(refusal) => namespace.refusal = Some(refusal),
        }
    }
    skills.sort_by(|a: &Skill, b: &Skill| a.identifier.as_bytes().cmp(b.identifier.as_bytes()));
    catalog.skills = skills;
    catalog
}

/// The namespaces of the owner skill directory. Only a real directory with a
/// name of the source-ID grammar is one. Ravel follows no link at this level
/// or at the level of `skills` itself.
fn owner_namespaces(home: &Path, catalog: &mut Catalog) {
    let directory = home.join(OWNER_DIRECTORY);
    let shown = directory.to_string_lossy().into_owned();
    let mut unrecognised = |path: String, what: String| {
        catalog.unrecognised.push(Unrecognised {
            path,
            what,
            code: "skill_not_found",
        });
    };
    match fs::symlink_metadata(&directory) {
        Err(error) if error.kind() == ErrorKind::NotFound => return,
        Err(error) => return unrecognised(shown, format!("cannot be examined: {error}")),
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return unrecognised(
                shown,
                "is a link, and Ravel does not follow it, so the owner skill directory gives no \
                 namespace; make skills a real directory, or name the linked directory as a \
                 configured source in the settings"
                    .to_owned(),
            );
        }
        Ok(metadata) if !metadata.is_dir() => {
            return unrecognised(
                shown,
                "is not a directory, so the owner skill directory gives no namespace".to_owned(),
            );
        }
        Ok(_) => {}
    }
    let names = match sorted_names(&directory) {
        Ok(names) => names,
        Err(error) => return unrecognised(shown, format!("cannot be listed: {error}")),
    };
    for name in names {
        let path = directory.join(&name);
        let shown = path.to_string_lossy().into_owned();
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) => {
                unrecognised(shown, format!("cannot be examined: {error}"));
                continue;
            }
        };
        let what = if metadata.file_type().is_symlink() {
            "is a link, and Ravel follows no link in the owner skill directory; name a linked \
             checkout as a configured source in the settings"
                .to_owned()
        } else if !metadata.is_dir() {
            "is not a directory, so it is not a namespace".to_owned()
        } else {
            match name.to_str().filter(|name| source_id(name)) {
                Some(id) => {
                    catalog.namespaces.push(Namespace {
                        name: id.to_owned(),
                        place: Place::Owner,
                        path: shown,
                        roots: vec![".".to_owned()],
                        origin: None,
                        refusal: None,
                    });
                    continue;
                }
                None => format!(
                    "has a name outside the source-ID grammar, so it is not a namespace: it is \
                     {ID_GRAMMAR}"
                ),
            }
        };
        unrecognised(shown, what);
    }
}

/// The namespaces of the default skill directory. An entry that the entry
/// table refuses refuses only a session that names it, so its namespace
/// keeps that refusal.
fn installed_namespaces(watch: &Watch, catalog: &mut Catalog) {
    let place_refused = |catalog: &mut Catalog, refusal: Refusal| {
        catalog.unrecognised.push(Unrecognised {
            path: refusal
                .source
                .clone()
                .unwrap_or_else(|| installed::RECORD.to_owned()),
            what: refusal.message.clone(),
            code: refusal.code,
        });
    };
    let directory = match installed::directory() {
        Ok(Some(directory)) => directory,
        Ok(None) => return,
        Err(refusal) => return place_refused(catalog, refusal),
    };
    let entries = match installed::listed(&directory, watch) {
        Ok(entries) => entries,
        Err(refusal) => return place_refused(catalog, refusal),
    };
    for listed in entries {
        match listed.source {
            Ok(entry) => catalog.namespaces.push(Namespace {
                name: entry.id,
                place: Place::Installed,
                path: entry.path,
                roots: entry.roots,
                origin: None,
                refusal: None,
            }),
            Err(refusal) if source_id(&listed.name) => catalog.namespaces.push(Namespace {
                name: listed.name,
                place: Place::Installed,
                path: listed.path,
                roots: Vec::new(),
                origin: None,
                refusal: Some(refusal),
            }),
            Err(refusal) => catalog.unrecognised.push(Unrecognised {
                path: listed.path,
                what: refusal.message.clone(),
                code: refusal.code,
            }),
        }
    }
}

/// The canonical boundary of an owner namespace. The namespace lies inside
/// the configuration directory by design, so only the cache and a result
/// channel are protected here.
fn owner_origin(namespace: &Namespace, protected: &Protected) -> Result<PathBuf, Refusal> {
    let path = Path::new(&namespace.path);
    let canonical = path.canonicalize().map_err(|error| {
        refuse(
            "skill_source_missing",
            format!(
                "the owner namespace {:?} at {} cannot be reached: {error}",
                namespace.name, namespace.path
            ),
            "restore the namespace directory in the owner skill directory",
        )
        .source(namespace.path.clone())
    })?;
    if let Some(overlap) = protected.overlap(&canonical) {
        return Err(refuse(
            "skill_access_unavailable",
            format!(
                "the owner namespace {:?} at {} overlaps the protected path {}",
                namespace.name,
                canonical.display(),
                overlap.display()
            ),
            "keep the skill cache and the inherited RAVEL_EXIT_FILE channel out of the owner \
             skill directory",
        )
        .source(canonical.display().to_string()));
    }
    Ok(canonical)
}

/// The canonical boundary of an installed or configured source, with the
/// checks of capture: it exists, it is a directory, it overlaps no protected
/// path and its path is UTF-8.
fn source_origin(namespace: &Namespace, protected: &Protected) -> Result<PathBuf, Refusal> {
    let place = match namespace.place {
        Place::Configured(index) => SourcePlace::Setting(index),
        Place::Project(_) | Place::Owner | Place::Installed => {
            SourcePlace::Entry(namespace.path.clone())
        }
    };
    let source = Source {
        id: namespace.name.clone(),
        path: namespace.path.clone(),
        roots: namespace.roots.clone(),
        place,
    };
    let boundary = origin(&source, protected)?.canonical;
    // A configuration can run a harness between discovery and listing.
    // A replaced project directory must not redirect a snapshot elsewhere.
    if matches!(namespace.place, Place::Project(_)) && boundary != Path::new(&namespace.path) {
        return Err(refuse(
            "skill_access_unavailable",
            format!(
                "the project skill directory {} now resolves to {}",
                namespace.path,
                boundary.display()
            ),
            "restore the real directory and retry",
        )
        .source(namespace.path.clone()));
    }
    Ok(boundary)
}

/// A candidate entry of a root: its bare name, its shape, the path of its
/// skill file relative to the boundary and as Ravel lists it.
struct Candidate {
    bare: String,
    shape: Shape,
    relative: String,
    shown: String,
}

/// Read every skill of `namespace`, whose boundary is `boundary`. A root that
/// is missing or leaves the source refuses the whole namespace.
fn read_namespace(
    namespace: &Namespace,
    boundary: &Path,
    unrecognised: &mut Vec<Unrecognised>,
) -> Result<Vec<Skill>, Refusal> {
    let mut candidates: Vec<Candidate> = Vec::new();
    for (index, root) in namespace.roots.iter().enumerate() {
        let shown_root = joined(&namespace.path, root);
        let at = match namespace.place {
            Place::Configured(source) => Some(format!("skills.sources[{source}].roots[{index}]")),
            _ => None,
        };
        let located = |refusal: Refusal| match &at {
            Some(at) => refusal.location(at.clone()),
            None => refusal,
        };
        let real = match reach(boundary, root) {
            Ok(real) if boundary.join(&real).is_dir() => real,
            Ok(_) | Err(Reach::Missing) => {
                return Err(located(
                    refuse(
                        "skill_source_missing",
                        format!(
                            "the root {root:?} of the namespace {:?} is not a directory at {shown_root}",
                            namespace.name
                        ),
                        "restore the root directory in the source, or change the settings \
                         deliberately",
                    )
                    .source(shown_root.clone()),
                ));
            }
            Err(Reach::Refused(why)) => {
                return Err(located(
                    refuse(
                        "skill_resource_invalid",
                        format!(
                            "the root {root:?} of the namespace {:?} at {shown_root} {why}",
                            namespace.name
                        ),
                        "repair the link in the source; a link counts only when its whole chain \
                         stays inside the source",
                    )
                    .source(shown_root.clone()),
                ));
            }
        };
        let names = sorted_names(&boundary.join(&real)).map_err(|error| {
            located(
                refuse(
                    "skill_source_missing",
                    format!("the root {shown_root} cannot be listed: {error}"),
                    "make the root a readable directory",
                )
                .source(shown_root.clone()),
            )
        })?;
        for name in names {
            let shown = joined(&shown_root, &name.to_string_lossy());
            let relative = joined(&real, &name.to_string_lossy());
            match entry(boundary, &relative, &name) {
                Ok((bare, shape)) => {
                    let file = match shape {
                        Shape::File => relative,
                        Shape::Directory => joined(&relative, "SKILL.md"),
                    };
                    let shown = match shape {
                        Shape::File => shown,
                        Shape::Directory => joined(&shown, "SKILL.md"),
                    };
                    candidates.push(Candidate {
                        bare,
                        shape,
                        relative: file,
                        shown,
                    });
                }
                Err((what, code)) => unrecognised.push(Unrecognised {
                    path: shown,
                    what,
                    code,
                }),
            }
        }
    }

    let mut by_bare: BTreeMap<&str, Vec<&Candidate>> = BTreeMap::new();
    for candidate in &candidates {
        by_bare.entry(&candidate.bare).or_default().push(candidate);
    }
    let mut skills = Vec::with_capacity(candidates.len());
    for candidate in &candidates {
        let identifier = format!("{}:{}", namespace.name, candidate.bare);
        let others: Vec<&str> = by_bare[candidate.bare.as_str()]
            .iter()
            .filter(|other| other.shown != candidate.shown)
            .map(|other| other.shown.as_str())
            .collect();
        let facts = if others.is_empty() {
            read_skill(boundary, candidate)
        } else {
            Facts {
                problems: vec![format!(
                    "shares its identifier {identifier} with {}, so neither entry gives it",
                    others.join(" and ")
                )],
                ..Facts::default()
            }
        };
        skills.push(Skill {
            identifier,
            namespace: namespace.name.clone(),
            bare: candidate.bare.clone(),
            file: candidate.shown.clone(),
            relative: candidate.relative.clone(),
            shape: candidate.shape,
            facts,
        });
    }
    Ok(skills)
}

/// Classify the entry `name` at `relative` below `boundary`: a skill with its
/// bare name and shape, or why it is not a skill and the code with which a
/// selection of what the owner meant refuses.
fn entry(
    boundary: &Path,
    relative: &str,
    name: &OsStr,
) -> Result<(String, Shape), (String, &'static str)> {
    let not_found = |what: String| (what, "skill_not_found");
    let real = match reach(boundary, relative) {
        Ok(real) => real,
        Err(Reach::Missing) => return Err(not_found("disappeared during the listing".to_owned())),
        Err(Reach::Refused(why)) => {
            return Err((format!("is a link that {why}"), "skill_resource_invalid"));
        }
    };
    let metadata = fs::metadata(boundary.join(&real))
        .map_err(|error| not_found(format!("cannot be examined: {error}")))?;
    let name = name.to_str();
    if metadata.is_file() {
        let Some(bare) = name.and_then(|name| name.strip_suffix(".md")) else {
            return Err(not_found(
                "is neither a file NAME.md nor a directory with SKILL.md, so it is not a skill"
                    .to_owned(),
            ));
        };
        if !source_id(bare) {
            return Err(not_found(format!(
                "has a name outside the skill name grammar, so it is not a skill: NAME is \
                 {ID_GRAMMAR}"
            )));
        }
        return Ok((bare.to_owned(), Shape::File));
    }
    if !metadata.is_dir() {
        return Err(not_found(
            "is neither a regular file nor a directory, so it is not a skill".to_owned(),
        ));
    }
    let Some(bare) = name.filter(|name| source_id(name)) else {
        return Err(not_found(format!(
            "has a name outside the skill name grammar, so it is not a skill: NAME is \
             {ID_GRAMMAR}"
        )));
    };
    match reach(boundary, &joined(&real, "SKILL.md")) {
        Ok(file) if boundary.join(&file).is_file() => Ok((bare.to_owned(), Shape::Directory)),
        Ok(_) | Err(Reach::Missing) => Err(not_found(
            "is a directory without a regular file SKILL.md, so it is not a skill".to_owned(),
        )),
        Err(Reach::Refused(why)) => Err((
            format!("holds SKILL.md as a link that {why}"),
            "skill_resource_invalid",
        )),
    }
}

/// Read the skill file of `skill` again below `boundary`, such as the tree of
/// its snapshot, and check its form there. The text is returned with the
/// facts, so a delivery uses the bytes that it checked.
pub fn read_again(boundary: &Path, skill: &Skill) -> (Facts, Option<String>) {
    let candidate = Candidate {
        bare: skill.bare.clone(),
        shape: skill.shape,
        relative: skill.relative.clone(),
        shown: skill.file.clone(),
    };
    read_skill_text(boundary, &candidate)
}

/// Read the skill file of `candidate` and check its form.
fn read_skill(boundary: &Path, candidate: &Candidate) -> Facts {
    read_skill_text(boundary, candidate).0
}

/// Read the skill file of `candidate`, check its form and keep its text.
fn read_skill_text(boundary: &Path, candidate: &Candidate) -> (Facts, Option<String>) {
    let problem = |what: String| Facts {
        problems: vec![what],
        ..Facts::default()
    };
    let real = match reach(boundary, &candidate.relative) {
        Ok(real) => boundary.join(real),
        Err(Reach::Missing) => {
            return (problem("disappeared during the listing".to_owned()), None);
        }
        Err(Reach::Refused(why)) => {
            return (
                problem(format!("is reached through a link that {why}")),
                None,
            );
        }
    };
    let bytes = match read_bounded(&real, SKILL_FILE_BYTES) {
        Ok(bytes) => bytes,
        Err(what) => return (problem(what), None),
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return (problem("is not UTF-8 text".to_owned()), None);
    };
    let directory = match candidate.shape {
        Shape::File => None,
        Shape::Directory => candidate
            .relative
            .strip_suffix("/SKILL.md")
            .map(str::to_owned),
    };
    let check = |path: &str, need: Need| -> Result<(), String> {
        let Some(directory) = &directory else {
            return Err("cannot exist, because a file skill has no resources".to_owned());
        };
        let real = match reach(boundary, &joined(directory, path)) {
            Ok(real) => boundary.join(real),
            Err(Reach::Missing) => return Err("does not exist".to_owned()),
            Err(Reach::Refused(why)) => {
                return Err(format!("is reached through a link that {why}"));
            }
        };
        let metadata =
            fs::metadata(&real).map_err(|error| format!("cannot be examined: {error}"))?;
        if !metadata.is_file() {
            return Err("is not a regular file".to_owned());
        }
        match need {
            Need::Program if metadata.permissions().mode() & 0o111 == 0 => {
                Err("has no executable bit".to_owned())
            }
            Need::Program => Ok(()),
            Need::Inject => {
                let bytes = read_bounded(&real, (form::INJECT_CHARS * 4) as u64)?;
                let text = String::from_utf8(bytes).map_err(|_| "is not UTF-8 text".to_owned())?;
                let chars = text.chars().count();
                if chars > form::INJECT_CHARS {
                    return Err(format!(
                        "holds {chars} characters, more than the bound of {}",
                        form::INJECT_CHARS
                    ));
                }
                Ok(())
            }
        }
    };
    let facts = form::read(&text, &candidate.bare, candidate.shape, &check);
    (facts, Some(text))
}

/// Read at most `bound` bytes of the regular file `path`. A larger file is a
/// problem, not a truncation.
fn read_bounded(path: &Path, bound: u64) -> Result<Vec<u8>, String> {
    let file = fs::File::open(path).map_err(|error| format!("cannot be read: {error}"))?;
    let mut bytes = Vec::new();
    file.take(bound + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("cannot be read: {error}"))?;
    if bytes.len() as u64 > bound {
        return Err(format!("holds more than the bound of {bound} bytes"));
    }
    Ok(bytes)
}

/// Why a path inside a source reaches nothing.
enum Reach {
    Missing,
    /// A rule of the source boundary, as a clause after "a link that".
    Refused(String),
}

/// The real path that `relative` reaches inside `boundary`, relative to it.
/// Each link on the way must be relative and stay inside, with no cycle.
fn reach(boundary: &Path, relative: &str) -> Result<String, Reach> {
    let text = |origin: &Path, target: &OsStr| -> Result<String, Refusal> {
        match target.to_str() {
            Some(text) if text.starts_with('/') => Err(refuse(
                "skill_resource_invalid",
                format!("is absolute ({text:?})"),
                "",
            )),
            Some(text) if !text.is_empty() && !text.chars().any(char::is_control) => {
                Ok(text.to_owned())
            }
            _ => Err(refuse(
                "skill_resource_invalid",
                format!(
                    "has a target that is empty, not exact UTF-8 or holds a control character, \
                     at {}",
                    origin.display()
                ),
                "",
            )),
        }
    };
    // An entry that does not exist is missing. An entry that exists, as a
    // link whose chain breaks, is a link problem.
    if fs::symlink_metadata(boundary.join(relative)).is_err() {
        return Err(Reach::Missing);
    }
    snapshot::follow(boundary, "", relative, &text).map_err(|chain| match chain {
        Chain::Refused(why) => Reach::Refused(why.to_owned()),
        Chain::Unreadable(path, error) => {
            Reach::Refused(format!("cannot be read at {}: {error}", path.display()))
        }
        Chain::Invalid(refusal) => Reach::Refused(refusal.message.clone()),
    })
}

/// The entry names of `directory` that do not start with `.`, in byte order.
fn sorted_names(directory: &Path) -> std::io::Result<Vec<std::ffi::OsString>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(directory)? {
        let name = entry?.file_name();
        if !name.as_bytes().starts_with(b".") {
            names.push(name);
        }
    }
    names.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    Ok(names)
}

fn joined(base: &str, relative: &str) -> String {
    match (base, relative) {
        (_, ".") => base.to_owned(),
        ("", _) => relative.to_owned(),
        _ => format!("{base}/{relative}"),
    }
}
