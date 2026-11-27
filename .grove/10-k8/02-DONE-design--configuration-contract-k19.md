# configuration-contract-k19

## Goal

Design the Lua configuration contract for routing. Rework the spec
`configuration-evaluation` and the decision record
`configuration-script-uses-rhai` for a 2.x release that reads Lua and Rhai.

## Context

- The survey `launcher/docs/research/lua-runtime-a.md`.
- The owner's reactions in the running log of `configuration-experience-k7`.
- The running log of `plan-k1`, Topic 3, holds the owner's words on modular
  configuration.

## Done when

The spec and the decision records settle each item below.

- The pinned Lua runtime and bindings, with the reason against each rejected
  candidate.
- The module contract for routing: what a script returns, its version, how it
  refuses, and how it loads reusable local modules.
- The libraries that a script can use, and the host facilities that stay:
  measured reads, JSON, environment grants, discovery and a harness run.
- The conversion of arrays, maps, empty tables, `nil` and JSON `null`, and the
  error for an invalid or misspelt field.
- The worker, its bounds, its cancellation and its termination inside a native
  call. An embedded runtime is not treated as a sandbox.
- The rule when `config.lua` and `config.rhai` both exist. It never selects the
  wrong script in silence.
- The one place that registers a configuration language. Removing Rhai later
  deletes its module and its tests, and changes only that place.
- A table-oriented example and a programmable example.
- A kind whose provider, model and effort a model chooses, through a harness
  run. The contract states what the model reads, how Ravel checks its answer,
  and what happens on a timeout, an invalid answer or an exhausted budget.
  Static inspection and the evaluated preview show such a kind. The owner's
  words are in the running log of `configuration-experience-k7`.

## Notes

- Leave skill selection to `skill-contract`. Make the routing contract
  extensible for selection fields, and say how.
- The owner agrees the contract before this leaf retires. It is an agreement
  point, so record the owner's restatement.
- The spec is load-bearing for the whole product. Cut a `review-design`
  sibling as the last act, unless the session finds a reason against it and
  records that reason.

## Decisions (running log)

- **The working surface is a set of Mermaid views.** They are in
  `launcher/docs/design/lua-configuration/`, served with the bundled viewer.
  The session read the mock-ups of `configuration-experience-k7` from their
  scratch file. That file translates the owner's `config.rhai`, so nothing
  from it enters the repository.
- **The owner settled four trade-offs on 2026-11-27.** The session asked each
  question with a recommendation, and the owner chose every recommendation:
  - **Lua 5.5.1.** Ravel embeds PUC Lua 5.5.1 through `mlua` with vendored
    source. Lua 5.4.9 is rejected, because Lua.org makes no further 5.4
    release. Ravel adds a shim for `getrandom` at the glibc 2.17 floor.
  - **Ravel's harness adapters build the command line.** A harness route
    names a harness entry, a provider, a model and an effort. Ravel's adapter
    for Claude Code, Codex or Gemini CLI writes the flags and the prompt. Any
    other program uses a command route, with its own program and args. A
    renamed harness flag therefore needs a Ravel release. This reverses the
    2.0 rule that Ravel builds no argument specific to a harness, for routes.
  - **Harness options are verbatim args.** A route carries options such as
    the Codex approval flags in `args`. Ravel passes them unchanged, before
    the prompt, and checks nothing in them.
  - **A route reuses a base in its list part.** In `{ opus, effort = "high" }`,
    a field that the route writes itself replaces the field of its base. Two
    bases that set the same field refuse, so no order settles a collision.
- **The specs and records state the whole contract.** The split puts the
  shared rules in `configuration-evaluation`, the Lua contract in the new
  `lua-configuration` and the frozen Rhai 2.0 rules in the new
  `rhai-configuration`. The later major then deletes Rhai's specification
  whole. The record `configuration-script-uses-rhai` becomes
  `the-configuration-script-uses-lua`, and the new record
  `ravel-builds-the-command-line-of-a-supported-harness` holds the adapter
  choice. The session reworked `configuration-evaluation-precedes-the-launch`
  and `a-configuration-script-asks-a-model-through-a-harness-run` in place.
- **The owner agreed the contract on 2026-11-27.** The session summarised the
  configuration table, routes, strictness, the worker, the model-chosen route
  and the coexistence with Rhai. It named the cost of a Ravel release for a
  renamed harness option. The owner wrote:

  <!-- tc: off because the owner's words are quoted verbatim -->
  > I agree with this - the lua provides values, and ravel adapts them to the
  > harness
  <!-- tc: on -->

  That sentence is the owner's restatement of the agreement point.
- **The review comes before the implementation.** The session inserted
  `configuration-contract-k36`, a `review-design` leaf, ahead of
  `lua-routing-k20`. The specs are load-bearing for the whole product, and an
  independent read should challenge them before code builds on them. The
  launch carried no provider evidence, so the review has no `**Creator:**`
  line. The session also aligned `lua-routing-k20` with the agreed contract:
  the adapters, the isolation check and the citations that the split moved.
