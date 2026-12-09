// Fixture-driven tests for `grove-llm root-init`. Each test uses a real jj
// repository with no `.grove/`, then checks the required root node file and
// first leaf created by initialization.
//
// The verb's output contract:
// - stdout: two absolute paths: root `_BRIEF.md`, then the first requirements
//   leaf.
// - working-tree change only; the session seals the scaffold in its jj change.
// - refuses (non-zero exit) if `.grove/` already exists.
// - rejects an invalid slug before any mkdir, so no stray `.grove/` is left.
//
// The initialization invariant: after
// `root-init`, `grove-llm pick` must return the new leaf — NOT report the
// grove as done. The charter and first leaf are created together, providing
// selectable work; the driver refuses a charter-only root as taskless.

use assert_cmd::Command;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

mod support;

fn init_repo() -> TempDir {
    let tmp = TempDir::new().unwrap();
    support::init_jj_repo(tmp.path());
    fs::write(tmp.path().join("README"), b"r\n").unwrap();
    support::jj(tmp.path(), &["commit", "-m", "init"]);
    tmp
}

fn run(repo: &Path, args: &[&str]) -> (String, String, bool) {
    let out = Command::cargo_bin("grove-llm")
        .unwrap()
        .env("HOME", support::fixture_home())
        .current_dir(repo)
        .args(args)
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.success(),
    )
}

fn rel_line(stdout: &str, repo: &Path, n: usize) -> PathBuf {
    let line = stdout.lines().nth(n).expect("expected path line on stdout");
    let abs = PathBuf::from(line).canonicalize().unwrap();
    let root = repo.canonicalize().unwrap();
    abs.strip_prefix(&root).unwrap().to_path_buf()
}

fn read(repo: &Path, rel: &str) -> String {
    fs::read_to_string(repo.join(rel)).unwrap()
}

/// The one keyed entry of a freshly scaffolded grove, shaped like [`rel_line`]'s
/// answer so the two scaffolding doors compare directly. The charter is the only
/// other name a fresh `.grove/` holds, and it is unkeyed.
fn sole_leaf(worktree: &Path) -> PathBuf {
    let leaves: Vec<String> = fs::read_dir(worktree.join(".grove"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n != "_BRIEF.md")
        .collect();
    assert_eq!(
        leaves.len(),
        1,
        "a fresh grove holds one leaf, got {leaves:?}"
    );
    PathBuf::from(".grove").join(&leaves[0])
}

// ---------------------------------------------------------------------------
// happy path

#[test]
fn root_init_creates_root_brief_and_first_requirements_leaf() {
    let tmp = init_repo();

    let (stdout, _, ok) = run(tmp.path(), &["root-init"]);
    assert!(ok, "root-init failed");

    // stdout: the root _BRIEF.md first, then the leaf.
    assert_eq!(
        rel_line(&stdout, tmp.path(), 0),
        PathBuf::from(".grove/_BRIEF.md")
    );
    assert_eq!(
        rel_line(&stdout, tmp.path(), 1),
        PathBuf::from(".grove/01-requirements--plan-k1.md")
    );
    assert_eq!(
        stdout.lines().count(),
        2,
        "two paths and no more: {stdout:?}"
    );

    // Both entries exist on disk.
    assert!(tmp.path().join(".grove/_BRIEF.md").is_file());
    assert!(tmp
        .path()
        .join(".grove/01-requirements--plan-k1.md")
        .is_file());

    // The root brief carries the `brief-format.md` headers and a `— brief` title.
    let brief = read(tmp.path(), ".grove/_BRIEF.md");
    assert!(
        brief.contains("— brief\n"),
        "brief missing `— brief` title: {brief:?}"
    );
    assert!(brief.contains("## Goal\n"), "brief missing Goal: {brief:?}");
    assert!(
        brief.contains("## Done when\n"),
        "brief missing Done when: {brief:?}"
    );

    // The first leaf is a *requirements* task per the fresh-grove contract: the
    // bootstrap session's only input is the human's own words (the HITL rule),
    // and the `start` launch is routed on this kind with no leaf to peek. Its
    // header is the position-free handle `# <slug>-k<key>` (the v2 form
    // `leaf_add` writes).
    let leaf = read(tmp.path(), ".grove/01-requirements--plan-k1.md");
    assert!(
        leaf.starts_with("# plan-k1\n"),
        "leaf header wrong: {leaf:?}"
    );
    assert!(
        !leaf.contains("**Kind:**"),
        "kind leaked into body: {leaf:?}"
    );
}

#[test]
fn root_init_default_slug_is_plan() {
    let tmp = init_repo();
    let (stdout, _, ok) = run(tmp.path(), &["root-init"]);
    assert!(ok);
    assert_eq!(
        rel_line(&stdout, tmp.path(), 1),
        PathBuf::from(".grove/01-requirements--plan-k1.md")
    );
}

/// **The two spellings of the default root slug, held to each other.** `"plan"`
/// is chosen twice and in two crates: `grove-loop`'s `DEFAULT_ROOT_SLUG`, which
/// the driver's pre-session scaffold reads because it has nobody to ask, and
/// this binary's `#[arg(default_value)]`, which `root-init` falls back to. Each
/// literal already had an observer — `root_init_default_slug_is_plan` above pins
/// clap's, and `grove-loop`'s
/// `transition_initializes_an_absent_grove_under_one_exclusive_guard` pins the
/// constant — but until `default-root-slug-two-spellings-k159` their *agreement*
/// had none, so either could move alone and leave both suites green. This is the
/// observer of the agreement: both doors are opened and their first leaves
/// compared, so mutating either spelling reddens it.
///
/// It lives here rather than in `grove-loop` because this is the only package
/// that can see both: the constant through the library, the clap default through
/// the binary. It reaches the driver's door directly because there is no verb to
/// drive it through — `transition_to_current` runs before any session exists.
#[test]
fn both_scaffolding_doors_name_the_first_leaf_the_same() {
    let repo = init_repo();
    let (stdout, _, ok) = run(repo.path(), &["root-init"]);
    assert!(ok);
    let by_root_init = rel_line(&stdout, repo.path(), 1);

    let scaffold = TempDir::new().unwrap();
    grove_loop::driver::transition_to_current(scaffold.path()).unwrap();
    let by_driver = sole_leaf(scaffold.path());

    assert_eq!(
        by_root_init, by_driver,
        "the two default root slugs have drifted: `root-init` scaffolds \
         {by_root_init:?} and the driver's own scaffold writes {by_driver:?}"
    );
}

#[test]
fn root_init_custom_slug_names_the_first_leaf() {
    let tmp = init_repo();
    let (stdout, _, ok) = run(tmp.path(), &["root-init", "design-the-api"]);
    assert!(ok);
    assert_eq!(
        rel_line(&stdout, tmp.path(), 1),
        PathBuf::from(".grove/01-requirements--design-the-api-k1.md")
    );
    let leaf = read(tmp.path(), ".grove/01-requirements--design-the-api-k1.md");
    assert!(!leaf.contains("**Kind:**"), "got {leaf:?}");
}

#[test]
fn root_init_rejects_invalid_slug_without_creating_grove() {
    let tmp = init_repo();
    let (_, stderr, ok) = run(tmp.path(), &["root-init", "Bad Slug"]);
    assert!(!ok);
    assert!(
        stderr.contains("slug") || stderr.contains("lowercase"),
        "expected slug validation error, got {stderr:?}"
    );
    // No stray `.grove/` left behind — validation happens before any mkdir.
    assert!(
        !tmp.path().join(".grove").exists(),
        "left a stray .grove/ behind"
    );
}

// ---------------------------------------------------------------------------
// no-clobber guard

#[test]
fn root_init_refuses_when_grove_already_exists() {
    let tmp = init_repo();
    fs::create_dir_all(tmp.path().join(".grove")).unwrap();
    fs::write(
        tmp.path().join(".grove/_BRIEF.md"),
        "# existing — brief\n".as_bytes(),
    )
    .unwrap();
    support::jj(tmp.path(), &["commit", "-m", "pre-existing grove"]);

    let (_, stderr, ok) = run(tmp.path(), &["root-init"]);
    assert!(!ok, "root-init clobbered an existing grove");
    assert!(
        stderr.contains("already exists"),
        "expected already-exists diagnostic, got {stderr:?}"
    );
    // The existing brief is untouched.
    assert_eq!(
        read(tmp.path(), ".grove/_BRIEF.md"),
        "# existing — brief\n".to_string()
    );
}

// ---------------------------------------------------------------------------
// the load-bearing invariant: pick returns the new leaf, not "done"

#[test]
fn after_root_init_pick_returns_the_new_leaf_not_done() {
    let tmp = init_repo();
    let (_, _, ok) = run(tmp.path(), &["root-init"]);
    assert!(ok);

    let (stdout, stderr, ok) = run(tmp.path(), &["pick"]);
    assert!(ok);
    // pick must name the leaf on stdout...
    assert_eq!(
        rel_line(&stdout, tmp.path(), 0),
        PathBuf::from(".grove/01-requirements--plan-k1.md"),
        "pick did not return the scaffolded leaf"
    );
    // ...and must NOT report the grove as done (the empty-but-briefed trap).
    assert!(
        !stderr.contains("no live leaves") && !stderr.contains("this grove is done"),
        "fresh grove mis-reported as done: {stderr:?}"
    );
}

// ---------------------------------------------------------------------------
// no commit — working-tree change only

#[test]
fn root_init_makes_no_commit() {
    let tmp = init_repo();
    let before = support::jj(
        tmp.path(),
        &[
            "--ignore-working-copy",
            "log",
            "-r",
            "@-",
            "--no-graph",
            "-T",
            "commit_id",
        ],
    );

    let (_, _, ok) = run(tmp.path(), &["root-init"]);
    assert!(ok);

    let after = support::jj(
        tmp.path(),
        &[
            "--ignore-working-copy",
            "log",
            "-r",
            "@-",
            "--no-graph",
            "-T",
            "commit_id",
        ],
    );
    assert_eq!(before, after, "root-init unexpectedly committed");
    // The scaffold is on disk and is *not* in the revision the working copy sits
    // on. jj has no untracked-file state to assert instead: it snapshots the
    // working copy on the next command, so "nothing was committed" is a claim
    // about `@-`, and the scaffold's presence is a claim about the filesystem.
    assert!(tmp.path().join(".grove/_BRIEF.md").is_file());
    assert_eq!(
        support::jj(
            tmp.path(),
            &[
                "--ignore-working-copy",
                "file",
                "list",
                "-r",
                "@-",
                "root:.grove"
            ],
        ),
        "",
        "root-init left `.grove/` in the committed revision"
    );
}

// ---------------------------------------------------------------------------
// CLI surface

#[test]
fn root_init_listed_in_grove_llm_help() {
    let out = Command::cargo_bin("grove-llm")
        .unwrap()
        .env("HOME", support::fixture_home())
        .arg("--help")
        .output()
        .unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("root-init"), "missing root-init: {s}");
}

#[test]
fn grove_binary_does_not_expose_root_init() {
    let out = Command::new(support::grove_bin())
        .arg("--help")
        .output()
        .unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(
        !s.contains("root-init"),
        "grove --help leaked root-init: {s}"
    );
}
