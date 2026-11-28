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
