//! The default skill directory at the public `ravel skills resolve` seam. A
//! copied executable sits in a Homebrew-shaped keg with an installation
//! record. The record names a fixture directory of real directories.
//! docs/specs/skill-discovery.md, "Default skill directory" and "Bounds".
//!
//! The rows "Default skill directory" and "Disabled delivery" of "Test seams
//! and acceptance" launch a session that receives the search directories.
//! They belong to the module of the language that delivers those directories.
//!
//! The development build in `target` has no record, so the other suites see
//! no default skill directory.

mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::Command;

use serde_json::{Value, json};
use support::{Run, Sandbox, run, text, write};

const RECORD: &str = "share/ravel/installation.json";

/// A sandbox with a Homebrew-shaped installation of the development build.
///
/// - `cellar/ravel/2.0.0/bin/ravel` is a copy, and its keg holds the record.
/// - `prefix/bin/ravel` is a relative link to that copy, as `brew link`
///   makes it.
/// - The record names `prefix/share/ravel/skills`, the default skill
///   directory. The Cellar lies outside the prefix, as it does when Homebrew
///   puts it inside its repository.
struct Fixture {
    sandbox: Sandbox,
    keg: PathBuf,
    linked: PathBuf,
    directory: PathBuf,
}

impl std::ops::Deref for Fixture {
    type Target = Sandbox;
    fn deref(&self) -> &Sandbox {
        &self.sandbox
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        // Snapshots are read-only.
        let _ = Command::new("chmod")
            .arg("-R")
            .arg("u+w")
            .arg(&self.sandbox.root)
            .status();
    }
}

impl Fixture {
    fn new() -> Self {
        let sandbox = Sandbox::new();
        let keg = sandbox.root.join("cellar/ravel/2.0.0");
        fs::create_dir_all(keg.join("bin")).unwrap();
        fs::copy(support::FRONT, keg.join("bin/ravel")).unwrap();
        let prefix = sandbox.root.join("prefix");
        fs::create_dir_all(prefix.join("bin")).unwrap();
        let linked = prefix.join("bin/ravel");
        symlink("../../cellar/ravel/2.0.0/bin/ravel", &linked).unwrap();
        let directory = prefix.join("share/ravel/skills");
        let fixture = Fixture {
            sandbox,
            keg,
            linked,
            directory,
        };
        fixture
            .record(&json!({"schemaVersion": 1, "skillDirectory": fixture.directory}).to_string());
        fixture
    }

    /// Write the installation record of the keg.
    fn record(&self, text: &str) {
        write(&self.keg.join(RECORD), text);
    }

    /// A real directory in the default skill directory, with one skill in
    /// each of `roots`.
    fn real_source(&self, id: &str, roots: &[&str]) -> PathBuf {
        let source = self.directory.join(id);
        for root in roots {
            write(&source.join(root).join(format!("{id}-{root}/SKILL.md")), id);
        }
        source
    }

    /// `skills resolve --json` through the linked executable.
    fn resolve(&self) -> Run {
        let mut command = self.command_for(&self.linked);
        command.args(["skills", "resolve", "--json"]);
        run(&mut command)
    }

    fn resolved(&self) -> Value {
        let output = self.resolve();
        assert_eq!(output.code, Some(0), "{}", output.stderr);
        assert!(output.stderr.is_empty(), "{}", output.stderr);
        serde_json::from_str(&output.stdout).unwrap()
    }

    /// The error of a refused `skills resolve --json`.
    fn refused(&self, exit: i32) -> Value {
        let output = self.resolve();
        assert_eq!(output.code, Some(exit), "{}", output.stderr);
        assert!(output.stdout.is_empty(), "{}", output.stdout);
        serde_json::from_str::<Value>(&output.stderr).unwrap()["error"].clone()
    }
}

fn ids(resolved: &Value) -> Vec<String> {
    resolved["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|source| source["id"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_source_bounds_count_the_default_sources_after_the_listing() {
    let fixture = Fixture::new();
    for index in 0..16 {
        fixture.real_source(&format!("pack-{index:02}"), &["skills"]);
    }
    assert_eq!(ids(&fixture.resolved()).len(), 16);
    fixture.real_source("pack-16", &["skills"]);
    let error = fixture.refused(3);
    assert_eq!(error["code"], "skill_limit_exceeded", "{error}");
    assert_eq!(error["location"], text(&fixture.directory), "{error}");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("default sources"),
        "{error}"
    );
}
