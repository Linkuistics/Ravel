# rhai-isolation-unit-tests-k44

## Goal

Make the unit tests embedded under `launcher/crates/ravel/src/` name no Rhai.
They drive the shared supervision through the real Rhai worker today. Move
them to the Lua worker, so that they survive the removal of Rhai.

## Context

- `rhai-isolation-check-k42` added the isolation check and the pending list.
  This leaf owns the group `# rhai-isolation-unit-tests` of
  `launcher/scripts/rhai-isolation.pending`.
- The files are `worker_admission_tests.rs`, `partial_acquisition_tests.rs`,
  `worker/native_tests.rs` and `native_entry_tests.rs`.
- `lua-isolation-k40` gave these tests to this work, in its running log,
  because a move to the Lua worker changes their timing fixtures.

## Done when

- No file of the group names Rhai, and the group is gone from the pending
  list. `task rhai:isolation` passes.
- Each test keeps the case it proves: the same fault, the same timing bound
  and the same assertion on the supervision.
- The Rhai tests pass unchanged with the feature on, and `task check` passes.

## Notes

- The fixtures reach into the Rhai module:
  `languages::rhai_worker::fixtures::{install_role, use_executable,
  assert_owner_diagnostics}` and the constants `PROTOCOL`, `BUILD_ID` and
  `RHAI_VERSION` in a hand-written `hello` frame.
- `install_role` runs the ignored test
  `languages::rhai_worker::role::tests::role_fixture`. The Lua worker has no
  such fixture yet. `use_executable` already lives in
  `config_worker/fixtures.rs`.
- The scripts use `debug("owner stderr")`, `sleep(600)` and an endless
  `loop { print(...) }`. The Lua environment has `print` only. It has no
  write to standard error and no `sleep`, and an endless loop reaches the
  instruction bound before a deadline. Decide how a Lua fixture waits for the
  deadline and writes to standard error. Prefer a test seam to a new feature
  of the Lua contract, because the Lua contract is the owner's.
- `assert_owner_diagnostics` accepts the source position that Rhai `debug`
  adds. A Lua form needs its own expected line.
- `.config/nextest.toml` gives the whole run to
  `test(worker_reap_admission) | test(partial_acquisition_cleanup)`. Keep that
  if the timing still needs it.
