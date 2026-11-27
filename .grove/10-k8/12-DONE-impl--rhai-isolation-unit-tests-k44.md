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

## Decisions (running log)

- **Run every launcher command through `mise exec --`.** The session shell
  held `RUSTUP_TOOLCHAIN=1.100.0`, and `launcher/mise.toml` pins 1.99.1. Cargo
  1.100 puts a test executable under `target/debug/build/<pkg>/<hash>/out/`.
  So the tests that count the parents of `current_exe` failed before any
  change: six no-fault cases and every native entry case. On 1.99.1 the
  baseline passed: 124 unit cases and the whole `task test:native-entry`.
- **The Lua worker gets a role fixture.** The ignored test
  `lua_worker::role::tests::role_fixture` calls the real `serve`. The new
  module `lua_worker/fixtures.rs` writes the role script, holds the owner's
  bodies and builds a Lua entry. It replaces `rhai_worker/fixtures.rs`, which
  then had no user, so this leaf deleted it. No Rhai test changed.
- **The role script writes the owner's line to standard error.** The Lua
  contract has no write to standard error, and it is the owner's. So the
  script writes `owner stderr` and then `exec`s the role. The line comes from
  the worker's own process and stream, which the supervision reads. The
  expected line is exact, because the script adds no source position.
- **A pattern that never yields holds the worker past the deadline.** The
  timeout body calls `string.find` with 40 optional repeats, as
  `tests/lua_bounds.rs` does. The matcher runs inside one C function, so the
  instruction bound never applies, and the kill after the close stops it. The
  deadline stays 1000 ms.
- **The overflow body prints until the front stops the worker.** 4,033 lines
  of 65 bytes pass the output bound of 262,144 bytes. That is far below the
  instruction bound of 100,000,000.
- **Each route is a function, so it runs after the load phase.** A selection
  becomes `ravel.json_parse` of its fields without `status`, and a refusal
  becomes `ravel.refuse`. `print("owner stdout")` runs in the load phase, as
  the Rhai top level did. The fake workers send the Lua `hello`.
- **The nextest override stays.** The admission and cleanup cases still
  measure a deadline of one second, so they keep the whole run's slots.
- **The moved tests pass case by case.** On 1.99.1, the same 124 unit cases
  pass as in the baseline, with the 29 cases of `lua_worker`, and the whole
  `task test:native-entry` passes. The logs show `bin/lua-role` and the exact
  owner line. Two mutants fail as named. A role script without the owner line
  fails the refusal and timeout cases with "owner stderr lost". A short
  pattern ends the timeout case as `selection_abstained`. The unit tests also
  pass clippy without the feature `rhai`. `task check` passed with 812 tests,
  and `task rhai:isolation` passed with 8 files pending.
- **The book's stale pages stay with the book leaf.** By L102, this leaf ran
  `docs:excerpts` and `docs:examples`, because it deleted a tracked file. Eight
  excerpts of chapter 8 and one remedy example fail. None quotes a file of
  this leaf, and earlier leaves made each change. L103 records the lesson of
  the rejected comment.
- **No adversarial review is cut for this slice.** The change moves test
  fixtures and is easy to reverse. This session saw each new assertion fail
  on a mutant.
