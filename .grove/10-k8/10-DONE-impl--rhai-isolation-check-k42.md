# rhai-isolation-check-k42

## Goal

Add the isolation check of the shared spec's *The configuration languages*,
and make it pass. Move each Rhai reference outside the Rhai module into that
module, or make it name no language.

## Context

- `lua-isolation-k40` isolated the shared Rust source under `src/` and put the
  Rhai module behind the build feature `rhai`. Its running log states what
  the module holds.
- `launcher/docs/design/lua-configuration/rhai-reference-inventory.md` lists
  every tracked file that named Rhai at the design review. Groups C, E, F and
  G hold the files that remain. Examples are the mixed tests `cli.rs`,
  `hostile.rs` and `skills_*.rs`, `tests/support/mod.rs`, the equivalence
  fixtures, `.config/nextest.toml`, `build.rs` and the smoke and release
  scripts.
- The spec defines the Rhai module: the Rhai source, its tests, its examples
  and its Taskfile tasks. It also holds the build feature with its dependency
  pin, the notice entry and the Rhai configuration specification.

## Done when

This leaf is the first slice of a flat split. The running log states it.

- The Taskfile task `rhai:isolation` lists every file outside the Rhai module
  that names Rhai, with its class. Its rules cover the shared manifests and
  `Cargo.lock`, and the spec states them. It passes, and it reports the files
  that the siblings migrate as pending. `task check` runs it.
- The positive control of the check is the Rhai module itself. The control
  fails when the module is missing from the scan, and
  `rhai-isolation.test.sh` shows each control fail.
- The shared manifests mark each line of the module. `build.rs`, `run.rs`,
  `settings.rs`, `lua_routing.rs` and `lua_decision.rs` name no Rhai.
- The Rhai tests pass unchanged with the feature on.

The siblings own the other original criteria. `rhai-isolation-scripts-k43`
owns the scripts. `rhai-isolation-unit-tests-k44` owns the unit tests embedded
under `src/`. `rhai-isolation-mixed-tests-k45` owns the mixed tests and the
final list of only the registry, the documentation and the changelog.

## Notes

- The shared manifests `Cargo.toml`, `Cargo.lock`, `Taskfile.yml`,
  `about.toml` and `.config/nextest.toml` hold Rhai-module lines beside
  shared lines. The check needs a rule for those lines that a later removal
  can follow.
- The build without Rhai and its Lua tests belong to
  `configuration-parity-k21`.

## Decisions (running log)

- **This leaf splits flat into four siblings.** About 30 files still name
  Rhai outside the module. The six embedded unit-test files alone hold about
  6,000 lines. They also use two things that the Lua worker does not offer: a
  write to standard error and a `sleep`. So the migration needs more than one
  session. This leaf keeps the check, its rules, its controls, the marks in
  the shared manifests and the small shared files. `rhai-isolation-scripts`
  takes the smoke, release and example scripts with their fixture pages.
  `rhai-isolation-unit-tests` takes the unit tests embedded under `src/`.
  `rhai-isolation-mixed-tests` takes the mixed integration tests and their
  support module, and it owns the final acceptance. The siblings share this
  node's purpose and context, so they are flat leaves, not a node.
- **A pending list keeps the check green during the migration.** The check
  reads `scripts/rhai-isolation.pending`. A listed file that names Rhai is
  reported as pending and does not fail the check. A listed file that names
  no Rhai fails the check, so the list can only shrink. The last sibling
  deletes the list and the support for it.
- **A path list names the module.** `scripts/rhai-module.paths` holds one
  bash pattern per path of the module, and its header lists the steps of the
  removal. The check, its test, the pending list and the path list all match
  `scripts/rhai-*`, so they are Taskfile tasks of the module and leave with
  it.
- **Marks fence the module's lines in five shared manifests.** The lines lie
  between `# rhai-module: begin` and `# rhai-module: end` in `Cargo.toml`,
  `crates/ravel/Cargo.toml`, `about.toml`, `Taskfile.yml` and
  `.config/nextest.toml`. The check honours the marks in those five files
  only, so a source file cannot hide a reference in a region. The removal
  deletes each region with its marks.
- **`Cargo.lock` has its own rule.** It names Rhai only in the `name` line of
  a Rhai crate's package entry and in dependency entries that name a Rhai
  crate. Cargo writes the lock, so the removal regenerates it.
- **The positive control counts content only.** The first run used BSD
  `grep -Z`, which means "decompress" on macOS, so the content scan found
  nothing. The control still passed, because it counted module paths that
  name Rhai. Now the control counts module files whose content names Rhai,
  and each pattern of the path list must match a file. The test blinds grep
  with a fake on `PATH` and sees the control fail.
- **The design views of 2.0 stay documentation.** The spec names the Rhai
  configuration specification as part of the module, but not
  `docs/design/rhai-configuration/`. The Taskfile task that serves those views
  is in a module region.
- **The conflict test of both default entries moved to
  `tests/rhai_coexistence.rs`.** A conflict needs two evaluated languages, so
  no Lua case can prove it. No existing Rhai test changed.
- **`task check` runs the check from a Taskfile region.** `scripts/check.sh` is
  shared, so it cannot name the script. The Taskfile runs the test and then
  the check with `--quiet` before `check.sh`. The task `rhai:isolation` prints
  the whole list.
- **No adversarial review is cut for this slice.** The check is tooling that
  is easy to reverse, and its own test shows each rule and each control fail
  against a broken tree. Two mutants of the check also fail that test. The
  full `task check` passed: 812 tests, with the Rhai tests unchanged.
