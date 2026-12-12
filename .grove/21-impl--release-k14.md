# release-k14

## Goal

Release the work of this grove, as `pack-shipping` settled, with migration
notes for installed users. Record how the outcome relates to issues 4, 5 and
7.

## Context

- The running log of `pack-shipping-k12`.
- The decision record `a-caller-transition-publishes-a-versioned-formula-first`.
- The existing Taskfile tasks under `release:`.
- The hooks of the skill form, with the event `question` and the blocks. No
  release holds the skill form yet, and the changelog holds no entry of it.
  `hook-form-adapters-k81` left the migration notes to this leaf.

## Done when

- Each release that this work causes is published, and each ships migration
  notes for installed users.
- The packaging and the third-party notices match the delivered contract.
- The specs, the decision records and the examples match the delivered
  contract.
- A record states how the outcome relates to Linkuistics/Ravel#4, #5 and #7.
  It names what #4 still holds open: hooks on generic harnesses and the
  executable plugins for interface features.
- Each issue whose acceptance criteria are met is closed, and no other.

## Notes

- A push of the Ravel repository publishes the merged histories. First, read
  the owner's publication decision in `merge-terms-k15`.
- A release is outward-facing and hard to reverse. Ask the owner to approve
  each publication step.
- The migration notes also cover two decisions of `looper-decisions-k100`.
  Grove's provider evidence is gone, which changes the review policies of
  users of the provenance wrapper. `provider-evidence-removal-k177` records
  the change here. The existing skills take new names, and
  `skill-renames-k179` lists each rename here.
- **The change for users of the provenance wrapper.** `provider-evidence-removal-k177`
  removed these caller assets of Grove: `provenance.ts`, `provenance.rhai`,
  the review adapter `grove.ts` and `grove.rhai`, `examples/review.*`,
  `examples/grove-review.*` and `typecheck/review.ts`. A configuration that
  imports one of them stops loading, so each launch refuses until the owner
  edits it. The remedy is to import `examples/grove-static.*` or to copy the
  sample, and to route each `review-*` kind to the model that the owner wants.
  The review policy now routes by kind alone. No session writes a
  `**Creator:**` line, and no shipped asset reads one. Lines in finished task
  files are inert history. The Taskfile tasks `ravel:review` and
  `ravel:provenance` are gone, and `ravel:policy` checks the remaining
  assets. Grove no longer scrubs `GROVE_PROVIDER_EVIDENCE` from a child's
  environment, because nothing reads it. The installed Grove v22.15.0 keeps
  the mechanism until a Ravel release ships these skills.
- The migration notes also cover the renamed skill folder.
  `folder-layout-k183` renamed the source `writing` to `communication`. So
  each skill identifier of that folder takes the new namespace, such as
  `communication:grove-draft` and `communication:writing-in-controlled-english`.
  A configuration that applies or makes available a `writing:` skill must
  name the new identifier. The owner's `config.rhai` and its Lua translation
  are such configurations. A keg built from this tree holds the source at
  `share/ravel/skills/communication`, so the link of the Pi extension changes
  too. The hook marketplace keeps the name `writing-hooks`, and
  `pack-shipping-k12` decides whether it changes.
- **The new kind `clarity-review`.** `clarity-kind-k74` added it to the
  communication folder, as the skill `communication:grove-clarity-review`. A
  session of the kind judges whether a person can read and understand one
  text. A fresh subagent reads the text alone, and the session compares its
  explanation with the record of the text. The kind is opt-in. A
  configuration refuses a kind that it does not list. So the notes tell each
  user to add a route before a grove cuts a task of the kind. In the owner's
  Lua translation, the line `["clarity-review"] = review("high"),` beside
  the other reviewer kinds does it. The README of `skills/communication`, in
  "The route of `clarity-review`", gives the same line. Grove's review
  procedure lets a review cut a `clarity-review` task only when the grove's
  brief or the owner says that the route exists. Grove's starter route tables
  in `looper/assets/ravel-policy` do not list the kind.
- **The reader instructions moved.** `skills/communication/docs/clarity-reviewer.md`
  no longer holds the instructions that a fresh reader follows. They are
  `reader.md` in the kind's skill folder. A process that gave the old file
  to a subagent must give `reader.md` instead. The old file is now the
  maintainers' document, with the sources and the evidence.

## Skill names for the migration notes

Update each explicit selection, mandatory file path and instruction to load
a skill. An old name can make a launch fail. For an identifier that still
starts with `writing:`, also change the namespace to `communication:`.
The common skill `grove` and the session kinds keep their names. The switch
`technical-communication/off` and the logs stay in the same state directory.

| Previous identifier | New identifier |
| --- | --- |
| `communication:technical-communication` | `communication:writing-in-controlled-english` |
| `communication:editorial-family` | `communication:coordinating-editorial-stages` |
| `design:cli-tool-design` | `design:designing-command-line-tools-for-ai-agents` |
| `design:codebase-design` | `design:designing-code-structure-and-interfaces` |
| `design:model-led-development` | `design:choosing-design-checks-and-implementing-from-checked-models` |
| `design:visual-design-discussion` | `design:discussing-designs-with-diagrams` |
| `engineering:coding-style-bash` | `engineering:applying-bash-coding-conventions` |
| `engineering:coding-style-elixir` | `engineering:applying-elixir-coding-conventions` |
| `engineering:coding-style-python` | `engineering:applying-python-coding-conventions` |
| `engineering:coding-style-rust` | `engineering:applying-rust-coding-conventions` |
| `engineering:coding-style-swift` | `engineering:applying-swift-coding-conventions` |
| `engineering:coding-style-typescript` | `engineering:applying-typescript-coding-conventions` |
| `engineering:doubt-driven-development` | `engineering:challenging-decisions-during-development` |
| `engineering:simplify-project` | `engineering:simplifying-a-repository-while-preserving-its-contracts` |
| `looper:configure-grove` | `looper:configuring-grove-session-launches` |
| `process:keeping-the-glossary` | `process:maintaining-the-glossary` |
| `research:research-family` | `research:surveying-literature-and-prior-art` |
