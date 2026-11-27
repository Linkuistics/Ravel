//! Skill directory delivery with a Rhai configuration script at the public
//! `ravel start-session` seam. These cases moved from `skills_launch`, whose
//! Lua cases cover the shared rows. They prove schema 3 and 4 with sources of
//! "Version transition" and the harness-table example of the Rhai module.
//! docs/specs/skill-discovery.md, "Test seams and acceptance".

#[path = "support/rhai.rs"]
mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use support::rhai::rhai_script;
use support::{FRONT, Run, Sandbox, run, write};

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

    /// A source directory outside the working directory.
    fn source(&self, name: &str, files: &[(&str, &str)]) -> PathBuf {
        let source = self.root.join("sources").join(name);
        fs::create_dir_all(&source).unwrap();
        for (path, contents) in files {
            write(&source.join(path), contents);
        }
        source
    }

    fn settings(&self, value: &Value) {
        write(&self.home.join(SETTINGS), &value.to_string());
    }

    fn skills(&self, skills: Value) {
        self.settings(&json!({ "skills": skills }));
    }

    /// A program on the private `PATH`.
    fn program(&self, name: &str, body: &str) -> PathBuf {
        let path = self.bin.join(name);
        write(&path, &format!("#!/bin/sh\n{body}\n"));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    fn resolve_json(&self) -> Value {
        let output = self
            .command()
            .args(["skills", "resolve", "--json"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    }

    fn start_with(&self, args: &[&str], prompt: &str) -> Run {
        let mut command = self.command();
        command
            .args([
                "start-session",
                "--kind",
                "check",
                "--json",
                "--prompt",
                prompt,
            ])
            .args(args);
        run(&mut command)
    }
}

fn local(id: &str, path: &Path, roots: &[&str]) -> Value {
    json!({ "id": id, "type": "local", "path": path, "roots": roots })
}

fn skills(sources: Vec<Value>, mandatory: Vec<Value>) -> Value {
    json!({ "schemaVersion": 1, "sources": sources, "mandatory": mandatory })
}

fn route(program: &str, args: &str) -> String {
    rhai_script(&format!(
        r#"fn select(request, context) {{
    #{{ status: "selected", program: "{program}", args: {args},
       provider: "fixture", model: "fixture", effort: "high", reason: "fixture" }}
}}"#
    ))
}

#[test]
fn schema_3_refuses_with_sources_and_schema_4_launches_with_them() {
    let fixture = Fixture::new();
    let source = fixture.source("a", &[("s/x/SKILL.md", "x")]);
    fixture.skills(skills(vec![local("a", &source, &["s"])], vec![]));
    fixture.personal_rhai(
        "export const SCHEMA_VERSION = 3;\nexport const VERSION = \"v\";\n\
         fn select(request, context) { () }\n",
    );
    let refused = fixture.start_with(&[], "p");
    let error = refused.refusal(3)["error"].clone();
    assert_eq!(error["code"], "unsupported_version", "{error}");
    fixture.personal_rhai(&route("fake-agent", "[]"));
    let notice = fixture.start_with(&[], "p").report();
    assert!(notice["skills"].is_object(), "{notice}");
}

#[test]
fn the_harness_table_example_grants_each_snapshot_root_to_the_lead() {
    let fixture = Fixture::new();
    let first = fixture.source("first", &[("s/x/SKILL.md", "x")]);
    let second = fixture.source("second", &[("s/y/SKILL.md", "y")]);
    fixture.skills(skills(
        vec![
            local("first", &first, &["s"]),
            local("second", &second, &["s"]),
        ],
        vec![],
    ));
    fixture.personal_rhai(include_str!("fixtures/harness-table.rhai"));
    let recorded = fixture.tmp.join("argv");
    for program in ["lead-agent", "review-agent"] {
        fixture.program(
            program,
            &format!("printf '%s\\n' \"$@\" > {recorded:?}\nexec {FRONT:?} end-session done"),
        );
    }
    let roots: Vec<String> = fixture.resolve_json()["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|source| source["snapshotRoot"].as_str().unwrap().to_owned())
        .collect();
    let granted = |kind: &str| -> Vec<String> {
        let mut command = fixture.command();
        command.args([
            "start-session",
            "--json",
            "--prompt",
            "the task",
            "--kind",
            kind,
        ]);
        run(&mut command).report();
        let argv = fs::read_to_string(&recorded).unwrap();
        let argv: Vec<&str> = argv.lines().collect();
        argv.windows(2)
            .filter(|pair| pair[0] == "--add-dir")
            .map(|pair| pair[1].to_owned())
            .collect()
    };
    assert_eq!(granted("build"), roots);
    assert!(granted("build-check").is_empty());
    // With delivery disabled, the lead gets no read grant.
    fixture.skills(skills(vec![], vec![]));
    assert!(granted("build").is_empty());
}
