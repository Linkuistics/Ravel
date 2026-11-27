# lua-routing-k20

## Goal

Implement Lua routing beside Rhai, as the specs `lua-configuration` and
`configuration-evaluation` state it. A `config.lua` routes every kind that a
`config.rhai` can route.

## Context

- The specs `launcher/docs/specs/lua-configuration.md`,
  `launcher/docs/specs/configuration-evaluation.md` and
  `launcher/docs/specs/rhai-configuration.md`, and the decision records that
  `configuration-contract-k19` reworked.
- The findings of the review `configuration-contract-k36`, in
  `launcher/docs/design/lua-configuration/review-findings.md`, with the Rhai
  reference inventory beside it. The integration `configuration-contract-k37`
  fixed the specs, and its running log gives the reason for each fix.
- The survey `launcher/docs/research/lua-runtime-a.md`, section on the lua-routing
  implementation.

## Done when

- Ravel embeds the pinned Lua, and the build needs no separate Lua
  installation.
- The worker evaluates `config.lua` with the specified libraries, host calls,
  modules, bounds, cancellation and termination.
- The rule for a directory with both scripts works as specified.
- The Rhai module is separate from the Lua module and from the rest of Ravel.
  The Rhai tests pass unchanged.
- Tests at the command-line seam cover discovery, conflicts, host calls,
  modules, invalid values and errors. Others cover bounds, cancellation,
  protected paths and a script that runs a harness.
- A test at the command-line seam routes a kind by a model's answer. A fake
  harness gives the answer. The test covers a valid answer, an invalid answer
  and a timeout, as the spec states.
- Harness routes build their command lines through the adapters for Claude
  Code, Codex and Gemini CLI. Fakes at the command-line seam record each form.
- The language registry is the one place outside the Rhai module that names
  Rhai. The isolation check exists and passes, with its positive control.
- The third-party notices include the Lua runtime and its bindings, with the
  check for the line "Lua.org, PUC-Rio".
- The book is not this leaf's. The root leaf `book` revises it.

## Notes

- If the work is larger than one session, finish a working slice first. A
  likely first slice is evaluation and routing. Bounds and cancellation can
  follow in a sibling.
- Code comments cite sections of `configuration-evaluation.md` that moved to
  `rhai-configuration.md`, such as *The Rhai worker*. Fix each citation when
  the module split moves its code.
- The integration added scenarios to `lua-configuration`. They cover a
  finaliser, a joined prompt argument, a comma in a directory on Gemini CLI and
  the deadline of a decision's run. They bind like every other scenario.
- Groups C and F of the Rhai reference inventory name build and check settings
  outside the explicit removal list. The isolation check covers them too.
- The specs `result-job-completion` and `skill-discovery` still describe the
  Rhai path as the only one. Fix the routing statements of
  `result-job-completion` when the code serves both languages.
  `skill-contract-k22` reworks `skill-discovery`.
