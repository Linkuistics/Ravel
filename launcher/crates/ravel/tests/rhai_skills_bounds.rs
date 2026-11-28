//! Cancellation and the resolution deadline of a launch with a Rhai
//! configuration script, at the public `ravel start-session` seam. A Rhai
//! configuration keeps the directory delivery of Ravel 2.0.0: the launch
//! resolves the skill sources before its worker, so a signal or the deadline
//! during capture refuses before the worker and the result channel.
//! docs/specs/skill-discovery.md, "The contract of a Rhai configuration",
//! "Failures" and the local parts of the acceptance rows "Slow valid source"
//! and "Cancellation".
//!
//! A controlled delay stops the resolver with SIGSTOP while its capture
//! staging exists and before it writes a manifest, so the delay and a signal
//! act during capture. `support::capture` holds that fixture.

#[path = "support/rhai.rs"]
mod support;

use std::fs;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use support::capture::{self, Stopped};
use support::rhai::rhai_script;
use support::{Sandbox, write};

const SETTINGS: &str = ".config/ravel/settings.json";

/// A sandbox whose snapshots, which are read-only, are removed at the end.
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

    fn dir(&self, name: &str) -> PathBuf {
        let path = self.root.join("sources").join(name);
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn skills(&self, skills: Value) {
        write(
            &self.home.join(SETTINGS),
            &json!({ "skills": skills }).to_string(),
        );
    }

    fn names(&self, directory: &str) -> Vec<String> {
        capture::cache_names(&self.home, directory)
    }

    /// No staging stays, and no descriptor beyond `descriptors` exists.
    fn clean(&self, descriptors: usize) {
        assert!(
            self.names("staging").is_empty(),
            "{:?}",
            self.names("staging")
        );
        assert_eq!(self.names("descriptors").len(), descriptors);
    }

    fn start_command(&self) -> Command {
        self.personal_rhai(&rhai_script(
            r#"fn select(request, context) {
    #{ status: "selected", program: "fake-agent", args: [],
       provider: "fixture", model: "fixture", effort: "high", reason: "fixture" }
}"#,
        ));
        let mut command = self.command();
        command.args([
            "start-session",
            "--kind",
            "check",
            "--json",
            "--prompt",
            "p",
        ]);
        command
    }

    /// Ravel's own files in the private `TMPDIR`: result channels.
    fn left_in_tmp(&self) -> Vec<String> {
        fs::read_dir(&self.tmp)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with("ravel-"))
            .collect()
    }

    fn stopped_in_capture(&self, command: impl Fn() -> Command) -> Stopped {
        capture::stopped_in_capture(&self.home, command)
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The refusal document, the last line of standard error.
fn refusal(output: &Output) -> Value {
    let text = stderr(output);
    let document: Value = serde_json::from_str(text.lines().last().expect("a refusal"))
        .unwrap_or_else(|error| {
            panic!("{error}: {text}");
        });
    document["error"].clone()
}

fn local(id: &str, path: &Path, roots: &[&str]) -> Value {
    json!({ "id": id, "type": "local", "path": path, "roots": roots })
}

fn skills(sources: Vec<Value>, mandatory: Vec<Value>) -> Value {
    json!({ "schemaVersion": 1, "sources": sources, "mandatory": mandatory })
}

/// A source of 2,000 small files in 20 directories, wide enough that a
/// fixture can stop its capture.
fn wide(source: &Path) {
    for directory in 0..20 {
        for index in 0..100 {
            write(
                &source.join(format!("d{directory}/f{index}.md")),
                &format!("{directory} {index}\n"),
            );
        }
    }
}

#[test]
fn a_launch_cancels_or_times_out_during_capture_before_the_worker_and_the_channel() {
    let fixture = Fixture::new();
    let source = fixture.dir("a");
    wide(&source);
    let mut settings = skills(vec![local("a", &source, &["."])], vec![]);
    settings["resolutionTimeoutMs"] = json!(1_000);
    fixture.skills(settings);

    let child = fixture.stopped_in_capture(|| fixture.start_command());
    child.signal(libc::SIGTERM);
    let output = child.finish();
    assert_eq!(
        output.status.signal(),
        Some(libc::SIGTERM),
        "{}",
        stderr(&output)
    );
    assert!(output.stdout.is_empty(), "the managed program ran");
    let error = refusal(&output);
    assert_eq!(error["code"], "skill_resolution_cancelled", "{error}");
    assert_eq!(error["exit"], 143);
    assert_eq!(error["signal"], "SIGTERM");
    // One refusal and no routing notice: no worker evaluated the entry.
    assert_eq!(stderr(&output).lines().count(), 1, "{}", stderr(&output));
    assert!(fixture.left_in_tmp().is_empty());
    fixture.clean(0);

    let child = fixture.stopped_in_capture(|| fixture.start_command());
    thread::sleep(Duration::from_millis(1_300));
    let output = child.finish();
    assert_eq!(output.status.code(), Some(124), "{}", stderr(&output));
    assert!(output.stdout.is_empty());
    let error = refusal(&output);
    assert_eq!(error["code"], "skill_resolution_timeout", "{error}");
    assert_eq!(error["bound"]["ms"], 1000);
    assert_eq!(stderr(&output).lines().count(), 1, "{}", stderr(&output));
    assert!(fixture.left_in_tmp().is_empty());
    fixture.clean(0);
}
