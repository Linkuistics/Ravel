# lua-bounds-k39

## Goal

Prove the bounds, the cancellation and the protected paths of a Lua
evaluation at the command-line seam, with a firing control for each hostile
class. Add the Lua engine tests that the spec's *Test seams* names.

## Context

- The first slice `lua-routing-k20` built the Lua worker, its global hook, its
  heap bound and its uncatchable end in `lua_worker/link.rs`. Its tests in
  `launcher/crates/ravel/tests/lua_routing.rs` already cover an endless loop in
  `pcall`, in a coroutine and in a `__close` handler, a `__gc` field at
  `setmetatable`, and memory grown inside `pcall`.
- `launcher/docs/specs/lua-configuration.md`, requirement *Bounds that a
  script cannot catch*, and the shared spec's *Cancellation and deadlines* and
  requirement *Deadlines and cancellation stop the evaluation*.
- Protected paths are the overlap checks of
  `launcher/docs/specs/skill-discovery.md`. A skill source refuses as
  `skill_access_unavailable` when it overlaps a protected path: the
  configuration directory, the settings file, the skill cache or a result
  channel. The Rhai tests in
  `tests/skills_*.rs` show the form.

## Done when

- A finaliser added after `setmetatable` never runs, and the route launches
  before the deadline, as the scenario *A finaliser added later* states.
- A `string.find` with a pattern that takes exponential time ends as
  `selection_timeout`, exit 124, within the deadline and its teardown bound.
- A signal during a Lua evaluation cancels it as the shared spec states, and
  the worker is gone. Ravel stops a stalled harness run of a Lua
  evaluation, with its descendants.
- A skill source that overlaps a protected path refuses with a Lua entry as
  it does with a Rhai entry.
- Each hostile class has a firing control that fails when its safeguard is
  removed, such as the global hook replaced by a per-thread hook.
- Engine tests cover the converter, the merge of base routes and the field
  checks, beside the command-line tests.

## Notes

- The tests that measure wall time take the whole run's slots in
  `launcher/.config/nextest.toml`, as the Rhai limit tests do.

## Decisions (running log)

- **A firing control here is a mutant that a named test kills.** The
  repository's checks already do this: `scripts/excerpts.test.sh mutants`
  removes one safeguard at a time in a scratch copy and expects a named control
  to fail. A new script does the same for the Lua bounds. It copies the
  launcher's sources to a temporary directory, applies one source change, and
  expects the named test of `lua_bounds` to fail. A Taskfile task runs it. It
  is opt-in, because each mutant rebuilds the `ravel` crate. Each test also
  keeps an in-test control, as the Rhai limit tests do: the same shape with a
  harmless amount launches the route.
- **The hostile tests move into one binary, `lua_bounds`.** The four hostile
  tests of `lua_routing` join the new ones, each with its control. The binary
  also holds the cancellation tests and the protected paths with a Lua entry.
  So one nextest filter names every test that the mutants and the wall-clock
  slots need.
- **The class "a finaliser added later" has its safeguard in Lua itself.**
  Lua 5.5.1 marks an object for finalisation only inside `lua_setmetatable`
  (`lapi.c`, `luaC_checkfinalizer` in `lgc.c`). Ravel's `setmetatable` refuses
  every call whose metatable holds `__gc`. That includes a second call after a
  script adds the field. The test's firing control is a weak table. It proves
  that the collector freed the dropped table, so the finaliser had its chance
  and did not run. A second control calls `setmetatable` again after the field
  is added, and that call refuses.
- **The global hook is the safeguard of the coroutine class.** In `mlua`
  0.12.3, a coroutine inherits a per-thread hook from C Lua, but `hook_proc`
  finds no callback for the new thread and removes the hook
  (`src/state/raw.rs`). The mutant `set_global_hook` to `set_hook` therefore
  leaves a coroutine loop unbounded.
- **A command route refuses `directories` as an unknown field.** The engine
  tests found that `check` matched the field name before it tested the field
  against the fields of the route kind. So a command route accepted
  `directories`, which the spec gives only to a harness route. `check` now
  tests each field against the fields of its kind first.
- **A route's own field does not settle a collision between its bases.** The
  owner agreed on 2026-11-27 that two bases that set the same field refuse,
  so that no order settles a collision. The code refused that way, but its
  remedy told the owner to set the field in the route itself, which still
  refuses. The remedy now says to remove the field from one base. The spec
  states the interaction of rules 2 and 3 in *Base routes*.
- **Missing required fields refuse in a fixed order, not by name.** A harness
  route reports `harness`, then `provider`, then `model`. The spec's rule on
  the order of names covers the fields that a table holds. The fixed order of
  the required fields is equally the same on every run, so the code stays.
- **Each mutant dies against its named test.** The run of
  `task test:lua-bounds:mutants` on 2026-11-27 killed six of six. Each named
  test passed against the unmutated copy first. The digests of the script,
  the three mutated sources, the tests and `nextest.toml` matched before and
  after the run. The per-thread hook and the admitted finaliser ended at the 30-second
  deadline. The catchable instruction breach let both routes launch. The
  catchable heap breach aborted the worker. The late deadline took 20 seconds.
- **A message that names the Rhai worker for a Lua worker goes to
  `lua-isolation-k40`.** The heap mutant showed that `worker.rs` reports
  "the Rhai worker ended without a result" when the Lua worker dies. That
  shared code still names Rhai, which is the isolation leaf's work.
