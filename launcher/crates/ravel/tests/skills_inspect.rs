//! Static inspection of the skills of a Lua configuration, at the public
//! `ravel inspect-config` seam: the skill form, the namespaces of the three
//! places and the protection of the configuration directory.
//! docs/specs/skill-discovery.md, "The skill form", "Namespaces and
//! sources", "Protection of the configuration directory", "`ravel
//! inspect-config`" and "Cases of the Lua skill contract".
//!
//! A copied executable sits in a prefix with an installation record, so the
//! default skill directory is a fixture directory. Every other suite runs the
//! development build, which has no record.

mod support;

use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use support::{Run, Sandbox, run, write};

const CONFIG: &str =
    "-- SECRET-CONFIG-MARKER\nreturn { contract = 1, version = \"t\", kinds = {} }\n";

struct Fixture {
    sandbox: Sandbox,
    front: PathBuf,
    /// The default skill directory that the record names.
    directory: PathBuf,
}

impl std::ops::Deref for Fixture {
    type Target = Sandbox;
    fn deref(&self) -> &Sandbox {
        &self.sandbox
    }
}

impl Fixture {
    fn new() -> Self {
        let sandbox = Sandbox::new();
        let prefix = sandbox.root.join("prefix");
        fs::create_dir_all(prefix.join("bin")).unwrap();
        let front = prefix.join("bin/ravel");
        fs::copy(support::FRONT, &front).unwrap();
        let directory = prefix.join("share/ravel/skills");
        write(
            &prefix.join("share/ravel/installation.json"),
            &json!({"schemaVersion": 1, "skillDirectory": directory}).to_string(),
        );
        write(&sandbox.home.join(".config/ravel/config.lua"), CONFIG);
        Fixture {
            sandbox,
            front,
            directory,
        }
    }

    fn owner(&self, relative: &str, text: &str) -> PathBuf {
        let path = self.home.join(".config/ravel/skills").join(relative);
        write(&path, text);
        path
    }

    fn installed(&self, relative: &str, text: &str) -> PathBuf {
        let path = self.directory.join(relative);
        write(&path, text);
        path
    }

    fn settings(&self, value: &Value) {
        write(
            &self.home.join(".config/ravel/settings.json"),
            &value.to_string(),
        );
    }

    fn inspect_args(&self, args: &[&str]) -> Run {
        let mut command = self.command_for(&self.front);
        command.arg("inspect-config").args(args);
        run(&mut command)
    }

    /// The `--json` report, which must succeed.
    fn report(&self) -> Value {
        let result = self.inspect_args(&["--json"]);
        assert_eq!(result.code, Some(0), "{}", result.stderr);
        assert!(!result.stdout.contains("SECRET"), "{}", result.stdout);
        assert!(
            !self.home.join(".cache").exists(),
            "static inspection wrote under ~/.cache"
        );
        serde_json::from_str(&result.stdout).unwrap()
    }
}

/// The skill whose identifier is `identifier` in `report`.
fn skill<'a>(report: &'a Value, identifier: &str) -> &'a Value {
    report["skills"]
        .as_array()
        .unwrap()
        .iter()
        .find(|skill| skill["identifier"] == identifier)
        .unwrap_or_else(|| panic!("no valid skill {identifier} in {report:#}"))
}

/// The invalid record whose path or identifier ends with `suffix`.
fn invalid<'a>(report: &'a Value, suffix: &str) -> &'a Value {
    report["invalid"]
        .as_array()
        .unwrap()
        .iter()
        .find(|record| {
            [&record["path"], &record["identifier"]]
                .iter()
                .any(|field| field.as_str().is_some_and(|text| text.ends_with(suffix)))
        })
        .unwrap_or_else(|| panic!("no invalid record for {suffix} in {report:#}"))
}

fn identifiers(report: &Value) -> Vec<String> {
    report["skills"]
        .as_array()
        .unwrap()
        .iter()
        .map(|skill| skill["identifier"].as_str().unwrap().to_owned())
        .collect()
}

fn namespaces(report: &Value) -> Vec<(String, String)> {
    report["namespaces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|namespace| {
            (
                namespace["name"].as_str().unwrap().to_owned(),
                namespace["place"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn executable(path: &Path) {
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn a_standalone_markdown_file_and_a_directory_skill_of_the_owner_are_skills() {
    let fixture = Fixture::new();
    fixture.owner(
        "antony/commit-style.md",
        "<!-- tc: on -->\n# Commit style\n\nUse this when you write a commit message in one of \
         my\nrepositories.\n\nWrite the subject in the imperative mood.\n",
    );
    fixture.owner(
        "antony/release-check/SKILL.md",
        "---\ndescription: >\n  Check a release\n  before you tag it.\n---\n# Body\n",
    );
    fixture.owner("antony/.hidden.md", "A hidden file.\n");
    fixture.owner("antony/notes/README.md", "Not a skill.\n");
    fixture.owner("antony/Bad-Name.md", "Not a skill.\n");
    fixture.owner("antony/notes.txt", "Not a skill.\n");

    let report = fixture.report();
    assert_eq!(report["schemaVersion"], 1);
    assert_eq!(report["configuration"]["language"], "lua");
    assert_eq!(namespaces(&report), [("antony".into(), "owner".into())]);
    assert_eq!(
        identifiers(&report),
        ["antony:commit-style", "antony:release-check"]
    );
    let commit = skill(&report, "antony:commit-style");
    assert_eq!(commit["form"], "file");
    assert_eq!(commit["place"], "owner");
    assert_eq!(commit["bareName"], "commit-style");
    assert_eq!(
        commit["description"],
        "Use this when you write a commit message in one of my repositories."
    );
    assert_eq!(commit["descriptionFrom"], "paragraph");
    let release = skill(&report, "antony:release-check");
    assert_eq!(release["form"], "directory");
    assert_eq!(release["description"], "Check a release before you tag it.");
    assert_eq!(release["descriptionFrom"], "metadata");
    assert!(
        release["file"]
            .as_str()
            .unwrap()
            .ends_with(".config/ravel/skills/antony/release-check/SKILL.md")
    );

    // Each entry that is not a skill shows with its reason. A dot entry is
    // ignored.
    for suffix in ["antony/notes", "antony/Bad-Name.md", "antony/notes.txt"] {
        let record = invalid(&report, suffix);
        assert_eq!(record["kind"], "entry");
        assert_eq!(record["code"], "skill_not_found");
    }
    assert!(invalid_count(&report) == 3, "{report:#}");

    // The text report shows the same facts, section by section.
    let text = fixture.inspect_args(&[]);
    assert_eq!(text.code, Some(0), "{}", text.stderr);
    let out = &text.stdout;
    let order: Vec<usize> = [
        "Configuration\n",
        "\nNamespaces\n",
        "\nSkills\n",
        "\nInvalid entries\n",
    ]
    .iter()
    .map(|heading| {
        out.find(heading)
            .unwrap_or_else(|| panic!("{heading} in {out}"))
    })
    .collect();
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{out}");
    assert!(out.contains("  antony:commit-style\n"), "{out}");
    assert!(
        out.contains("    description (first paragraph): Use this when you write a commit message in one of my repositories.\n"),
        "{out}"
    );
    assert!(
        out.contains("    source: the owner skill directory\n"),
        "{out}"
    );
    assert!(out.contains("(file skill)"), "{out}");
}

fn invalid_count(report: &Value) -> usize {
    report["invalid"].as_array().unwrap().len()
}

#[test]
fn descriptions_follow_their_bound_and_a_body_without_a_paragraph_gives_none() {
    let fixture = Fixture::new();
    let at = "d".repeat(1536);
    let over = "d".repeat(1537);
    fixture.owner("me/at-bound.md", &format!("---\ndescription: {at}\n---\n"));
    fixture.owner("me/over-bound.md", &format!("# Title\n\n{over}\n"));
    fixture.owner("me/listed.md", "# Title\n\n- a list item\n");
    fixture.owner("me/wide.md", "Words   spread\n   over   lines.\n");
    let report = fixture.report();
    assert_eq!(identifiers(&report), ["me:at-bound", "me:wide"]);
    assert_eq!(
        skill(&report, "me:wide")["description"],
        "Words spread over lines."
    );
    let over = invalid(&report, "me:over-bound");
    assert_eq!(over["code"], "skill_invalid");
    assert!(
        over["reasons"][0]
            .as_str()
            .unwrap()
            .contains("1537 characters")
    );
    let listed = invalid(&report, "me:listed");
    assert!(
        listed["reasons"][0]
            .as_str()
            .unwrap()
            .contains("no description")
    );
}

#[test]
fn keys_outside_the_form_change_nothing_and_broken_metadata_is_invalid() {
    let fixture = Fixture::new();
    // An installed skill in its present form: a directory, front matter with
    // a name equal to the directory, a description and keys of one harness.
    fixture.owner(
        "me/grove-like/SKILL.md",
        "---\nname: grove-like\ndescription: A skill in the present form.\nharnesses: [any]\n\
         paths: [\"*.rs\"]\ndisable-model-invocation: true\ndescripton: misspelt\n---\n# Body\n",
    );
    fixture.owner("me/renamed.md", "---\nname: other\ndescription: d\n---\n");
    fixture.owner("me/anchored.md", "---\ndescription: &d d\n---\n");
    fixture.owner("me/tagged.md", "---\ndescription: !!str d\n---\n");
    fixture.owner(
        "me/repeated.md",
        "---\ndescription: a\ndescription: b\n---\n",
    );
    fixture.owner("me/unclosed.md", "---\ndescription: d\n");
    let bytes = fixture.home.join(".config/ravel/skills/me/binary.md");
    fs::write(&bytes, b"\xff\xfe not UTF-8\n").unwrap();

    let report = fixture.report();
    assert_eq!(identifiers(&report), ["me:grove-like"]);
    let grove = skill(&report, "me:grove-like");
    assert_eq!(
        grove["ignoredKeys"],
        json!([
            "harnesses",
            "paths",
            "disable-model-invocation",
            "descripton"
        ])
    );
    assert_eq!(grove["descriptionFrom"], "metadata");
    for (identifier, reason) in [
        ("me:renamed", "differs from its bare name"),
        ("me:anchored", "anchor"),
        ("me:tagged", "tag"),
        ("me:repeated", "repeats the key"),
        ("me:unclosed", "no closing line"),
        ("me:binary", "not UTF-8"),
    ] {
        let record = invalid(&report, identifier);
        assert!(
            record["reasons"][0].as_str().unwrap().contains(reason),
            "{identifier}: {record}"
        );
    }
}

#[test]
fn hooks_show_by_event_and_handler_and_a_broken_hook_is_invalid() {
    let fixture = Fixture::new();
    fixture.owner(
        "me/notes/SKILL.md",
        "---\ndescription: House rules.\nhooks:\n  session-start:\n    inject: rules/summary.md\n  \
         after-write:\n    run: [scripts/check, write]\n    timeoutMs: 2000\n  question:\n    \
         run: [scripts/check, question]\n---\n",
    );
    fixture.owner("me/notes/rules/summary.md", "The summary.\n");
    executable(&fixture.owner("me/notes/scripts/check", "#!/bin/sh\n"));
    fixture.owner(
        "me/file-hooks.md",
        "---\ndescription: d\nhooks:\n  reply:\n    run: [x]\n---\n",
    );
    fixture.owner(
        "me/reply-inject/SKILL.md",
        "---\ndescription: d\nhooks:\n  reply:\n    inject: a.md\n---\n",
    );
    fixture.owner("me/reply-inject/a.md", "a\n");
    fixture.owner(
        "me/question-inject/SKILL.md",
        "---\ndescription: d\nhooks:\n  question:\n    inject: a.md\n---\n",
    );
    fixture.owner("me/question-inject/a.md", "a\n");
    fixture.owner(
        "me/unknown-event/SKILL.md",
        "---\ndescription: d\nhooks:\n  finish:\n    run: [x]\n---\n",
    );
    fixture.owner(
        "me/missing-program/SKILL.md",
        "---\ndescription: d\nhooks:\n  prompt:\n    run: [bin/absent]\n---\n",
    );
    fixture.owner(
        "me/plain-program/SKILL.md",
        "---\ndescription: d\nhooks:\n  prompt:\n    run: [bin/plain]\n---\n",
    );
    fixture.owner("me/plain-program/bin/plain", "not executable\n");

    let report = fixture.report();
    assert_eq!(identifiers(&report), ["me:notes"]);
    assert_eq!(
        skill(&report, "me:notes")["hooks"],
        json!([
            {"event": "session-start", "inject": "rules/summary.md"},
            {"event": "after-write", "run": ["scripts/check", "write"], "timeoutMs": 2000,
             "blocks": false},
            {"event": "question", "run": ["scripts/check", "question"], "timeoutMs": 10000,
             "blocks": true},
        ])
    );
    for (identifier, reason) in [
        ("me:file-hooks", "file skill with hooks"),
        ("me:reply-inject", "adds no context"),
        ("me:question-inject", "adds no context"),
        ("me:unknown-event", "unknown event"),
        ("me:missing-program", "does not exist"),
        ("me:plain-program", "no executable bit"),
    ] {
        let record = invalid(&report, identifier);
        assert!(
            record["reasons"][0].as_str().unwrap().contains(reason),
            "{identifier}: {record}"
        );
    }
    let text = fixture.inspect_args(&[]).stdout;
    assert!(
        text.contains("    hook: session-start inject rules/summary.md\n"),
        "{text}"
    );
    assert!(
        text.contains("    hook: after-write run scripts/check write (timeout 2000 ms)\n"),
        "{text}"
    );
    assert!(
        text.contains(
            "    hook: question run scripts/check question (timeout 10000 ms, can block)\n"
        ),
        "{text}"
    );
}

#[test]
fn the_three_places_give_namespaces_and_a_conflict_gives_no_skill() {
    let fixture = Fixture::new();
    fixture.owner("antony/mine.md", "Mine.\n");
    fixture.installed("superpowers/skills/brainstorming/SKILL.md", "Brainstorm.\n");
    fixture.installed("superpowers/craft/tdd/SKILL.md", "Test first.\n");
    fixture.installed("shared/skills/one/SKILL.md", "Installed one.\n");
    fixture.owner("shared/two.md", "Owner two.\n");
    let team = fixture.root.join("team");
    write(&team.join("skills/review.md"), "Review.\n");
    fixture.settings(&json!({"skills": {"schemaVersion": 2, "sources": [
        {"id": "team", "type": "local", "path": team, "roots": ["skills"]},
    ]}}));

    let report = fixture.report();
    assert_eq!(
        namespaces(&report),
        [
            ("antony".into(), "owner".into()),
            ("shared".into(), "owner".into()),
            ("shared".into(), "installed".into()),
            ("superpowers".into(), "installed".into()),
            ("team".into(), "configured".into()),
        ]
    );
    // No place wins a conflict, so neither gives the identifier shared:*.
    assert_eq!(
        identifiers(&report),
        [
            "antony:mine",
            "superpowers:brainstorming",
            "superpowers:tdd",
            "team:review"
        ]
    );
    let shared: Vec<&Value> = report["namespaces"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|namespace| namespace["name"] == "shared")
        .collect();
    assert!(shared.iter().all(|namespace| namespace["conflict"] == true));
    assert_eq!(
        report["namespaces"][4]["location"], "skills.sources[0]",
        "{report:#}"
    );
    let text = fixture.inspect_args(&[]).stdout;
    assert!(
        text.contains("  shared: conflict, refuses as skill_namespace_conflict; given by the owner skill directory"),
        "{text}"
    );

    // defaults: false reads no default skill directory.
    fixture.settings(&json!({"skills": {"schemaVersion": 2, "defaults": false}}));
    let report = fixture.report();
    assert_eq!(
        namespaces(&report),
        [
            ("antony".into(), "owner".into()),
            ("shared".into(), "owner".into())
        ]
    );
    assert_eq!(identifiers(&report), ["antony:mine", "shared:two"]);
}

#[test]
fn two_entries_with_one_identifier_give_none_and_a_broken_installed_entry_refuses_alone() {
    let fixture = Fixture::new();
    fixture.owner("me/twice.md", "File.\n");
    fixture.owner("me/twice/SKILL.md", "Directory.\n");
    fixture.installed("pack/skills/both/SKILL.md", "In skills.\n");
    fixture.installed("pack/craft/both/SKILL.md", "In craft.\n");
    fixture.installed("pack/craft/alone/SKILL.md", "Alone.\n");
    fs::create_dir_all(fixture.directory.join("empty")).unwrap();
    fixture.installed("Bad_Name/skills/x/SKILL.md", "x\n");

    let report = fixture.report();
    assert_eq!(identifiers(&report), ["pack:alone"]);
    for identifier in ["me:twice", "pack:both"] {
        let records: Vec<&Value> = report["invalid"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|record| record["identifier"] == identifier)
            .collect();
        assert_eq!(records.len(), 2, "{identifier}: {report:#}");
        assert!(records.iter().all(|record| {
            record["reasons"][0]
                .as_str()
                .unwrap()
                .contains("shares its identifier")
        }));
    }
    // An entry that the entry table refuses keeps its namespace, with the
    // refusal of a session that names it. A name outside the grammar gives
    // no namespace.
    let empty = &report["namespaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|namespace| namespace["name"] == "empty")
        .unwrap()["refusal"];
    assert_eq!(empty["code"], "skill_directory_invalid");
    assert_eq!(
        invalid(&report, "share/ravel/skills/empty")["kind"],
        "namespace"
    );
    assert_eq!(
        invalid(&report, "share/ravel/skills/Bad_Name")["code"],
        "skill_directory_invalid"
    );
}

#[test]
fn links_never_lead_a_listing_out_of_a_namespace_or_into_the_configuration() {
    let fixture = Fixture::new();
    let skills = fixture.home.join(".config/ravel/skills");
    fixture.owner("real/inside.md", "Inside.\n");
    // A namespace that is a link, and one that names the configuration
    // directory itself, give no namespace.
    let outside = fixture.root.join("outside");
    write(&outside.join("away.md"), "Away.\n");
    symlink(&outside, skills.join("linked")).unwrap();
    symlink("..", skills.join("parent")).unwrap();
    // Inside a namespace, a relative link that stays inside counts, and one
    // that leaves it, or an absolute one, does not.
    fixture.owner("real/target/SKILL.md", "Target.\n");
    symlink("target", skills.join("real/alias")).unwrap();
    symlink("../../config.lua", skills.join("real/escape.md")).unwrap();
    symlink(outside.join("away.md"), skills.join("real/absolute.md")).unwrap();
    symlink("missing.md", skills.join("real/dangling.md")).unwrap();

    let report = fixture.report();
    assert_eq!(namespaces(&report), [("real".into(), "owner".into())]);
    assert_eq!(
        identifiers(&report),
        ["real:alias", "real:inside", "real:target"]
    );
    for name in ["skills/linked", "skills/parent"] {
        let record = invalid(&report, name);
        assert_eq!(record["code"], "skill_not_found");
        assert!(record["reasons"][0].as_str().unwrap().contains("is a link"));
    }
    for (name, why) in [
        ("real/escape.md", "leaves the source"),
        ("real/absolute.md", "absolute"),
        ("real/dangling.md", "dangling"),
    ] {
        let record = invalid(&report, name);
        assert_eq!(record["code"], "skill_resource_invalid", "{name}");
        assert!(
            record["reasons"][0].as_str().unwrap().contains(why),
            "{name}: {record}"
        );
    }

    // A linked skills directory gives no namespace at all.
    let moved = fixture.root.join("moved-skills");
    fs::rename(&skills, &moved).unwrap();
    symlink(&moved, &skills).unwrap();
    let report = fixture.report();
    assert!(namespaces(&report).is_empty(), "{report:#}");
    let record = invalid(&report, ".config/ravel/skills");
    assert!(record["reasons"][0].as_str().unwrap().contains("is a link"));
}

#[test]
fn a_source_that_overlaps_a_protected_path_refuses_and_reads_nothing() {
    let fixture = Fixture::new();
    let config = fixture.home.join(".config/ravel");
    fixture.owner("me/ok.md", "Fine.\n");
    write(&fixture.root.join("plain/skills/x.md"), "x\n");
    fixture.settings(
        &json!({"skills": {"schemaVersion": 2, "defaults": false, "sources": [
            {"id": "config", "type": "local", "path": config, "roots": ["skills"]},
            {"id": "home", "type": "local", "path": fixture.home, "roots": ["."]},
        ]}}),
    );
    let report = fixture.report();
    for name in ["config", "home"] {
        let namespace = report["namespaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|namespace| namespace["name"] == name)
            .unwrap();
        assert_eq!(
            namespace["refusal"]["code"], "skill_access_unavailable",
            "{name}"
        );
    }
    assert_eq!(identifiers(&report), ["me:ok"]);

    // An inherited result channel inside an owner namespace refuses that
    // namespace.
    let mut command = fixture.command_for(&fixture.front);
    command.args(["inspect-config", "--json"]).env(
        "RAVEL_EXIT_FILE",
        fixture.home.join(".config/ravel/skills/me/channel/result"),
    );
    let result = run(&mut command);
    assert_eq!(result.code, Some(0), "{}", result.stderr);
    let report: Value = serde_json::from_str(&result.stdout).unwrap();
    assert_eq!(
        report["namespaces"][0]["refusal"]["code"], "skill_access_unavailable",
        "{report:#}"
    );
}

#[test]
fn a_configured_root_that_is_missing_refuses_its_namespace() {
    let fixture = Fixture::new();
    let team = fixture.root.join("team");
    write(&team.join("skills/a.md"), "A.\n");
    fixture.settings(&json!({"skills": {"schemaVersion": 2, "sources": [
        {"id": "team", "type": "local", "path": team, "roots": ["skills", "absent"]},
        {"id": "gone", "type": "local", "path": fixture.root.join("gone"), "roots": ["."]},
    ]}}));
    let report = fixture.report();
    let refusal = |name: &str| {
        report["namespaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|namespace| namespace["name"] == name)
            .unwrap()["refusal"]["code"]
            .clone()
    };
    assert_eq!(refusal("team"), "skill_source_missing");
    assert_eq!(refusal("gone"), "skill_source_missing");
    assert!(identifiers(&report).is_empty());
}

#[test]
fn the_settings_of_a_lua_configuration_are_version_two() {
    let fixture = Fixture::new();
    fixture.settings(&json!({"skills": {"schemaVersion": 1, "sources": []}}));
    let refusal = fixture.inspect_args(&["--json"]).refusal(2);
    assert_eq!(refusal["error"]["code"], "settings_invalid");
    assert_eq!(refusal["error"]["location"], "skills.schemaVersion");
    assert!(
        refusal["error"]["remedy"]
            .as_str()
            .unwrap()
            .contains("version 2")
    );
    fixture.settings(&json!({"skills": {"schemaVersion": 2, "mandatory": []}}));
    let refusal = fixture.inspect_args(&["--json"]).refusal(2);
    assert_eq!(refusal["error"]["location"], "skills.mandatory");
    assert!(
        refusal["error"]["remedy"]
            .as_str()
            .unwrap()
            .contains("applied")
    );

    // An absent skills key reads the installed sources and the owner
    // directory.
    fixture.settings(&json!({}));
    fixture.owner("me/a.md", "A.\n");
    fixture.installed("pack/skills/b/SKILL.md", "B.\n");
    assert_eq!(identifiers(&fixture.report()), ["me:a", "pack:b"]);
}

#[test]
fn an_explicit_entry_and_an_empty_home_report_and_help_describes_the_command() {
    let fixture = Fixture::new();
    let entry = fixture.file("elsewhere/config.lua", CONFIG);
    let result = fixture.inspect_args(&["--config", "elsewhere/config.lua", "--json"]);
    assert_eq!(result.code, Some(0), "{}", result.stderr);
    let report: Value = serde_json::from_str(&result.stdout).unwrap();
    assert_eq!(
        report["configuration"]["entry"],
        entry.canonicalize().unwrap().to_str().unwrap()
    );
    assert_eq!(report["skills"], json!([]));
    assert_eq!(report["invalid"], json!([]));
    let text = fixture.inspect_args(&[]).stdout;
    assert!(text.contains("\nSkills\n  none\n"), "{text}");

    let missing = fixture.inspect_args(&["--config", "absent.lua", "--json"]);
    assert_eq!(missing.code, Some(3), "{}", missing.stderr);

    let help = fixture.inspect_args(&["--help"]);
    assert_eq!(help.code, Some(0));
    assert!(help.stdout.contains("--config <PATH>"), "{}", help.stdout);
    assert!(
        help.stdout.contains("writes no cache object"),
        "{}",
        help.stdout
    );
}
