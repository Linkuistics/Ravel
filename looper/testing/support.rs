// Shared test-only helpers for the integration-test binaries that drive the
// loop and its verbs: the scrub list a spawned child's environment is built
// from, the readiness seam, the jj fixtures, and the kind-label walk.
//
// **It lives outside every package on purpose.** `loop-crate-driver-k22` made
// the repository root a bare workspace, so there is no root package to own a
// shared `tests/` directory any more — and these helpers are about the
// *repository* rather than about any one of the three packages that use them.
// Copying them into each would have produced three that drift. Each consumer
// pulls this one in through a `tests/support/mod.rs` shim that names it by
// `#[path]`, and `mod support;` from there.
//
// A `tests/support/` shim is not itself a test binary: cargo's `tests/*.rs`
// auto-discovery only scans direct children of `tests/`.
//
// Each consuming `tests/*.rs` compiles this module into its own separate binary
// (one per cargo test target), so not every item is used by every consumer.
//
// **Nothing here mutates this process's environment, and nothing may.** The
// three consumers run their tests on threads libtest spawns, so `set_var` and
// `remove_var` are unsound in every one of them — "the only sound option is to
// not use `set_var` or `remove_var` at all"
// (<https://doc.rust-lang.org/std/env/fn.set_var.html>). Env isolation here is
// therefore isolation of a *child*: build the environment a subprocess should
// see with `Command::env` and `Command::env_remove`, which write the child's
// map and leave this process alone. `grove_env_names` is the shared scrub list
// for that seam, and `crates/grove/tests/env_hygiene.rs` carries the reasoning
// beside the two guards it already asserts. The worked pattern for a property
// that can only be *observed* under a given environment is
// `crates/jj-workspace/tests/environment.rs`, which re-runs its own test binary
// as the child under an environment built with `Command::env`.
//
// The compiler does not hold this yet: under `edition = "2021"` both are safe
// fns, so it is silent until the edition-2024 migration makes them `unsafe`
// (<https://doc.rust-lang.org/edition-guide/rust-2024/newly-unsafe-functions.html>).
// The suite holds it in the interval —
// `no_first_party_source_mutates_its_own_process_environment` in
// `crates/grove/tests/env_hygiene.rs` scans every first-party `.rs` file for
// either call, outside a whole-line comment, and fails on one. So a
// re-introduction here is caught by a test today and by the compiler after the
// migration; the paragraph above is an explanation of a checked rule, not the
// only thing keeping it.
//
// **What the migration has to do to this file: nothing.** Measured at
// `testing-support-env-guard-soundness-k203` rather than argued — a workspace
// copy with `[workspace.package] edition` flipped to `2024` passes
// `cargo check --workspace --all-targets` with one unrelated fix, an RPIT
// capture in `crates/ordinal-fs-tree` that Rust 2024's lifetime rules widen
// (`E0515` at `src/plan.rs:219`, discharged by `+ use<'a, N>` on
// `snapshot.rs`'s `children`). Re-adding one `set_var` and one `remove_var`
// here turns that green run into seven `E0133`s — the control on the check, and
// the reason the deletion is what makes the migration free rather than the
// edition being lenient. None of those `unsafe` blocks could have been
// discharged: the safety condition is that no other thread reads the
// environment, and libtest gives no test that guarantee.
//
// This is why nothing here hands out an environment lock. One existed for the
// mutating guard that used to live below and was deleted with it
// (`testing-support-env-guard-soundness-k203`): with no mutation left there is
// no window for a concurrent reader to observe, and a mutex serialising tests
// against a mutation that cannot happen costs wall-clock and buys nothing.
#![allow(dead_code)]

use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

#[path = "ravel.rs"]
pub mod ravel;

/// The upper bound on a readiness wait. It exists so a *wedged* producer fails
/// the suite instead of parking it, and it is deliberately two orders of
/// magnitude above the cost of a healthy driver start-up.
///
/// **It is a hang backstop and not a slowness budget, and the difference is
/// what it may claim when it fires.** The clock is the only thing this constant
/// observes, and a wall-clock reading cannot tell a producer that is blocked
/// from one that is merely starved — so the failure below reports a second
/// measurement rather than asserting which it was. It used to assert, and three
/// separate leaves read *a wedged producer rather than a slow one* as evidence
/// that the fixtures behind it were doing a hundred seconds of work
/// (driver-lease-fixture-timing-k85).
///
/// **The headroom, measured rather than assumed.** On a 16-core machine the two
/// fixtures that had reported against this constant cost 1.6s and 3.1s alone
/// and 6.0s for the whole 23-test binary; twenty-four concurrent copies of that
/// binary — 552 process-driving fixtures at once — took 60s for the binary with
/// every readiness wait still completing and this backstop never firing. So
/// starvation alone does not approach two minutes, and a reading that reaches
/// here is evidence of a producer that stopped rather than one that slowed.
const READINESS_HANG_BACKSTOP: Duration = Duration::from_secs(120);

/// How long the expiry below watches a producer's CPU time before reporting it.
/// Paid once, on a wait that has already failed, so it costs a passing run
/// nothing and buys the one distinction the clock cannot make.
const PROGRESS_SAMPLE: Duration = Duration::from_secs(2);

const READINESS_POLL: Duration = Duration::from_millis(10);

/// Wait for `path` to appear, using the producing process's **liveness** as the
/// condition rather than a fixed budget for how slow readiness may be.
///
/// Every readiness file waited on this way is produced by a process the test
/// itself spawned — either by that process or by a session it launched and reaps
/// on its own way out — so "will this file ever appear?" has an observable
/// answer: while the producer runs it may still be coming, and once the producer
/// is gone it never will. The fixed deadlines this replaces guessed at that
/// answer from outside. Driver start-up is not a fixed cost — it resolves the
/// workspace, takes the lease and runs the tree transition, and it used to sweep
/// an embedded skill into a cold `HOME` and probe the build pairing besides —
/// and eight concurrent copies of a process-driving binary
/// stretch a perfectly healthy start-up from 0.7s to 4.7s, so the guess expired
/// on drivers that were working normally (driver-lease-readiness-flake-k145).
///
/// The other half is the failure the deadline could not report: a producer that
/// died before writing looked exactly like one that was merely slow, and both
/// surfaced as `timed out waiting for <path>` after a few silent seconds. Pass
/// `diagnostics` — the file the producer's captured streams were redirected
/// to — and an ended producer is reported with what it said.
///
/// **A producer that neither writes nor ends is the third case, and only
/// [`READINESS_HANG_BACKSTOP`] bounds it.** That bound is a clock, so the
/// failure it raises reports [`progress_reading`] instead of naming a cause:
/// blocked and starved are the two ways to reach it, they call for opposite
/// repairs, and the clock distinguishes neither.
///
/// **The producer is sampled before the file, and that order is the whole
/// correctness argument.** A producer observed alive may still write between
/// the two reads, and the file read catches it; a producer observed dead is
/// judged against a file read taken strictly *after* its death, so an absent
/// file at that point can never arrive. Reading the file first would need a
/// second read to close the same gap.
///
/// This is the one home of the readiness seam: every test binary that drives a
/// process reaches it here rather than re-declaring a wait of its own
/// (loop-driver-readiness-deadline-k170). Its regressions live in
/// `tests/driver_lease.rs`, whose fixtures can hold a producer back past the
/// removed deadline — the seam cannot own `#[test]`s itself, because this module
/// is compiled into every consumer binary and they would each run a copy.
///
/// Returns the failure rather than panicking so those regressions can assert on
/// it without a process-global panic hook; [`wait_for_ready`] is the ordinary
/// caller's panicking form.
pub fn readiness(
    path: &Path,
    producer: &mut Child,
    diagnostics: Option<&Path>,
) -> Result<(), String> {
    let started = Instant::now();
    loop {
        let ended = producer
            .try_wait()
            .expect("polling the process behind the readiness file");
        if path.exists() {
            return Ok(());
        }
        if let Some(status) = ended {
            return Err(readiness_failure(
                format!(
                    "nothing wrote {}: the process behind it ended ({status}) after {:.3}s",
                    path.display(),
                    started.elapsed().as_secs_f64()
                ),
                diagnostics,
            ));
        }
        if started.elapsed() >= READINESS_HANG_BACKSTOP {
            return Err(readiness_failure(
                format!(
                    "nothing wrote {}: the process behind it is still running after {}s — {}",
                    path.display(),
                    READINESS_HANG_BACKSTOP.as_secs(),
                    progress_reading(producer.id())
                ),
                diagnostics,
            ));
        }
        thread::sleep(READINESS_POLL);
    }
}

/// Whether a producer that outlasted [`READINESS_HANG_BACKSTOP`] is still doing
/// work, in the words the failure carries.
///
/// **Two readings of the same clock, because one reading answers nothing.** A
/// producer starved by an oversubscribed machine and a producer blocked on a
/// lock, a pipe that will never close, or a `SIGTTIN` stop are indistinguishable
/// by elapsed wall time and by `try_wait`, which reports a *stopped* process
/// exactly as it reports a running one — it does not pass `WUNTRACED`. They are
/// not indistinguishable by CPU: the starved one is still forking, exec'ing and
/// waiting on a real workload, and the blocked one accrues nothing at all. So
/// this samples the accrued CPU time twice and reports the pair.
///
/// It reports rather than decides. The backstop has already fired by the time
/// this is called and fires whatever comes back, including nothing — a reading
/// that cannot be taken must never turn a failed wait into a wait that parks
/// the suite, which is the failure the backstop exists to prevent.
///
/// `ps` rather than a platform call because this runs on macOS and Linux and
/// the reading is compared, never parsed: two strings from one `ps` on one
/// machine differ exactly when the counter moved. Its output format is
/// therefore free to be `MM:SS.ss` or `HH:MM:SS`. Nothing is scrubbed from its
/// environment because it is asked about a pid and reads no `GROVE_*` variable —
/// unlike the spawns in `grove_env_names`'s doc, this one cannot be steered by
/// a developer's ambient configuration into reporting something else.
fn progress_reading(pid: u32) -> String {
    let cpu = || {
        let output = std::process::Command::new("ps")
            .args(["-o", "time=", "-p", &pid.to_string()])
            .output()
            .ok()?;
        let reading = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        (!reading.is_empty()).then_some(reading)
    };
    let Some(before) = cpu() else {
        return "and its CPU time could not be read, so whether it is blocked or \
                merely starved is unmeasured here"
            .to_owned();
    };
    thread::sleep(PROGRESS_SAMPLE);
    match cpu() {
        Some(after) if after != before => format!(
            "and it burned CPU over a further {}s ({before} → {after}), so it is being starved \
             rather than blocked: suspect load on this machine, not the fixture",
            PROGRESS_SAMPLE.as_secs()
        ),
        Some(after) => format!(
            "and it burned no CPU over a further {}s (still {after}), so it is blocked rather \
             than slow: look for what it is waiting on, not for a longer deadline",
            PROGRESS_SAMPLE.as_secs()
        ),
        None => format!(
            "and it stopped being readable after reporting {before} of CPU, so it ended between \
             the two samples"
        ),
    }
}

fn readiness_failure(reason: String, diagnostics: Option<&Path>) -> String {
    match diagnostics.map(|path| fs::read_to_string(path).unwrap_or_default()) {
        Some(output) if !output.trim().is_empty() => {
            format!("{reason}. It said:\n{}", output.trim_end())
        }
        Some(_) => format!("{reason}, and said nothing."),
        None => format!("{reason}."),
    }
}

/// [`readiness`] for the ordinary caller, whose only answer to a failed wait is
/// to fail the test with what the seam already reported.
pub fn wait_for_ready(path: &Path, producer: &mut Child, diagnostics: Option<&Path>) {
    readiness(path, producer, diagnostics).unwrap_or_else(|failure| panic!("{failure}"));
}

/// Every task-kind label the shipped plugin declares — one `grove-<kind>` skill
/// each, read off `skills/looper/plugins/looper/skills/` rather than listed.
///
/// **This is where the kind set lives.** It used to be a hand-written array of
/// nineteen here, spelled out so these tests stayed honest about *which* names
/// they used while production carried its own `Kind::ALL`. `open-kind-k20`
/// deleted that enum: the machinery holds no enumeration of kinds, a kind is any
/// well-formed token, and the only thing that decides which kinds *exist* is
/// which `grove-<kind>` skills are installed. So a copy here would no longer be
/// an independent witness to anything — it would be the only list in the
/// repository, and it would be the one that went stale.
///
/// The bare `grove` directory is the shared spine every kind reads, not a kind.
///
/// **Kinds also ship in other packs.** The research kinds moved to
/// ResearchSkills at `grove-research-removal-k158`. Their labels and the
/// variables named after them still apply to `grove-llm`, so this set also
/// holds [`external_kind_labels`]: the kinds that core's kind table assigns to
/// another pack.
pub fn kind_labels() -> Vec<String> {
    let mut labels = core_kind_labels();
    labels.extend(external_kind_labels());
    labels.sort();
    labels.dedup();
    labels
}

/// The skill source of Grove's core skills: `skills/looper/plugins/looper` in
/// the Ravel repository that holds this workspace. Its `skills/` holds the
/// spine and the kinds of core, and its `conformance/` holds core's manifest.
pub fn core_source_dir() -> PathBuf {
    repo_root()
        .parent()
        .expect("the Looper lies inside the Ravel repository")
        .join("skills/looper/plugins/looper")
}

/// The labels of the kinds whose skills core ships: one `grove-<kind>`
/// directory each under the `skills/` of [`core_source_dir`].
pub fn core_kind_labels() -> Vec<String> {
    let skills = core_source_dir().join("skills");
    let mut labels: Vec<String> = std::fs::read_dir(&skills)
        .unwrap_or_else(|error| panic!("reading {}: {error}", skills.display()))
        .map(|entry| entry.expect("readable directory entry"))
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .strip_prefix("grove-")
                .map(ToOwned::to_owned)
        })
        .collect();
    labels.sort();
    assert!(
        labels.len() > 3,
        "the walk found {} `grove-<kind>` skills — a mis-scoped walk reports a \
         clean surface for the wrong reason",
        labels.len()
    );
    labels
}

/// The pack name of core in the last column of the kind table.
pub const CORE_PACK: &str = "grove";

/// One row of the kind table in the spine's `TASK-FORMAT.md`: the labels that
/// its first three columns name in code spans, and the pack that its last
/// column names.
#[derive(Debug)]
pub struct KindRow {
    pub labels: Vec<String>,
    pub pack: String,
}

/// The rows of the table under "## The kinds" in `text`. A row with other than
/// four columns panics, so a changed table shape is not read as an empty one.
pub fn kind_table(text: &str) -> Vec<KindRow> {
    let mut lines = text
        .lines()
        .skip_while(|line| line.trim() != "## The kinds");
    assert!(
        lines.next().is_some(),
        "the text has no `## The kinds` heading"
    );
    let rows: Vec<KindRow> = lines
        .skip_while(|line| !line.starts_with('|'))
        .take_while(|line| line.starts_with('|'))
        .skip(2) // the heading row and the separator row
        .map(|line| {
            let cells: Vec<&str> = line
                .trim()
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            assert_eq!(
                cells.len(),
                4,
                "a kind-table row has four columns: {line:?}"
            );
            KindRow {
                labels: cells[..3]
                    .iter()
                    .flat_map(|cell| cell.split('`').skip(1).step_by(2))
                    .map(ToOwned::to_owned)
                    .collect(),
                pack: cells[3].trim_matches('`').to_owned(),
            }
        })
        .collect();
    assert!(
        !rows.is_empty(),
        "the kind table under `## The kinds` has no rows"
    );
    rows
}

/// The labels of the kinds that the kind table assigns to a pack other than
/// core. Core cannot read another pack's skills, so the table is its only
/// record of those kinds.
pub fn external_kind_labels() -> Vec<String> {
    let path = core_source_dir().join("skills/grove/TASK-FORMAT.md");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("reading {}: {error}", path.display()));
    kind_table(&text)
        .into_iter()
        .filter(|row| row.pack != CORE_PACK)
        .flat_map(|row| row.labels)
        .collect()
}

/// The loop driver's **control channel** (self-driving-loop), scrubbed for the
/// duration of tests so a nested launch cannot signal the developer's live
/// session.
///
/// `GROVE_SIGNAL_FILE` is retired authority kept only to protect this meta-grove
/// while installed v22 binaries still drive it. New sessions carry a launch
/// directory and an executable-owned exit context. Dispatch and Ravel contexts
/// are both scrubbed beside the retired completion channels and PID handles.
/// These tests can run inside a live original-dispatch or Ravel session. Child
/// fixtures must not inherit that session's ending channel, Grove admission or
/// provider receipt. `.cargo/config.toml` independently clears the same controls
/// for Cargo-launched processes; direct test binaries rely on this helper.
pub const LOOP_CONTROL_ENV: [&str; 10] = [
    "GROVE_SIGNAL_FILE",
    "GROVE_RUN_SIGNAL_FILE",
    "GROVE_LAUNCH_DIR",
    "HARNESS_DISPATCH_EXIT_FILE",
    "HARNESS_DISPATCH_RUN_ID",
    "HARNESS_DISPATCH_STATE_DIR",
    "RAVEL_EXIT_FILE",
    "GROVE_PROVIDER_EVIDENCE",
    "GROVE_HARNESS_PID",
    "GROVE_CLAUDE_PID",
];

/// The launch-policy environment Grove no longer reads. It is scrubbed rather
/// than ignored because these fixtures assert on what a launch *does*, and this
/// repo dogfoods Grove: a developer's own ambient `GROVE_IMPL_HARNESS` must not
/// be able to make a passing run mean something different from a clean one.
/// `tests/launch.rs` owns the complementary claim — that setting these changes
/// nothing — and this list is deliberately not derived from production, since
/// production no longer names them anywhere.
const REMOVED_LAUNCH_POLICY_ENV: [&str; 6] = [
    "GROVE_HARNESS_BIN",
    "GROVE_LLM_BIN",
    "GROVE_SKILL_DIR",
    "GROVE_KILL_GRACE",
    "GROVE_KILL_GRACE_KILL",
    "GROVE_WORK_MODEL",
];

/// Harness names the removed routing lattice scoped its model variables by.
const HARNESS_NAMES: [&str; 3] = ["CLAUDE", "CODEX", "PI"];

/// The two removed routing **families**, which configured their five member
/// kinds as a group. Never leaf filename kinds — but live env-var suffixes in
/// every way a kind's was, and the ones a developer sets once and never looks
/// at again, so they are the likeliest to still be exported.
const FAMILY_LABELS: [&str; 2] = ["review", "integrate-review"];

/// Every ambient env var that once steered a launch or its side effects, plus
/// [`LOOP_CONTROL_ENV`]. Read at the **subprocess** seam and nowhere else: a
/// test scrubs each of these from a child it is about to spawn with
/// `Command::env_remove`, because a `Command` does not isolate itself from the
/// parent's ambient env just because some other vars are set explicitly.
///
/// It had a second consumer until `testing-support-env-guard-soundness-k203`:
/// an `EnvGuard` that scrubbed the *test process's own* environment through
/// `std::env::remove_var` and restored it on `Drop`. Nothing constructed it,
/// and nothing may: "in multi-threaded programs on other operating systems,
/// the only sound option is to not use `set_var` or `remove_var` at all"
/// (<https://doc.rust-lang.org/std/env/fn.set_var.html>), and every binary this
/// module compiles into runs its tests on threads libtest spawns. Isolating
/// *this* process is not on offer, so isolating a child is the whole of what
/// this list is for — see the module header.
pub fn grove_env_names() -> Vec<String> {
    let suffixes: Vec<String> = kind_labels()
        .iter()
        .map(String::as_str)
        .chain(FAMILY_LABELS.iter().copied())
        .map(|label| label.to_uppercase().replace('-', "_"))
        .collect();
    let mut names = Vec::new();
    for suffix in &suffixes {
        names.push(format!("GROVE_{suffix}_MODEL"));
        names.push(format!("GROVE_{suffix}_HARNESS"));
        for harness in HARNESS_NAMES {
            names.push(format!("GROVE_{harness}_{suffix}_MODEL"));
            names.push(format!("GROVE_HARNESS_BIN_{harness}"));
        }
    }
    names.extend(REMOVED_LAUNCH_POLICY_ENV.iter().map(|n| n.to_string()));
    names.extend(LOOP_CONTROL_ENV.iter().map(|n| n.to_string()));
    // A temporary HOME must never read or name the developer's Codex home.
    names.push("CODEX_HOME".to_owned());
    names
}

/// Stand up a **jj-native** repository at `path` — the only kind of working
/// tree Grove drives (`docs/adr/jj-is-the-only-lane.md`), and therefore the
/// fixture every verb-driving test needs before it can run a verb at all.
///
/// `git.colocate=false` is forced because ambient jj configuration may default
/// colocation on, which would silently turn every "native" fixture into a
/// colocated one and hide a `.git` Grove is supposed never to look at.
pub fn init_jj_repo(path: &Path) {
    jj(
        path,
        &["--config", "git.colocate=false", "git", "init", "."],
    );
}

/// Run `jj` in `path` with a test-local identity, so no global user
/// configuration is required, and return its trimmed stdout.
pub fn jj(path: &Path, args: &[&str]) -> String {
    let output = std::process::Command::new("jj")
        .current_dir(path)
        .args([
            "--config",
            "user.name=Grove Test",
            "--config",
            "user.email=grove-test@example.com",
        ])
        .args(args)
        .output()
        .unwrap_or_else(|error| panic!("running jj {args:?}: {error} (is jj installed?)"));
    assert!(
        output.status.success(),
        "jj {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// An empty `$HOME`, shared by every command one test binary spawns.
///
/// **Why a verb-driving test needs one at all.** A tree verb consults nothing
/// outside the working tree: no Grove configuration exists to read, and no
/// Ravel policy is asked about a kind before its leaf launches
/// (`docs/specs/harness-selection-and-execution.md`, *A refusal*). Running
/// every verb under a HOME that holds no policy is what shows that. Under the
/// developer's own HOME a verb that did read a personal file would pass on a
/// configured machine, and test the machine rather than the code.
pub fn fixture_home() -> &'static Path {
    static HOME: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    HOME.get_or_init(|| tempfile::TempDir::new().expect("fixture $HOME"))
        .path()
}

/// Write `source` as the personal Ravel configuration under `home`, at the
/// default entry of the runtime under test: `policy.ts` on 1.1 and
/// `config.rhai` on 2.0. A test that launches a session puts its configuration
/// here: the real build selects from it, and Grove reads nothing.
pub fn write_config(home: &Path, source: &str) {
    let entry = config_entry(home);
    fs::create_dir_all(entry.parent().expect("a configuration path has a parent"))
        .expect("fixture configuration dir");
    fs::write(entry, source).expect("fixture configuration");
}

/// The default configuration entry under `home` for the runtime under test.
pub fn config_entry(home: &Path) -> PathBuf {
    home.join(".config/ravel").join(runtime().config_file())
}

/// A personal configuration under `home` that runs `program` for every kind,
/// with the prompt as its one argument.
pub fn route_every_kind_to(home: &Path, program: &Path) {
    let program = program.to_str().expect("a UTF-8 fixture path");
    let mut route = ravel::Route::new("fixture-1", program, vec![ravel::Arg::Prompt]);
    route.reason = "every kind runs the fixture's command";
    write_config(home, &route.source(runtime()));
}

/// The repository root, found by walking up from this file's own package.
///
/// This module is compiled into test binaries in **three** packages —
/// `crates/grove`, `crates/grove-llm` and `crates/grove-loop` — so
/// `CARGO_MANIFEST_DIR` is not one answer any more. The workspace manifest is
/// the marker, and it is the only file in this tree that is a `Cargo.toml` with
/// a `[workspace]` table in it.
pub fn repo_root() -> PathBuf {
    let mut dir = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
    loop {
        let manifest = dir.join("Cargo.toml");
        if manifest.is_file()
            && fs::read_to_string(&manifest).is_ok_and(|body| body.contains("\n[workspace]"))
        {
            return dir;
        }
        assert!(
            dir.pop(),
            "no workspace manifest above {}",
            env!("CARGO_MANIFEST_DIR")
        );
    }
}

/// The `grove-llm` binary, for a test that drives it from a package that does
/// not build it.
///
/// `env!("CARGO_BIN_EXE_…")` only names a binary of the test's **own** package,
/// and `grove-llm` is its own package now. `cargo test --workspace` — the run
/// `docs/RELEASING.md` and `docs/preservation-baseline.md` both name — compiles
/// every target before running any test, so the file is there; a narrower run
/// gets it built here rather than a confusing *no such file*.
pub fn grove_llm() -> PathBuf {
    workspace_binary("grove-llm")
}

/// The `grove` binary, on the same terms.
pub fn grove_bin() -> PathBuf {
    workspace_binary("grove")
}

/// An explicit installed public build, copied once per test process.
pub fn installed_ravel() -> PathBuf {
    installed().executable().to_path_buf()
}

/// The configuration runtime of the build under test, from
/// `GROVE_TEST_RAVEL_RUNTIME`.
pub fn runtime() -> ravel::Runtime {
    installed().runtime()
}

fn installed() -> &'static ravel::InstalledRavel {
    static BUILD: std::sync::OnceLock<(tempfile::TempDir, ravel::InstalledRavel)> =
        std::sync::OnceLock::new();
    &BUILD
        .get_or_init(|| {
            let source = std::env::var_os("GROVE_TEST_RAVEL")
                .expect("consumer tests require GROVE_TEST_RAVEL=/absolute/installed/ravel");
            let temp = tempfile::tempdir().expect("Ravel fixture prefix");
            let build = ravel::InstalledRavel::copy_from(
                Path::new(&source),
                &temp.path().join("ravel-prefix"),
            );
            (temp, build)
        })
        .1
}

/// The argument vector of the 2.0 Rhai worker. Ravel 2.0 re-executes its own
/// binary in that internal role, as a child of the front.
pub const RHAI_WORKER: &str = "ravel-rhai-config-worker";

/// The PID of a 2.0 Rhai worker that descends from `ancestor`, if one is
/// running now. A Rhai script writes no file, so a 2.0 case that must know
/// selection has started looks for its worker in the process table.
pub fn rhai_worker_under(ancestor: u32) -> Option<u32> {
    let output = std::process::Command::new("/bin/ps")
        .args(["-A", "-o", "pid=,ppid=,command="])
        .output()
        .expect("reading the process table");
    let table: Vec<(u32, u32, String)> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let pid = words.next()?.parse().ok()?;
            let parent = words.next()?.parse().ok()?;
            Some((pid, parent, words.collect::<Vec<_>>().join(" ")))
        })
        .collect();
    let parent_of = |pid: u32| table.iter().find(|row| row.0 == pid).map(|row| row.1);
    table
        .iter()
        .filter(|(_, _, command)| command == RHAI_WORKER)
        .map(|(pid, _, _)| *pid)
        .find(|&pid| {
            let mut current = pid;
            while let Some(parent) = parent_of(current) {
                if parent == ancestor {
                    return true;
                }
                if parent <= 1 {
                    return false;
                }
                current = parent;
            }
            false
        })
}

/// Wait until a 2.0 Rhai worker under `ancestor` runs, and return its PID.
pub fn wait_for_rhai_worker(ancestor: u32, limit: Duration) -> u32 {
    let deadline = Instant::now() + limit;
    loop {
        if let Some(pid) = rhai_worker_under(ancestor) {
            return pid;
        }
        assert!(
            Instant::now() < deadline,
            "no {RHAI_WORKER} under process {ancestor} within {limit:?}"
        );
        thread::sleep(READINESS_POLL);
    }
}

pub fn ravel_path() -> std::ffi::OsString {
    let ravel = installed_ravel();
    std::env::join_paths(
        std::iter::once(ravel.parent().unwrap().to_path_buf())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .expect("fixture PATH")
}

/// Public-front entry observer: reserved controls cannot be granted to policy.
/// Each injected sentinel must be observed before delegation to the real pair.
pub fn ravel_entry_probe(bin: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(bin).unwrap();
    let file = bin.join("ravel");
    let source = installed_ravel();
    let source = format!("'{}'", source.to_str().unwrap().replace('\'', "'\\''"));
    let checks: String = LOOP_CONTROL_ENV.iter().map(|name| format!(
        "if [ \"${{{name}-}}\" = /inert-enclosing-control ]; then printf 'entry-observed:{name}\\n' >&2; exit 93; fi\n"
    )).collect();
    fs::write(&file, format!("#!/bin/sh\nif [ \"${{1-}}\" = start-session ]; then\n{checks}fi\nexec {source} \"$@\"\n")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    file
}

pub fn path_with_entry(bin: &Path) -> std::ffi::OsString {
    std::env::join_paths(
        std::iter::once(bin.to_path_buf()).chain(std::env::split_paths(&ravel_path())),
    )
    .unwrap()
}

pub fn observe_dirty_entry(probe: &Path, home: &Path) {
    for name in LOOP_CONTROL_ENV {
        let mut command = std::process::Command::new(probe);
        for control in grove_env_names() {
            command.env_remove(control);
        }
        let output = command
            .args(["start-session", "--kind=impl", "--prompt=control"])
            .env("HOME", home)
            .env(name, "/inert-enclosing-control")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(93), "{name}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(&format!("entry-observed:{name}")),
            "{name}: {output:?}"
        );
    }
}

/// A workspace binary, found without depending on Cargo's build-directory layout.
///
/// Cargo uplifts each binary to `<target>/<profile>/<name>`. The test
/// executable sits somewhere below that profile directory, and where it sits
/// changed: Cargo 1.100 moved it from `<profile>/deps/` to
/// `<profile>/build/<package>/<hash>/out/`. Cargo states that the new layout
/// "is not a stable interface and is subject to change".
/// <https://doc.rust-lang.org/nightly/cargo/CHANGELOG.html#cargo-1100-2026-11-12>
///
/// So the first stage tries every ancestor of the test executable, nearest
/// first. It needs no subprocess, and it keeps the profile of the test run.
/// If no ancestor holds the binary, the second stage asks Cargo, which is the
/// route that changelog entry recommends.
fn workspace_binary(name: &str) -> PathBuf {
    let exe = std::env::current_exe().expect("a running test has a path");
    exe.ancestors()
        .skip(1)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| cargo_built_binary(name))
}

/// Build `name` and return the path that Cargo's JSON messages give for it.
///
/// This stage covers a binary that a narrow test run did not build. It also
/// covers a `build.build-dir` outside the target directory. There, no ancestor
/// of the test executable is the profile directory.
/// <https://doc.rust-lang.org/cargo/reference/external-tools.html#artifact-messages>
pub fn cargo_built_binary(name: &str) -> PathBuf {
    let output = std::process::Command::new(env!("CARGO"))
        .args(["build", "--quiet", "--message-format=json", "-p", name])
        .args(["--bin", name])
        .current_dir(repo_root())
        .stderr(std::process::Stdio::inherit())
        .output()
        .unwrap_or_else(|error| panic!("building {name}: {error}"));
    assert!(output.status.success(), "building {name} failed");
    let messages = String::from_utf8_lossy(&output.stdout);
    let binary = messages
        .lines()
        .filter(|line| line.contains(r#""reason":"compiler-artifact""#))
        .filter_map(|line| json_string_field(line, "executable"))
        .map(PathBuf::from)
        .find(|path| path.file_name() == Some(name.as_ref()))
        .unwrap_or_else(|| panic!("Cargo reported no executable for {name}"));
    assert!(binary.is_file(), "{} was not built", binary.display());
    binary
}

/// The value of a string field in one line of Cargo's JSON output.
///
/// The test packages share no JSON parser, so this reads only the one field
/// it needs. It refuses a value with an escape sequence rather than guess its
/// meaning.
fn json_string_field(line: &str, field: &str) -> Option<String> {
    let start = line.find(&format!(r#""{field}":""#))? + field.len() + 4;
    let value = &line[start..start + line[start..].find('"')?];
    assert!(
        !value.contains('\\'),
        "Cargo reported an escaped {field} path: {value}"
    );
    Some(value.to_owned())
}

/// Every Rust source file grove itself ships, as `(repo-relative path, body)`.
///
/// **Grove's source is five packages under `crates/`**, and no repository-root
/// `src/` at all: `loop-crate-verbs-k21` split the tree and its verbs into
/// `crates/grove-loop` and the agent CLI into `crates/grove-llm`, and
/// `loop-crate-driver-k22` took the driver after them and left the human binary
/// at `crates/grove`. A sweep anchored on one `src/` would report a clean tree
/// because it stopped looking — and a sweep that merely *kept* a stale root
/// entry would too, silently, since a directory that is not there is skipped
/// rather than refused. Hence the enumeration below is the member list, and the
/// size floor at the foot of this function is what makes a shortened one fail.
/// `crates/ordinal-fs-tree` is excluded deliberately and is the one exclusion:
/// it is the **store**, and the claims these sweeps make — *the store's lock is
/// taken from exactly one module*, *nothing grove locks for itself ever waits* —
/// are claims about grove's side of that seam. The store owns the lock and
/// blocks on it by design.
pub fn grove_sources() -> Vec<(String, String)> {
    let root = repo_root();
    let mut roots = Vec::new();
    for member in ["grove", "grove-llm", "grove-loop", "jj-workspace"] {
        let member_src = root.join("crates").join(member).join("src");
        assert!(
            member_src.is_dir(),
            "{} is not a directory — the member list has gone stale, and a stale \
             entry narrows this sweep silently",
            member_src.display()
        );
        roots.push(member_src);
    }
    let mut found = Vec::new();
    while let Some(path) = roots.pop() {
        if path.is_dir() {
            roots.extend(
                fs::read_dir(&path)
                    .unwrap_or_else(|error| panic!("reading {}: {error}", path.display()))
                    .map(|entry| entry.expect("a readable directory entry").path()),
            );
            continue;
        }
        if path.extension().and_then(|extension| extension.to_str()) != Some("rs") {
            continue;
        }
        let relative = path
            .strip_prefix(&root)
            .expect("a path under the repository root")
            .display()
            .to_string();
        let body = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("reading {}: {error}", path.display()));
        found.push((relative, body));
    }
    assert!(
        found.len() > 8,
        "the walk found {} source files — a mis-scoped walk reports a clean \
         surface for the wrong reason",
        found.len()
    );
    found.sort();
    found
}
