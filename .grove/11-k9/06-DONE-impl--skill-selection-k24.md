# skill-selection-k24

## Goal

Let the Lua configuration select the applied and the available skills for each
kind. Deliver them through the prompt to every harness. This is the smallest
end-to-end path of the skill work.

## Context

- The reworked spec `launcher/docs/specs/skill-discovery.md`, and the selection fields
  that the spec adds to the Lua contract.
- The combined survey `launcher/docs/research/harness-delivery.md`, section on the
  prompt-only delivery for other harnesses.
- The spec section "Full skill support", which `skill-delivery-contract-k48`
  added. It holds the boundary, the remedy and an API-service route.

## Done when

- A Lua script selects applied and available skills per kind, including an
  empty selection. A missing or unreadable selected skill fails with a clear
  refusal.
- Ravel builds the delivery after the selection, and the caller task stays
  unmodified in the prompt.
- Selected skill content stays stable for a running session and its
  continuations.
- Prompt size, compaction and delegation behave as the spec states.
- Ordinary logs show no prompt body by default. The evaluated preview
  belongs to the sibling `preview-session-k50`.
- The fake harness that accepts only a prompt exists at the command-line seam.
  Tests show exact task preservation, selection and exclusion, order, snapshot
  stability, the diagnostics and the prompt-only delivery.
- The documentation lists each gap on a harness without an adapter, with its
  explicit alternative or actionable refusal.
- A command route that applies a skill with hooks refuses as
  `skill_hook_unsupported`. The remedy names a harness route that carries the
  hooks, and it does not offer `available`.

## Notes

- Rhai scripts keep their 2.0 behaviour and get no selection.
- If the work is larger than one session, finish selection with prompt
  delivery first. The preview can follow in a sibling.
- `skill-sources-k23` left `start-session` and `skills resolve` unchanged.
  A Lua launch still reads `skills` version 1 and still delivers the Rhai
  directories before the worker. This leaf switches a Lua launch to
  `Settings::read_lua`, which reads version 2, and to the order of a Lua
  launch. It also makes `skills resolve` refuse beside a `config.lua` entry,
  as `command_language_unsupported`. The tests `skills_launch.rs` and
  `lua_bounds.rs` that use Lua with version 1 then move to Rhai or to
  version 2.
- `crates/ravel/src/skills/catalog.rs` lists the namespaces and reads each
  skill in place. Selection checks its references against that listing,
  and capture takes the sources of the named namespaces from it.

## Decisions (running log)

- **The evaluated preview moves to the sibling `preview-session-k50`.** The
  task notes allow this split. The converter fields, the markers, the launch
  order, the checks, the capture, the delivery record and the prompt
  delivery already fill one session. The preview is a separate command over
  that launch order, so it can be verified on its own. The sibling sits flat
  under this node, ahead of `inspect-config-routes-k49`, because it shares
  the node's context and adds no subgoal of its own.
- **Every route delivers through the prompt in this release.** No adapter
  delivers natively yet, so a harness route receives the whole preamble in
  its prompt, as a command route does. The short preamble waits for the
  adapter leaves, which switch their harness to native channels. The notice
  shows `channel` as `prompt` on every route until then.
- **An applied skill with a hook refuses on every route until an adapter
  carries it.** Ravel never drops a handler, and no route of this release
  carries one. So a harness route refuses as `skill_hook_unsupported` too.
  The remedy names a harness route whose adapter carries the handler, says
  that no adapter of this release does yet, and does not offer `available`.
  Each adapter leaf lifts the refusal for the handlers that it carries.
- **A bare-name map alone delivers nothing.** A selection whose `applied`
  and `available` are both empty skips the listing, so its `bare_names` is
  not checked. A map names only delivered skills, so it has nothing to name.
  A pattern over a namespace without skills also gives an empty delivery,
  with no record.
- **`start-session` finds the entry before it reads the settings.** The
  language of the entry decides the version of `skills`, as for
  `inspect-config`. When the entry refuses, the settings and the inputs
  still refuse first, so a Rhai session keeps the order of its refusals.
- **The worker sends the skill selection as one member `skills` of the
  selection document**, with `applied`, `available` and `bareNames`. The
  worker fills each field from the route, else from the configuration table,
  else empty. A refusal carries none. A skill field problem takes the code
  of its route: `config_invalid` in a fixed table, `selection_malformed`
  from a function. The `ask` route of a decision and the route of
  `ravel.headless_args` ignore the fields, because a harness run receives no
  skills.
- **The Lua request record loses `skills`.** A read of `request.skills` now
  raises "request has no field `skills`", as the spec's request table
  states.
- **The delivery record lives in a new cache directory `deliveries`**, as
  `deliveries/<digest>/delivery.json`. The cache layout is internal. A Rhai
  resolution creates the empty directory too, and reads nothing from it.
- **Ravel scrubs `RAVEL_SKILL_DELIVERY` from every process without a Lua
  delivery**, including a Rhai managed process and every harness run. The
  name is new in this release, so no 2.0.0 behaviour depends on it. A stale
  value from an enclosing session must never reach a session that did not
  receive that record.
- **The limitations of the notice have three codes**: `prompt_compaction`,
  `prompt_delegates` and `native_skill_shadowing`. The spec named the member
  but no code. The spec's gap table now carries these codes.
- **The selected skills are read again from their snapshots.** The
  delivery uses the bytes that it checked, so a skill that changed between
  the listing and the capture is checked again there. One that became
  invalid refuses as `skill_invalid`.
- **The remedy of `skills resolve` beside `config.lua` names only
  `inspect-config`.** `preview-session` does not exist yet. Its leaf adds it
  to the remedy.
- **The directory-delivery tests move to Rhai.** 27 tests of
  `skills_launch`, `skills_lifetime`, `skills_default` and `skills_bounds`
  exercised the 2.0.0 contract through a Lua entry. They move to Rhai test
  binaries with their assertions. The three protection tests of
  `lua_bounds` and the joined-prompt test of `lua_routing` move to settings
  version 2 and a selection that names the source. A helper restored their
  Rhai forms from before `3faa6e86`, with the same assertions. The cache
  test of `rhai_skills_lifetime` now expects the empty `deliveries`
  directory.
- **`rhai_inspect` joins the targets of the Rhai upgrade proof.**
  `skill-sources-k23` added the file without the list entry, so the proof's
  check of its targets failed. The move added three more targets beside it.
- **Verification.** `skills_selection` holds 13 cases at the command-line
  seam, with a fake harness that accepts only a prompt. They cover the empty
  selection, the exact task, the markers, the harness route and the
  defaults. They also cover the order, the checks, the capture, the record
  and the bounds. The rest cover the hooks, the worker and the settings
  version. Three deliberate mutations each failed
  their named test. The first removed the scrub of `RAVEL_SKILL_DELIVERY`.
  The second removed the hook check. The third kept applied skills in
  `available`. The final `task check` passed,
  with 865 tests, the Rhai isolation check and the build without Rhai.
- **No review leaf.** This slice implements the design that passed its
  adversarial review in `skill-delivery-contract-k47`. The interim limits
  are narrower than the design, and each adapter leaf lifts them.
