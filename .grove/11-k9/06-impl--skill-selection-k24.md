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
- The evaluated preview shows the route, the selected skills, the delivery
  mode, the limitations and the exact prompt. Ordinary logs show no prompt
  body by default.
- The fake harness that accepts only a prompt exists at the command-line seam.
  Tests show exact task preservation, selection and exclusion, order, snapshot
  stability, the preview, the diagnostics and the prompt-only delivery.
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
