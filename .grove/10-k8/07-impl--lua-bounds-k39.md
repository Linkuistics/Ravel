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
