//! Concurrent readers of one retained snapshot at the public `ravel skills
//! resolve` seam, with local sources.
//! docs/specs/skill-discovery.md, "Publication, concurrency and cleanup" and
//! "Test seams and acceptance".
//!
//! The rows "Lifetime", "Nested sessions" and the fixture part of "Directory
//! recovery" launch a session that receives the search directories. They
//! belong to the module of the language that delivers those directories.
//!
//! The fixture programs read the descriptor with `sed` and `grep`. The
//! descriptor is compact JSON, and the temporary paths hold no quote or
//! bracket.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::{FRONT, Run, Sandbox, run, write};

const SETTINGS: &str = ".config/ravel/settings.json";

/// `paths DESCRIPTOR KEY` prints the `path` of each record of the array `KEY`
/// of a descriptor, one on each line.
const PATHS: &str = r#"paths() {
  sed -n "s/.*\"$2\":\[\([^]]*\)\].*/\1/p" "$1" | grep -o '"path":"[^"]*"' | sed 's/^"path":"//; s/"$//'
}"#;

/// A sandbox whose snapshots, which are read-only, are made writable at the
/// end, so that the temporary directory can go.
struct Fixture {
    sandbox: Sandbox,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Command::new("chmod")
            .arg("-R")
            .arg("u+w")
            .arg(&self.sandbox.root)
            .status();
    }
}

impl std::ops::Deref for Fixture {
    type Target = Sandbox;
    fn deref(&self) -> &Sandbox {
        &self.sandbox
    }
}

impl Fixture {
    fn new() -> Self {
        Fixture {
            sandbox: Sandbox::new(),
        }
    }

    /// A source directory outside the working directory.
    fn settings(&self, value: &Value) {
        write(&self.home.join(SETTINGS), &value.to_string());
    }

    fn skills(&self, sources: Vec<Value>, mandatory: Vec<Value>) {
        self.settings(&json!({ "skills": {
            "schemaVersion": 1, "sources": sources, "mandatory": mandatory
        }}));
    }

    /// A program on the private `PATH`, with the `paths` function.
    fn program(&self, name: &str, body: &str) -> PathBuf {
        let path = self.bin.join(name);
        write(
            &path,
            &format!("#!/bin/sh\nFRONT={FRONT:?}\n{PATHS}\n{body}\n"),
        );
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    fn resolve(&self) -> Run {
        let mut command = self.command();
        command.args(["skills", "resolve", "--json"]);
        run(&mut command)
    }

    fn resolve_json(&self) -> Value {
        let resolved = self.resolve();
        assert_eq!(resolved.code, Some(0), "{}", resolved.stderr);
        serde_json::from_str(&resolved.stdout).unwrap()
    }
}

fn local(id: &str, path: &Path, roots: &[&str]) -> Value {
    json!({ "id": id, "type": "local", "path": path, "roots": roots })
}

/// `snapshot-reader DESCRIPTOR OUTPUT STOP` reads every file of the one search
/// directory again and again, and appends one checksum for each pass, until
/// the stop file exists.
const SNAPSHOT_READER: &str = r#"directory=$(paths "$1" directories)
i=0
while [ ! -e "$3" ]; do
  i=$((i + 1))
  [ "$i" -lt 100000 ] || exit 90
  cat "$directory"/files/* | cksum >> "$2"
done"#;

fn lines(path: &Path) -> Vec<String> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Wait until `path` holds more than `count` lines.
fn await_lines(path: &Path, count: usize) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while lines(path).len() <= count {
        assert!(
            Instant::now() < deadline,
            "{} stopped at {count} lines",
            path.display()
        );
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn concurrent_readers_of_one_snapshot_read_the_same_bytes_while_a_changed_source_publishes() {
    let fixture = Fixture::new();
    let names: Vec<String> = (0..40)
        .map(|index| format!("files/{index:02}.md"))
        .collect();
    let source = fixture.root.join("sources/pack");
    for name in &names {
        write(&source.join(name), &format!("{name} original\n"));
    }
    fixture.skills(vec![local("pack", &source, &["."])], vec![]);
    let reader = fixture.program("snapshot-reader", SNAPSHOT_READER);
    let first = fixture.resolve_json();
    let descriptor = first["descriptorPath"].as_str().unwrap().to_owned();
    let checksum = |root: &str| -> String {
        let output = Command::new("/bin/sh")
            .args(["-c", r#"cat "$1"/files/* | cksum"#, "sh", root])
            .output()
            .unwrap();
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    };
    let first_root = first["sources"][0]["snapshotRoot"].as_str().unwrap();
    let expected = checksum(first_root);

    let stop = fixture.root.join("stop");
    let outputs: Vec<PathBuf> = (0..4)
        .map(|index| fixture.root.join(format!("reader-{index}")))
        .collect();
    let readers: Vec<Child> = outputs
        .iter()
        .map(|output| {
            fixture
                .command_for(&reader)
                .arg(&descriptor)
                .arg(output)
                .arg(&stop)
                .spawn()
                .unwrap()
        })
        .collect();
    for output in &outputs {
        await_lines(output, 0);
    }

    // Each round changes every file and publishes a new snapshot while the
    // readers read the first one.
    let mut roots = vec![first_root.to_owned()];
    for round in 0..3 {
        for name in &names {
            fs::write(source.join(name), format!("{name} round {round}\n")).unwrap();
        }
        let changed = fixture.resolve_json();
        let root = changed["sources"][0]["snapshotRoot"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(!roots.contains(&root), "round {round} reused {root}");
        assert_eq!(
            fs::read_to_string(Path::new(&root).join(&names[0])).unwrap(),
            format!("{} round {round}\n", names[0])
        );
        roots.push(root);
    }
    let counts: Vec<usize> = outputs.iter().map(|output| lines(output).len()).collect();
    for (output, count) in outputs.iter().zip(counts) {
        await_lines(output, count);
    }
    write(&stop, "");
    for mut reader in readers {
        assert!(reader.wait().unwrap().success());
    }
    for output in &outputs {
        let seen = lines(output);
        assert!(seen.len() >= 2, "{seen:?}");
        assert!(
            seen.iter().all(|line| *line == expected),
            "{}: {seen:?}",
            output.display()
        );
    }
    assert_eq!(checksum(first_root), expected);
}
