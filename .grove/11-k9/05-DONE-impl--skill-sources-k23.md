# skill-sources-k23

## Goal

Read skills in the one form from `~/.config/ravel/skills` and from
`share/ravel/skills`, as the spec `skill-discovery` states it. Static
inspection lists each skill with its namespaced identifier and description.

## Context

- The reworked spec `launcher/docs/specs/skill-discovery.md` and its decision records.

## Done when

- A standalone Markdown file in the owner's skill directory is a skill, with
  no manifest and no per-harness installation.
- The optional metadata form is read, and its errors name the file and the
  field.
- Every identifier has its namespace. Two sources never yield one identifier.
- Each available skill has a description from its metadata or its first
  paragraph.
- The skill directory inside `~/.config/ravel` works. Tests show that no link
  or overlapping path exposes the configuration or a result channel.
- The existing installed skills, in their current form, still work as the
  spec's transition states.
- Static inspection shows each skill, its identifier, its source and its
  description. Tests at the command-line seam cover it.

## Decisions (running log)

- **The leaf splits flat, and the route sections of `inspect-config` move to
  the sibling `inspect-config-routes-k49`.** The spec gives
  `inspect-config` seven sections. Four of them (Configuration, Harness
  entries, Budgets and Kinds) need a load-only mode of the Lua worker, which
  changes the worker protocol. This leaf's criteria name only the skill
  facts. So this leaf builds the command with the sections Namespaces,
  Skills and Invalid entries, and the sibling adds the other four. The
  sibling sits after `skill-selection-k24`, so its Kinds section can show
  the skill selection. A node would add no context, so the split stays flat.
- **`start-session` and `skills resolve` keep their present behaviour.** A
  Lua launch today still delivers the Rhai directories before the worker.
  The order of a Lua launch belongs to `skill-selection-k24`. This leaf adds
  the version-2 reader, and only `inspect-config` uses it. Each increment
  thus leaves the product working. The handoff is in the notes of
  `skill-selection-k24`.
- **`inspect-config` resolves the entry before it reads the settings.** The
  language of the entry decides the settings version. So an owner with a
  `config.rhai` and version-1 settings gets `command_language_unsupported`,
  whose remedy names `skills resolve`, and not a misleading
  `settings_invalid`. The registry gained the capability `reads_skill_form`,
  so no shared code names a language.
- **Five readings of the spec settled in code.** The spec leaves each one
  open, and each reading is the narrower one:
  - The collapse of white space applies to a description from metadata too,
    so a folded YAML block and a first paragraph give the same text.
  - A `description` key whose value is not a string makes the skill invalid,
    and the first paragraph does not stand in for it.
  - Empty front matter (`---` then `---`) is not a mapping, so the metadata is
    invalid.
  - The front-matter bound counts the YAML text between the two marker lines.
  - A namespace with a conflict gives no skill in the listing, because no
    place wins. Inspection shows the conflict and both places.
- **The catalog reads every file through the link walk of capture.**
  `snapshot::follow` is now a free function, and capture calls it as before.
  A relative path inside a source reaches its object as the target of a link
  at the top of the source. So inspection and capture admit the same links.
- **YAML comes from `saphyr-parser` 0.4.1, read event by event.** Ravel builds
  the value itself, so it refuses an anchor, an alias, a tag and a repeated
  key. A plain scalar takes its type from the YAML 1.2 core schema. The
  crate and its two new dependencies carry MIT or Apache-2.0 licences, which
  `about.toml` accepts.
- **Verification.** Eleven cases at the command-line seam cover the skill
  form, the descriptions, the keys outside the form and the hooks. They also
  cover the three places, conflicts, duplicate identifiers and broken
  installed entries. Further cases cover links, protected paths and the
  settings versions. A deliberate mutation of the link
  rule leaked the marker of `config.lua` into the report, and the test
  failed. A smoke run over the real installed packs in
  `/opt/homebrew/share/ravel/skills` read 64 skills, all valid, with
  `harnesses` and three other keys shown as ignored.
- **No review leaf.** The design passed its adversarial review in
  `skill-delivery-contract-k47`. This leaf implements that design without a
  new decision of contract. The protection boundary has tests whose controls
  were seen to fail. The final `task check` passed, with 848 tests, the Rhai
  isolation check and the build without Rhai.
