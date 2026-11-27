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

This leaf is the first slice, evaluation and routing. The running log gives
the reason for the split.

- Ravel embeds the pinned Lua 5.5.1 through `mlua` 0.12.3, and the build
  needs no separate Lua installation.
- The shared worker code is in `config_worker`, apart from the Rhai module.
  The Rhai tests pass, except for two assertions that the 2.x discovery rule
  changes, as the running log states.
- The language registry drives entry discovery, and the rule for a
  directory with both scripts works as specified.
- The Lua worker evaluates `config.lua` with the specified libraries, host
  calls, modules, instruction bound, heap bound and uncatchable end.
- Route tables, base routes, functions, refusals, `otherwise` and
  `load_context` route a kind, with strict fields and strict conversion.
- The adapters for Claude Code, Codex and Gemini CLI build the interactive
  command line of a harness route. Fakes at the command-line seam record each
  form.
- Tests at the command-line seam cover discovery, conflicts, host calls,
  modules, invalid values and errors.
- The other obligations of the original goal have owners. `lua-decision-k38`
  takes the decision of a model and the headless forms. `lua-bounds-k39`
  takes the remaining bounds, cancellation and protected paths.
  `lua-isolation-k40` takes the isolation check, the notices, the GNU/Linux
  link and the examples. The book is not this node's: the root leaf `book`
  revises it.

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

## Decisions (running log)

- **This leaf is the first slice: Lua evaluation and table routing.** The
  whole goal needs several sessions. The Rhai worker holds about 6,000 lines,
  and Lua must share its front side. This session delivers the embedded Lua
  and the language registry with the rule for both scripts. It also moves the
  shared worker code out of `rhai_worker`. Its Lua worker routes every kind
  from the configuration table. That covers route tables, base routes,
  functions, refusals, `otherwise` and `load_context`. It also covers the
  converter, the field checks, the libraries, `require`, both bounds and the
  three adapters at the launch. Siblings before `configuration-parity` take
  the rest: the decision of a model, the hostile bounds and cancellation, and
  the isolation with the notices. Flat siblings fit, because each slice
  shares this node's context and adds no new subgoal.
- **Two Rhai discovery assertions change, by the spec.** The shared rule for a
  missing default entry now names `config.lua`, the default entry of the
  primary language. So the `source` of `config_missing` is `config.lua` in
  `rhai_config.rs`, at two assertions. Every other Rhai test passes unchanged,
  and the message still names `config.rhai` beside `config.lua`. The rest of
  the retired and unsupported remedies name both languages, so their Rhai
  assertions hold.
