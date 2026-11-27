# rhai-isolation-mixed-tests-k45

## Goal

Make the mixed integration tests and their support module name no Rhai. Then
finish the isolation: delete the pending list, so that the check lists only
the registry, the documentation and the changelog.

## Context

- `rhai-isolation-check-k42` added the isolation check and the pending list.
  This leaf owns the group `# rhai-isolation-mixed-tests` of
  `launcher/scripts/rhai-isolation.pending`, and the final acceptance of the
  original leaf.
- The files are `tests/cli.rs`, `tests/config_diagnostics.rs`,
  `tests/hostile.rs`, `tests/skills_bounds.rs`, `tests/skills_default.rs`,
  `tests/skills_launch.rs`, `tests/skills_lifetime.rs` and
  `tests/support/mod.rs`, under `launcher/crates/ravel/`.
- `tests/rhai_coexistence.rs` shows the pattern of a moved Rhai case: k42
  moved the conflict test of both default entries there from
  `lua_routing.rs`.

## Done when

- A Taskfile task lists every file outside the Rhai module that names Rhai.
  Only the registry, the documentation and the changelog appear, and the
  check passes.
- `scripts/rhai-isolation.pending` is gone, with its support in
  `rhai-isolation.sh` and its cases in `rhai-isolation.test.sh`. The
  positive control still fails when the module is missing from the scan.
- The shared acceptance coverage of the mixed tests remains. A Rhai case moves
  into a Rhai test, or it becomes a Lua case.
- The Rhai tests pass unchanged with the feature on, and `task check` passes.

## Notes

- `tests/support/mod.rs` declares `pub mod rhai;`, and the Rhai tests import
  `support::rhai::…`. A shared declaration names Rhai, so the Rhai tests need
  another way to reach their helpers. Keep each assertion of a Rhai test as it
  is.
- `tests/cli.rs` uses `rhai::gone`. `support::gone` is the shared form.
- The hostile tests run an endless loop to the Rhai operations bound, which
  is why `Cargo.toml` optimises the `rhai` package in a module region.
- The build without Rhai and its Lua tests belong to
  `configuration-parity-k21`, which follows this leaf.
