//! The session home of a `gemini-cli` route
//! (docs/specs/skill-discovery.md#gemini-cli).
//!
//! Gemini CLI loads hooks and extensions only from its home, so each Gemini
//! CLI session with a skill selection runs with `GEMINI_CLI_HOME` set to a
//! private session home. Its `.gemini` directory is an overlay of the
//! owner's: a link to each entry of the owner's `.gemini`, except
//! `extensions`, which is a real directory. That directory holds a link to
//! each extension of the owner and the generated extension `ravel-skills`.
//!
//! The delivery plans the session home, so that a launch and the preview
//! refuse alike. Only a launch creates it, and the launch removes it after
//! the reap. Ravel reads only the names of the owner's entries, and it writes
//! nothing there.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use super::native::GEMINI_EXTENSION;
use super::refuse;
use crate::private_directory::PrivateDirectory;
use crate::refusal::Refusal;

/// The session home that a launch creates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// The `.gemini` directory of the owner, which the overlay links into.
    pub owner: PathBuf,
    /// Each entry of the owner's `.gemini`, except `extensions`, in byte
    /// order.
    pub links: Vec<OsString>,
    /// Each entry of the owner's `.gemini/extensions`, in byte order.
    pub extensions: Vec<OsString>,
    /// Each generated file, relative to the session home, with its bytes.
    pub files: Vec<(&'static str, Vec<u8>)>,
}

/// The `.gemini` directory of the owner: `$GEMINI_CLI_HOME/.gemini` when
/// Ravel's own environment sets that name, else `$HOME/.gemini`. Gemini CLI
/// 0.71.1 reads its state from the same place (`homedir` in its bundle).
pub fn owner_directory(home: &Path) -> PathBuf {
    let base = std::env::var_os(super::native::GEMINI_CLI_HOME)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .map_or_else(
            || home.to_owned(),
            |base| {
                if base.is_absolute() {
                    base
                } else {
                    std::env::current_dir().unwrap_or_default().join(base)
                }
            },
        );
    base.join(".gemini")
}

/// Plan the session home over the owner's `.gemini` at `owner`. An absent
/// `.gemini` gives a session home with the extension `ravel-skills` alone.
/// A `.gemini` or an `extensions` directory that Ravel cannot list, and an
/// entry `ravel-skills` among the owner's extensions, refuse as
/// `skill_delivery_unavailable`.
pub fn plan(owner: &Path, files: Vec<(&'static str, Vec<u8>)>) -> Result<Plan, Refusal> {
    let mut links = names(owner)?;
    let mut extensions = Vec::new();
    if let Some(at) = links.iter().position(|name| name == "extensions") {
        links.remove(at);
        extensions = names(&owner.join("extensions"))?;
    }
    if extensions.iter().any(|name| name == GEMINI_EXTENSION) {
        let path = owner.join("extensions").join(GEMINI_EXTENSION);
        return Err(refuse(
            "skill_delivery_unavailable",
            format!(
                "the extensions of Gemini CLI hold the entry {}, and Ravel generates an extension \
                 of that name for the session",
                path.display()
            ),
            format!(
                "rename or remove {}, then start the session again",
                path.display()
            ),
        )
        .source(path.display().to_string()));
    }
    Ok(Plan {
        owner: owner.to_owned(),
        links,
        extensions,
        files,
    })
}

/// The entry names of the directory `path` in byte order, or none when it
/// does not exist.
fn names(path: &Path) -> Result<Vec<OsString>, Refusal> {
    let unlistable = |error: io::Error| {
        refuse(
            "skill_delivery_unavailable",
            format!(
                "Ravel cannot list {} for the session home of Gemini CLI: {error}",
                path.display()
            ),
            format!(
                "make {} a directory that the owner can list, then start the session again",
                path.display()
            ),
        )
        .source(path.display().to_string())
    };
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(unlistable(error)),
    };
    let mut names = Vec::new();
    for entry in entries {
        names.push(entry.map_err(unlistable)?.file_name());
    }
    names.sort_by(|a, b| a.as_encoded_bytes().cmp(b.as_encoded_bytes()));
    Ok(names)
}

/// Create the session home of `plan` in a new private directory under
/// `parent`. The directory removes itself when it drops.
pub fn create(plan: &Plan, parent: &Path) -> io::Result<PrivateDirectory> {
    let temporary = tempfile::Builder::new()
        .prefix("ravel-gemini-home-")
        .tempdir_in(parent)?;
    let mut home = PrivateDirectory::new(temporary, "gemini-home");
    home.record_identity()?;
    fill(plan, home.path())?;
    Ok(home)
}

fn fill(plan: &Plan, root: &Path) -> io::Result<()> {
    let gemini = root.join(".gemini");
    fs::create_dir(&gemini)?;
    for name in &plan.links {
        symlink(plan.owner.join(name), gemini.join(name))?;
    }
    let extensions = gemini.join("extensions");
    fs::create_dir(&extensions)?;
    for name in &plan.extensions {
        symlink(
            plan.owner.join("extensions").join(name),
            extensions.join(name),
        )?;
    }
    for (relative, bytes) in &plan.files {
        let path = root.join(relative);
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        fs::write(path, bytes)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skills::native::{GEMINI_CONTEXT_FILE, GEMINI_HOOKS_FILE};

    fn files() -> Vec<(&'static str, Vec<u8>)> {
        vec![
            (GEMINI_CONTEXT_FILE, b"PREAMBLE".to_vec()),
            (GEMINI_HOOKS_FILE, b"{}".to_vec()),
        ]
    }

    #[test]
    fn the_session_home_links_each_entry_of_the_owner_and_adds_the_extension() {
        let scratch = tempfile::tempdir().unwrap();
        let owner = scratch.path().join("home/.gemini");
        fs::create_dir_all(owner.join("extensions/theirs")).unwrap();
        fs::create_dir_all(owner.join("tmp")).unwrap();
        fs::write(owner.join("settings.json"), "{\"a\":1}").unwrap();
        fs::write(owner.join("extensions/extension-enablement.json"), "{}").unwrap();
        let plan = plan(&owner, files()).unwrap();
        assert_eq!(plan.links, ["settings.json", "tmp"]);
        assert_eq!(plan.extensions, ["extension-enablement.json", "theirs"]);

        let parent = scratch.path().join("parent");
        fs::create_dir(&parent).unwrap();
        let mut home = create(&plan, &parent).unwrap();
        let root = home.path().to_owned();
        let gemini = root.join(".gemini");
        assert_eq!(
            fs::read_link(gemini.join("settings.json")).unwrap(),
            owner.join("settings.json")
        );
        assert_eq!(
            fs::read_to_string(gemini.join("settings.json")).unwrap(),
            "{\"a\":1}"
        );
        assert!(
            !fs::symlink_metadata(gemini.join("extensions"))
                .unwrap()
                .is_symlink()
        );
        assert_eq!(
            fs::read_link(gemini.join("extensions/theirs")).unwrap(),
            owner.join("extensions/theirs")
        );
        assert_eq!(
            fs::read(root.join(GEMINI_CONTEXT_FILE)).unwrap(),
            b"PREAMBLE"
        );

        // The removal takes the links, never what they name.
        home.cleanup().unwrap();
        assert!(!root.exists());
        assert!(owner.join("settings.json").exists());
        assert!(owner.join("extensions/theirs").is_dir());
        assert!(owner.join("tmp").is_dir());
    }

    #[test]
    fn an_absent_directory_gives_the_extension_alone_and_a_conflict_refuses() {
        let scratch = tempfile::tempdir().unwrap();
        let absent = plan(&scratch.path().join("none/.gemini"), files()).unwrap();
        assert!(absent.links.is_empty() && absent.extensions.is_empty());

        let owner = scratch.path().join(".gemini");
        fs::create_dir_all(owner.join("extensions/ravel-skills")).unwrap();
        let refusal = plan(&owner, files()).unwrap_err();
        assert_eq!(refusal.code, "skill_delivery_unavailable");
        assert!(
            refusal.message.contains("ravel-skills"),
            "{}",
            refusal.message
        );

        // A file in place of a directory cannot be listed.
        let file = scratch.path().join("file/.gemini");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "").unwrap();
        assert_eq!(
            plan(&file, files()).unwrap_err().code,
            "skill_delivery_unavailable"
        );
    }
}
