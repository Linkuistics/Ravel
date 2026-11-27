# skill-contract-k22

## Goal

Design the one skill form, the skill identifiers and the Lua selection of
skills. Rework the spec `skill-discovery` and the three skill decision records
that the node brief names. The owner agrees this part of the spec. The sibling
`skill-delivery-contract-k46` designs the delivery and the inspection commands.

## Context

- The combined survey `launcher/docs/research/harness-delivery.md`.
- The owner's reactions in the running log of `configuration-experience-k7`.
- The Lua routing contract that `configuration-contract-k19` settled. Skill
  selection extends it.
- The running log of `plan-k1`, Topics 2, 4, 5 and 6.
- The merged packs in the Ravel repository show the forms in use today,
  including the hooks of `technical-communication`.

## Done when

The spec and the decision records settle each design question below.

- The authoring form, the optional metadata form and its syntax, and the
  supporting resources of a skill.
- How a skill declares a hook: the events of the form and the contract of a
  handler. The translation to each harness belongs to
  `skill-delivery-contract-k46`.
- The namespace of every skill identifier, including the owner's own skills.
  No precedence rule settles equal names.
- How a bare name in a Grove prompt resolves to a namespaced identifier.
- The description of an available skill: its metadata, or else its first
  paragraph. The facts about each skill that an inspection shows.
- The Lua selection of applied and available skills for each kind: defaults,
  order, an empty selection and the refusal for a missing or unreadable skill.
- The reorder of the boundary: Lua chooses skills before Ravel builds their
  delivery. The original and the prepared prompts stay distinct.
- The protection of the configuration directory, which now holds the skill
  directory. No link or overlap exposes the configuration or a result channel.
- How existing users keep their skills during the transition. Grove's skills
  stay in their current form in this grove. DesignSkills keeps its current
  form until `design-skills-merge` converts it, after its merge.

## Notes

- The spec is an agreement point. Record the owner's restatement in the
  running log.
- Prefer a bare-name resolution that needs no change in Grove. Grove has an
  open workstream. If a Grove change is unavoidable, say so, because it causes
  a Grove release.
- `skill-delivery-contract-k46` cuts the `review-design` sibling for the whole
  skill design, after its own slice.
- Do not cut implementation leaves. The node already holds them. If the spec
  changes their slicing, cut a `planning` leaf instead.

## Decisions (running log)

- **The design splits into two slices.** The twelve questions of the original
  leaf fall into two connected halves. This leaf keeps the first half: the
  form, the identifiers, the sources, the selection and the boundary. The new
  sibling `skill-delivery-contract-k46` takes the second half. That half is
  delivery through the prompt and natively, the hook translation, the gaps,
  the inspection commands and the marker gap of
  `rhai-isolation-mixed-tests-k45`.
  Both slices serve the node's purpose with the node's context, so they stay
  flat siblings, and no new node is necessary. The review of the whole design
  moves to the end of the second slice. One independent read then sees both
  halves before `skill-sources-k23` builds on them.
- **The forms in use today.** The installed sources hold 64 skills, each a
  directory with `SKILL.md` and YAML front matter. Each `name` equals its
  directory name, and no bare name occurs in two sources. The front matter
  uses six keys: `name`, `description`, `harnesses`, `paths`,
  `assumes-personal-setup` and `disable-model-invocation`. Three Quint skills
  write the description as a folded block. No root of an installed source or
  of a merged pack holds an entry other than a skill directory. A planted
  `README.md` in a control tree showed that the scan finds such an entry.
- **The working surface is a set of Mermaid views.** Six new views are in
  `launcher/docs/design/skill-discovery/`, in front of the 2.0 views that a
  Rhai configuration keeps. `task docs:skills` serves them. A browser check
  rendered each new view with no horizontal scroll.
- **The session's own choices, which the owner's agreement covers.** These
  follow from the owner's earlier decisions, and the session proposes them
  without a question:
  - A skill is a file `NAME.md` or a directory `NAME` with `SKILL.md`. NAME
    follows the source-ID grammar. Ravel reads each entry of a root as a skill.
    An entry that is not a skill refuses nothing, and inspection lists it.
  - The metadata is YAML front matter, as in all 64 installed skills. Ravel
    reads `description`, `hooks` and `name`. A `name` must equal NAME.
  - A description has at most 1,536 characters, the length that Claude Code
    lists in full. The Agent Skills limit of 1,024 would make the installed
    `quint:quint-modeling` invalid, because its description has 1,224.
  - The namespace is the source ID of an installed or configured source, or
    the name of a real directory in `~/.config/ravel/skills`. One namespace
    from two places refuses, and no place wins.
  - Ravel follows no link at the top two levels of `~/.config/ravel/skills`.
    So no capture can reach `config.lua`, `settings.json`, the Lua modules or
    a result channel. The remedy for a linked checkout names `sources`.
  - Under Lua, the settings object `skills` takes `schemaVersion` 2, where
    `sources` adds to the installed sources and `defaults: false` omits them.
    Rhai reads only version 1, with its 2.0 meaning. A mismatch refuses, so
    no settings key changes its meaning with the script language.
    `mandatory` moves to `applied` in `config.lua`.
  - `applied`, `available` and `bare_names` are selection fields of the
    configuration table and of a route. A route's own field replaces the
    table's field, as the Lua contract states for every selection field.
    `NS:*` is the only pattern.
  - Under Lua, Ravel evaluates first. It then captures only the sources that
    the selection names, checks the selection and builds the delivery. The
    worker never reads a skill, and the Lua request loses its field `skills`.
    No release carries the Lua contract yet, so this needs no new `contract`
    value.
  - Only the hooks of an applied skill run. A form hook adds context or
    observes, and it never blocks.
- **The owner settled four trade-offs on 2026-11-27.** The session asked each
  question with a recommendation and its cost, and the owner chose every
  recommendation:
  - **Keys outside the form have no effect.** Ravel ignores such a key on
    every harness, and static inspection lists it as ignored. Grove's and
    DesignSkills' skills therefore work unchanged. `paths` and
    `disable-model-invocation` lose their Claude Code effect, and selection
    per kind replaces the second. The owner rejected a refusal of the skill,
    and a copy of the key into native files.
  - **A hook uses six portable events.** The metadata maps `session-start`,
    `delegate-start`, `prompt`, `after-write`, `reply` or `delegate-reply` to
    `inject` or `run`. Ravel maps each event to each harness, and a program
    receives the same JSON fields everywhere. No form hook blocks. The owner
    rejected native hook declarations per harness.
  - **A broken skill refuses only a session that selects it.** Static
    inspection lists every broken skill with its reason. The owner rejected a
    refusal of every session.
  - **A Lua configuration that names no skills delivers none.** The migration
    notes tell an owner who moves from Rhai to add `available`. The owner
    rejected every skill as available by default.
- **The owner agreed this slice of the spec on 2026-11-27.** The session
  summarised eight rules: the form, descriptions, hooks, namespaces,
  protection, the settings versions, the skill selection and the launch order.
  It named the five decision records and the work that stays open for
  `skill-delivery-contract-k46`. The session asked for a restatement in the
  owner's own words. The owner wrote:

  <!-- tc: off because the owner's words are quoted verbatim -->
  > I agree with your recommendation
  <!-- tc: on -->

  The owner gave no restatement in other words. The agreement therefore rests
  on the session's summary of the eight rules, which the owner accepted.
- **The mock-up contradicted itself on a route's `applied`.** In shape A of
  `configuration-experience-k7`, one comment said that a route's `applied`
  adds to the default. Another route used `applied = {}` to remove the writing
  rules. Only one of the two can hold. The Lua contract that the owner agreed
  for `configuration-contract-k19` settles it: a route's own selection field
  replaces the default whole. The spec states that rule, and its example
  lists both skills where a route wants the default and one more.
- **No review names this leaf, and no node closes.** The review of the whole
  skill design belongs to `skill-delivery-contract-k46`, so this session cut
  none and writes no `**Creator:**` line. The node `skill-delivery-k9` keeps
  live leaves.
