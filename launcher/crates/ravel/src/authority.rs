use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::languages::{self, Engine, Status};
use crate::refusal::{EXIT_REFUSED, Refusal, Stage};
use crate::settings::{SETTINGS_FILE, Settings};

/// The personal configuration directory, relative to HOME. `XDG_CONFIG_HOME`
/// is deliberately not consulted: it would be an environment-selected entry.
pub const PERSONAL_DIRECTORY: &str = ".config/ravel";

/// The most an entry or a module may hold, in either language: 1 MiB.
pub const ENTRY_BYTES: u64 = 1024 * 1024;

#[derive(Debug)]
pub enum Authority {
    Personal,
    /// The `--config` argument exactly as the caller gave it.
    Explicit,
}

/// What a refusal about the read of an admitted entry says.
#[derive(Debug)]
pub struct Admission {
    /// The path as it was selected, which the refusal names.
    shown: String,
    remedy: String,
}

impl Admission {
    /// The refusal for an entry that cannot be read, where `what` completes the
    /// sentence "the selected configuration entry PATH ...".
    pub fn unreadable(&self, what: &str) -> Refusal {
        Refusal::new(
            "config_unreadable",
            Stage::Authority,
            EXIT_REFUSED,
            format!("the selected configuration entry {} {what}", self.shown),
            self.remedy.clone(),
        )
        .source(self.shown.clone())
    }
}

#[derive(Debug)]
pub struct ConfigEntry {
    /// The canonical path; symlinks are resolved, so this is the file whose
    /// directory relative imports start from.
    pub path: String,
    /// The engine of the entry's language, from the language registry.
    pub engine: Engine,
    pub admitted: Admission,
    /// Real skill directories within the trusted tree, nearest first.
    pub project_skills: Vec<PathBuf>,
}

impl ConfigEntry {
    pub fn display(&self) -> String {
        self.path.clone()
    }
}

/// Keep entry and settings failures separate. A launch checks settings and
/// caller inputs first, whereas inspection first reports a wrong language.
pub struct Discovery {
    pub entry: Result<ConfigEntry, Refusal>,
    pub lua_settings: Option<Result<Settings, Refusal>>,
}

pub fn discover(config: Option<&Path>, cwd: &Path, home: Option<&OsStr>) -> Discovery {
    let mut discovery = Discovery {
        entry: resolve(config, cwd, home),
        lua_settings: None,
    };
    let settings = match &discovery.entry {
        Ok(entry) if entry.engine.reads_skill_form => Settings::read_lua(home),
        Err(error) if config.is_none() && error.code == "config_missing" => {
            // A project may supply the only entry. Keep the original settings
            // check for a directory-based configuration.
            match Settings::read_lua(home) {
                Ok(settings) => Ok(settings),
                Err(_) => return discovery,
            }
        }
        _ => return discovery,
    };
    if let Ok(settings) = &settings {
        discovery.entry = with_projects(
            discovery.entry,
            config.is_some(),
            cwd,
            &settings.trusted_project_roots,
        );
    }
    discovery.lua_settings = Some(settings);
    discovery
}

/// Inspect every ancestor, even above a trusted root. An explicit entry
/// still receives project skills, so it needs the same trust check.
fn with_projects(
    mut found: Result<ConfigEntry, Refusal>,
    explicit: bool,
    cwd: &Path,
    roots: &[PathBuf],
) -> Result<ConfigEntry, Refusal> {
    let mut selected = explicit;
    let mut skills = Vec::new();
    for ancestor in cwd.ancestors() {
        let project = ancestor.join(".ravel");
        if !project_item(&project, fs::Metadata::is_dir)? {
            continue;
        }
        if !roots.iter().any(|root| ancestor.starts_with(root)) {
            return Err(Refusal::new(
                "project_untrusted",
                Stage::Authority,
                EXIT_REFUSED,
                format!("untrusted project directory {}", project.display()),
                format!(
                    "review the directory first. Add {ancestor:?} to trustedProjectRoots in \
                     $HOME/{SETTINGS_FILE} only if you trust that entire tree to run commands. \
                     Otherwise run outside that tree"
                ),
            )
            .source(project.to_string_lossy()));
        }
        if !selected {
            let candidate = project.join(languages::primary().default_entry);
            if project_item(&candidate, fs::Metadata::is_file)? {
                found = resolve(Some(&candidate), cwd, None);
                selected = true;
            }
        }
        let source = project.join("skills");
        if project_item(&source, fs::Metadata::is_dir)? {
            skills.push(source);
        }
    }
    let mut entry = found?;
    entry.project_skills = skills;
    Ok(entry)
}

/// Only absence permits fallback. Never follow a project link out of
/// the tree the owner authorised.
fn project_item(path: &Path, expected: fn(&fs::Metadata) -> bool) -> Result<bool, Refusal> {
    let why = match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => format!("cannot be inspected: {error}"),
        Ok(meta) if expected(&meta) && path.to_str().is_some() => return Ok(true),
        Ok(_) => "has the wrong type, is a link or has a non-UTF-8 name".to_owned(),
    };
    Err(Refusal::new(
        "config_unreadable",
        Stage::Authority,
        EXIT_REFUSED,
        format!("the project path {} {why}", path.display()),
        "use real directories for .ravel and skills and a regular file for config.lua",
    )
    .source(path.to_string_lossy()))
}

/// Resolve the selected entry and prove it is a readable regular file
/// (`docs/specs/configuration-evaluation.md`, *Configuration entry and
/// discovery*).
///
/// An explicit `--config` takes the language of its extension. Without one,
/// the default entry of each evaluated language is probed. One that exists is
/// selected even when it is unreadable or a dangling symlink, two refuse as
/// `config_conflict` before either is opened, and a retired default is only
/// inspected when none exists.
pub fn resolve(
    config: Option<&Path>,
    cwd: &Path,
    home: Option<&OsStr>,
) -> Result<ConfigEntry, Refusal> {
    let (candidate, authority) = match config {
        Some(config) => (cwd.join(config), Authority::Explicit),
        None => (personal_default(home)?, Authority::Personal),
    };
    let format = candidate
        .extension()
        .and_then(OsStr::to_str)
        .and_then(languages::by_extension);
    match format.map(|format| format.status) {
        Some(Status::Evaluated(engine)) => admit(&candidate, engine, &authority, cwd),
        Some(Status::Retired { remedy }) => Err(retired_format(&candidate, remedy)),
        None => Err(Refusal::new(
            "config_unreadable",
            Stage::Authority,
            EXIT_REFUSED,
            format!(
                "the selected configuration entry {} has an unsupported extension",
                candidate.display()
            ),
            format!(
                "name a {} file with --config PATH",
                languages::evaluated_extensions()
            ),
        )
        .source(candidate.to_string_lossy())),
    }
}

/// The one default entry that exists in the personal directory. Only NotFound
/// means absent: a permission error must not select a different entry, and
/// `symlink_metadata` keeps a dangling link present.
fn personal_default(home: Option<&OsStr>) -> Result<PathBuf, Refusal> {
    let directory = personal_home(home)?.join(PERSONAL_DIRECTORY);
    let exists = |path: &Path| {
        !fs::symlink_metadata(path).is_err_and(|error| error.kind() == ErrorKind::NotFound)
    };
    let present: Vec<PathBuf> = languages::evaluated()
        .map(|format| directory.join(format.default_entry))
        .filter(|path| exists(path))
        .collect();
    match present.as_slice() {
        [one] => Ok(one.clone()),
        [] => {
            for format in languages::retired() {
                let retired = directory.join(format.default_entry);
                if let (true, Status::Retired { remedy }) = (exists(&retired), format.status) {
                    return Err(retired_format(&retired, remedy));
                }
            }
            let primary = directory.join(languages::primary().default_entry);
            let names: Vec<&str> = languages::evaluated()
                .map(|format| format.default_entry)
                .collect();
            Err(Refusal::new(
                "config_missing",
                Stage::Authority,
                EXIT_REFUSED,
                format!(
                    "no configuration script exists in {}: it holds none of {}",
                    directory.display(),
                    names.join(", ")
                ),
                format!(
                    "write {} using chapter 4 of the book, \"Write a configuration script\", \
                     or name an entry with --config PATH",
                    primary.display()
                ),
            )
            .source(primary.to_string_lossy()))
        }
        many => {
            let shown: Vec<String> = many.iter().map(|path| path.display().to_string()).collect();
            Err(Refusal::new(
                "config_conflict",
                Stage::Authority,
                EXIT_REFUSED,
                format!(
                    "more than one configuration script exists: {}; ravel opens neither, because \
                     no precedence settles which one to evaluate",
                    shown.join(" and ")
                ),
                format!(
                    "remove all but one of {}, or name the entry to evaluate with --config PATH",
                    shown.join(" and ")
                ),
            )
            .source(directory.to_string_lossy()))
        }
    }
}

fn retired_format(path: &Path, remedy: &str) -> Refusal {
    Refusal::new(
        "config_format_retired",
        Stage::Authority,
        EXIT_REFUSED,
        format!("the selected configuration entry {} is TypeScript or JavaScript, which this release no longer evaluates", path.display()),
        remedy,
    ).source(path.to_string_lossy())
}

/// Admit `candidate` as an entry of `engine`: a regular file, which the front
/// reads once later as UTF-8 text of at most [`ENTRY_BYTES`]. A symlink is
/// admitted by its real file.
fn admit(
    candidate: &Path,
    engine: Engine,
    authority: &Authority,
    cwd: &Path,
) -> Result<ConfigEntry, Refusal> {
    let shown = candidate.to_string_lossy().into_owned();
    let remedy = match (authority, engine) {
        (Authority::Personal, engine) => format!(
            "write {shown} {}, or name another entry with --config PATH",
            engine.entry_shape
        ),
        (Authority::Explicit, _) => format!(
            "check the --config path; a relative path resolves against the current directory {}",
            cwd.display()
        ),
    };
    let refuse = |code: &'static str, message: String, remedy: String| {
        Refusal::new(code, Stage::Authority, EXIT_REFUSED, message, remedy).source(shown.clone())
    };
    let unreadable = |what: String| {
        refuse(
            "config_unreadable",
            format!("the selected configuration entry {shown} {what}"),
            remedy.clone(),
        )
    };

    let metadata = fs::metadata(candidate).map_err(|error| {
        if error.kind() == ErrorKind::NotFound {
            refuse(
                "config_missing",
                format!("the selected configuration entry {shown} does not exist"),
                remedy.clone(),
            )
        } else {
            unreadable(format!("cannot be read: {error}"))
        }
    })?;
    if !metadata.is_file() {
        return Err(unreadable("is not a regular file".to_owned()));
    }
    let real = fs::canonicalize(candidate)
        .map_err(|error| unreadable(format!("cannot be resolved: {error}")))?;
    let path = real
        .to_str()
        .ok_or_else(|| {
            unreadable(format!(
                "resolves to {}, which is not valid UTF-8, so no failure could name it exactly",
                real.display()
            ))
        })?
        .to_owned();

    Ok(ConfigEntry {
        path,
        engine,
        admitted: Admission { shown, remedy },
        project_skills: Vec::new(),
    })
}

/// `home`, once it is proven to be the absolute directory the personal
/// defaults are under.
fn personal_home(home: Option<&OsStr>) -> Result<&Path, Refusal> {
    let remedy = "set HOME to your absolute home directory, or name an entry with --config PATH";
    let home = home.filter(|home| !home.is_empty()).ok_or_else(|| {
        Refusal::new(
            "home_unset",
            Stage::Authority,
            EXIT_REFUSED,
            format!(
                "HOME is not set, so the personal configuration directory ~/{PERSONAL_DIRECTORY} has no location"
            ),
            remedy,
        )
        .input("HOME")
    })?;
    let home = Path::new(home);
    // A relative HOME would resolve against the cwd, which is exactly the
    // repository-selected entry this module exists to rule out.
    if !home.is_absolute() {
        return Err(Refusal::new(
            "home_unset",
            Stage::Authority,
            EXIT_REFUSED,
            format!(
                "HOME is the relative path {}, so the personal configuration script would depend on the current directory",
                home.display()
            ),
            remedy,
        )
        .input("HOME"));
    }
    Ok(home)
}
