# lua-decision-k38

## Goal

Implement `ravel.decide`, the kind that a model routes, as
`launcher/docs/specs/lua-configuration.md` states in *A kind that a model
routes*. Prove the headless forms of the three adapters through a script that
runs a harness.

## Context

- The first slice `lua-routing-k20` built the Lua worker in
  `launcher/crates/ravel/src/lua_worker/`. Its running log gives the shape.
  `ravel.run_harness`, `ravel.headless_args` and `adapters::headless` exist,
  but no command-line test covers them yet.
- A decision is a route value. `engine::run` resolves route values, and
  `routes::config` checks every fixed route value at load. Both need the
  decision form. `routes::too_deep` and the reason of a route show where a
  decision adds the deciding model and the chosen entry.
- The command-line seam and its fakes are in
  `launcher/crates/ravel/tests/lua_routing.rs` and `tests/support/lua.rs`. A
  recording fake records each argument and its standard input.

## Done when

- `ravel.decide { … }` checks its fields at load and returns a decision. The
  check of the configuration table also checks a fixed decision.
- The run follows the steps of the spec. It reads `ravel.remaining()` once and
  computes the deadline `min(timeoutMs, ms − reserve)`. It runs through
  `ravel.headless_args`, removes a code fence from the answer and checks the
  answer against the menu.
- Every outcome of the spec's table gives the fallback, or refuses as
  `decision_failed` with a remedy that names the outcome and the setting.
- The notice adds the kind, the outcome and the chosen name. No question,
  task, answer or reason of the model reaches a notice or a log.
- Tests at the command-line seam cover every scenario of the requirement *A
  kind that a model routes*. A fake deciding harness prints a scripted answer. The timeout case shows that the process group is gone.
- Fakes for Claude Code, Codex and Gemini CLI record the headless form of a
  harness run that a script makes with `ravel.headless_args`.

## Notes

- The default `budgets.harnessRuns` is 0, so most tests raise it in settings.
- The reserve is the kill-grace of the runner, `run::ESCALATION.kill_grace`,
  and one second.

## Decisions (running log)

- **A malformed argument to `ravel.decide` ends the evaluation as
  `host_request_invalid`.** The spec's rule for every function of `ravel`
  says so, and `ravel.refuse` already follows it. The report names
  `ravel.decide`, the field path, such as `choose.quick.route.efort`, and the
  line of the call. A fixed decision is called in the load phase, so its
  mistake refuses every kind there.
- **A decision is a sealed, empty table with a checked snapshot behind it.**
  `ravel.decide` merges and checks `ask` and each menu route when it is called,
  and it keeps the results as JSON in the worker. A later change to a shared
  base table therefore cannot change a decision. The check of the
  configuration table accepts a decision only when this evaluation made it.
- **The `ask` route needs an entry with an adapter when the decision runs.**
  A missing entry, an entry without an adapter or a route that the adapter
  cannot write refuses as `route_unsupported`, with or without a fallback.
  It is the owner's mistake, as it is for an ordinary harness route at the
  launch, and not an outcome of the run. Ravel checks it only after the budget
  and the time, because the steps of the spec run no adapter before step 3.
- **A menu route keeps a reason that the owner wrote.** Ravel writes the reason
  only when the route has none, as for every other route. The `decision`
  member of the notice reports the outcome in every case.
- **The notice gains `decision` for a Lua evaluation only.** It is the kind,
  the outcome and the chosen name, or `null`. A Rhai notice stays as in 2.0.
  The move of the Lua notice to schema version 3 belongs to
  `lua-isolation-k40`, which owns the notices.
- **A worker failure can carry its own remedy.** `decision_failed` and
  `route_unsupported` need a remedy that depends on the outcome or on the
  adapter. `ScriptFailure` gains an optional `remedy`, which the frame writes
  only when it is set, so a Rhai frame does not change.
