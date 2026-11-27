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

- A Taskfile task lists every file outside the Rhai module that names Rhai.
  Only the registry, the documentation and the changelog appear, and the
  check passes.
- The positive control of the check is the Rhai module itself. The control
  fails when the module is missing from the scan.
- The unit tests embedded under `src/` name no Rhai outside the Rhai
  module. Examples are `worker_admission_tests.rs`,
  `partial_acquisition_tests.rs`, `worker/native_tests.rs`,
  `native_entry_tests.rs` and the test modules of `run.rs`, `settings.rs`
  and `config_worker`. They drive the shared supervision through the Rhai
  worker today.
- The shared acceptance coverage of the mixed tests remains. A Rhai case
  moves into a Rhai test, or it becomes a Lua case.
- The Rhai tests pass unchanged with the feature on.

## Notes

- The shared manifests `Cargo.toml`, `Cargo.lock`, `Taskfile.yml`,
  `about.toml` and `.config/nextest.toml` hold Rhai-module lines beside
  shared lines. The check needs a rule for those lines that a later removal
  can follow.
- The build without Rhai and its Lua tests belong to
  `configuration-parity-k21`.
