# configuration-contract-k37

**Integrates:** configuration-contract-k36

## Goal

Triage the findings of the review `configuration-contract-k36` against the
agreed Lua configuration contract, and apply the real repairs before
`lua-routing-k20` implements it.

## Context

- Read the review's own commit for its findings and evidence. Its durable
  artifact is `launcher/docs/design/lua-configuration/review-findings.md`, with
  the Rhai reference inventory beside it.
- The producer is `configuration-contract-k19`. Its commit, the three
  configuration specs and the four decision records define the artifact.
- The owner's agreement and the existing parity conditions stay binding.

## Done when

- Each finding has been checked against the source and classified as an
  unclear contract, a real issue, an accepted trade-off or noise.
- Repairs needed for agreed acceptance or a material risk are applied within
  the integration remit. Accepted trade-offs and rejected findings have their
  reasons recorded.
- The specs, decision records, glossary and design views remain coherent, and
  the implementation leaf has the contract and evidence it needs.
- Any executable verification appropriate to a repair is recorded, with its
  limits. Substantial redesign follows the Grove producer/review route rather
  than entering through an unreviewed integration change.

## Notes

- The review is inspection-only. It ran no implementation test or real model
  call. This session owns repair verification.
- Preserve the owner's configuration and secrets outside the repository.

## Decisions (running log)

- **The findings come from the review's commit.** The session read
  `review-findings.md` in commit `177f8265`. No spec, record, glossary or view
  changed after the producer's commit `94888127`, so every line reference of
  the review still holds. The graph server did not connect, so direct reads of
  the pinned sources supplied the evidence.
- **F1 is a real issue.** In `lua-src` 551.1.1, `GCTM` in `lgc.c` sets
  `allowhook` to 0 around a `__gc` handler, and `luaD_hook` in `ldo.c` checks
  that flag. So a finaliser runs outside the instruction bound and the stop
  flag. `luaC_checkfinalizer` marks an object only inside `lua_setmetatable`,
  with a raw lookup of `__gc`. The metatables of `mlua` userdata are protected.
  The repair keeps the agreed guarantee instead of weakening it: Ravel's
  `setmetatable` refuses a metatable that holds `__gc`. A configuration loses
  finalisers, which it has no use for, as with `collectgarbage`. A weaker
  guarantee would need the owner's agreement, and a changed runtime would break
  the pin.
- **F2 is a real issue.** In Gemini CLI 0.71.1, the option
  `include-directories` has the coercion `coerceCommaSeparated`, which splits
  each value at commas and trims each part. No escape exists. The repair makes
  the `gemini-cli` adapter refuse such a directory as `route_unsupported`. The
  owner's `args` stay verbatim.
- **F3 is a real issue against agreed acceptance.** The node brief requires
  that a `config.lua` route every kind that a `config.rhai` can route. A Rhai
  selection receives the prepared prompt as a string, as `rhai_request` in
  `choice.rs` builds it, so it can join or repeat it. The repair extends the
  marker: Lua's `..` joins `ravel.prompt` with strings into one argument, and
  the marker can occur more than once. No prompt body enters the selection.
  The session rejected the two other repairs. A narrower parity promise changes
  the grove's scope, which needs the owner. A `prompt` field in the Lua request
  reverses the agreed rule that Ravel places the prompt. This is a local
  extension of one marker, not a redesign.
- **F4 is an unclear contract.** Two rules of the spec give the intended
  formula. The static warning compares `timeoutMs` with the deadline after the
  reserve. A harness run without a `timeoutMs` takes the time that remains.
  The repair states `min(timeoutMs, ms − reserve)`, the default of each
  optional field, and what the reserve promises.
- **The other review answers need no repair.** The Rhai inventory names two
  build settings outside the explicit removal list. The general isolation
  requirement and the isolation check of `lua-routing-k20` already cover them.
  The decision records state no rule that the repairs change, so the set stays
  as it is.
- **The specs, the views and the next leaf carry the repairs.**
  `lua-configuration` states each repair and adds seven scenarios.
  `configuration-evaluation` adds the wire form `{"ravelJoin": PARTS}` and
  the placeholder of a joined argument in the notice. Three views and their
  captions follow, and the discussion block of the viewer names this
  integration. The term "joined argument" stays in the spec, as "base route"
  does, so the glossary does not change. `lua-routing-k20` now points to the
  findings, the new scenarios and the inventory.
- **Two probes support F1, F2 and the F1 repair.** A C host built from the
  pinned `lua-src` 551.1.1 ran a count hook every 1,000 instructions. A loop of
  1,000,000 iterations fired the hook 2,000 times outside a finaliser and 0
  times inside one. An explicit and an automatic collection both gave 0. A
  `__gc` field added after `setmetatable` never ran, and neither did a `__gc`
  that only `__index` reached. A placeholder `__gc = true` marked its table. A
  guard that refuses any raw `__gc` field refused both forms and allowed other
  metatables. Gemini CLI's own `coerceCommaSeparated`, run under Node 26.13.1,
  turned `/work/team,private` into two directories and removed a trailing
  space. A plain path stayed unchanged.
- **A third probe shows that the F3 repair is feasible.** In the same host, a
  marker with a `__concat` metamethod built `--query=<prompt>`, a chain of
  four parts and a repeated marker. Plain `..` of a string and a number still
  worked. A number or a table beside the marker raised the error.
- **The verification has limits.** The probe hook is plain C, not `mlua`, and
  the guard stands in for Ravel's Rust function. No Ravel implementation of
  the contract exists yet. F3 and F4 change contract text only, and the
  scenarios of `lua-routing-k20` test them. The checker of controlled English
  passed every changed prose file and the changed captions. A local link and
  anchor check passed the three specs and the views' README, and it failed a
  planted broken anchor. `diagrams.json` parses, but no browser rendered the
  three changed views. No harness trial, model call or Ravel test ran.
- **The repairs earn no new review round.** Each repair is local to one rule
  and keeps the four choices that the owner made. The probes support each
  repair, and the new scenarios give `lua-routing-k20` an executable check of
  each. A further independent challenge would find nothing that those tests
  cannot. The node keeps its live leaves, so no node closes.
