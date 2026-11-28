# inspect-config-routes-k49

## Goal

Complete `ravel inspect-config` with the sections that come from the Lua
configuration itself. `skill-sources-k23` built the command with the
sections that come from the skill sources only.

## Context

- The spec `launcher/docs/specs/skill-discovery.md`, section "`ravel
  inspect-config`". It lists seven sections, in order.
- The spec `launcher/docs/specs/lua-configuration.md`, section "Inspection of
  a Lua configuration". It states the facts of each route value.
- `skill-sources-k23` wrote `crates/ravel/src/skills/inspect.rs` and the
  command `inspect-config`. Its running log states what the command does now.
- `skill-selection-k24` adds the skill selection fields to the Lua converter.
  This leaf shows them for each kind.

## Done when

- The command runs the load phase of the configuration in the Lua worker,
  with its measured reads. It calls no function of the configuration table
  and runs no harness.
- The text output holds the sections Configuration, Harness entries, Budgets
  and Kinds, before the sections Namespaces, Skills and Invalid entries.
- Each kind shows its route value as the Lua spec's table states. A route
  table adds its skill selection. A route from a function shows "computed by
  the function at FILE:LINE".
- A kind that a launch would refuse shows the refusal code, such as
  `skill_not_found`, `skill_invalid` or `skill_namespace_conflict`.
- `--kind KIND` limits the kinds to that kind, and the skills to those that
  its skill selection names.
- `--json` adds the members `configuration`, `harnesses`, `budgets` and
  `kinds`.
- Tests at the command-line seam show each section, with no function call, no
  harness run and no cache object. A spy harness sees no call.

## Notes

- The limitations of each route and full skill support depend on the
  adapters. Each adapter leaf adds the facts of its harness to the Kinds
  section. This leaf shows the facts that exist when it runs.
- `skill-sources-k23` split this work off, because the load phase needs a new
  mode of the Lua worker. That mode is a change of the worker protocol, in
  `lua_worker` and `config_worker`.

## Decisions (running log)

- **The load-only mode is a member `mode` of the evaluate frame.** The
  front sends `"mode": "inspect"` to the Lua worker only. The worker then
  runs the load phase, checks the configuration table and describes each
  route value. It calls no function of the table and sends no `context`
  frame. A new front function `config_worker::front::inspect` sends the
  mode, and `front::evaluate` keeps its signature. So no file of the Rhai
  module changes, and the Rhai worker never receives the member.
- **The worker answers with its one result frame, `selection`.** Its
  `result` is the inspection document, with `status` `inspected`. A new
  `Reply` variant would change every exhaustive match of the Rhai module. A
  launch can never receive this status, because the launch judge refuses
  any status other than `selected` or `refused`.
- **Inspection and a launch share the checks before the capture.**
  `delivery::check` holds the bounds, the named namespaces, the expansion of
  the references, the hooks and the count of sources. A launch calls it on
  its listing, then captures. Inspection calls it and captures nothing, so
  both refuse with the same code. A refusal that only the capture finds
  does not show in inspection. One order changed: the bound of
  `bare_names` now comes after the listing, not before it. The refusal is
  the same.
- **A function route checks its default selection on a route that
  inspection cannot know.** `delivery::Route` gains `Computed`. In this
  release every route refuses an applied skill with a hook, so the code
  stays exact. The report marks that refusal "unless the function returns
  its own fields", in the JSON member `defaultRefusal`.
- **The judge of a launch runs on each route table.** It finds
  `route_unsupported` for a missing harness entry, an entry without an
  adapter and a route that the adapter cannot write. The judge refuses
  first in a launch, so a route that it refuses shows no skill check.
- **A menu route without its own reason gets a stated placeholder.** A
  launch gives it the reason of the outcome, which only the run knows. The
  report shows "FROM, the menu entry NAME, as the decision chooses it".
- **A decision refuses for certain in two cases.** With no harness run in
  the budget, or less than 1,000 ms after the reserve, and no fallback, it
  refuses as `decision_failed`. When a run can happen, a deciding model
  without an adapter that writes its route refuses as `route_unsupported`.
  The two warnings of the Lua spec have the codes `decision_no_budget` and
  `decision_short_deadline`. Each menu entry shows the refusal "if chosen".
- **`--kind KIND` shows the route that a launch of KIND takes.** That is
  `kinds.KIND`, else `otherwise` marked "from otherwise", else the refusal
  `kind_not_routed`. The Skills section keeps the skills that the shown
  selections name, also through a menu or a function default. Namespaces
  and Invalid entries stay whole, because a problem there can block any
  kind.
- **Each part of a delivery names its channel, `prompt`.** The JSON gives
  `channels` per part, so an adapter leaf can change one part alone. Full
  skill support and the hook condition do not show, as in the preview:
  no route of this release carries a handler.
- **The report builds the four new sections as JSON facts, and the text
  renders those facts.** The two outputs then cannot drift.
- **Verification.** `inspect_routes` holds 6 cases at the command-line
  seam. They cover the order of the seven sections, the modules with their
  digests, a read of the load phase and the harness entries. They also cover
  the budgets, each form of route value and five refusal codes, each with a
  launch as its control. The rest cover the warnings of a decision,
  `--kind` and a load phase that fails. Each route function and the loader
  raise an error when called, each harness is a spy that stays unstarted,
  and no `~/.cache` appears. Four deliberate mutations each failed their
  named test. They skipped the skill check, called each route function,
  removed the filter of `--kind` and removed the certain refusal of a
  decision. The final `task check` passed with 883 tests, the isolation
  check and the build without Rhai.
- **One case fails alone and passes in the gate.**
  `partial_acquisition_cleanup_nofault_empty` fails when nextest runs it
  with a filter, also at the base revision `417e0e7b`. It passes inside
  `task check`. So it is not a defect of this leaf.
- **No review leaf.** This leaf implements an agreed section of the spec
  that passed its adversarial review in `skill-delivery-contract-k47`. The
  new worker mode is internal to one binary, and it is easy to reverse.
- **The lessons L121 and L122** record the stand-in of a menu reason and
  the one set of facts behind both formats.
