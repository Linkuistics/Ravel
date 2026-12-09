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
  `communication:grove-draft` and `communication:technical-communication`.
  A configuration that applies or makes available a `writing:` skill must
  name the new identifier. The owner's `config.rhai` and its Lua translation
  are such configurations. A keg built from this tree holds the source at
  `share/ravel/skills/communication`, so the link of the Pi extension changes
  too. The hook marketplace keeps the name `writing-hooks`, and
  `pack-shipping-k12` decides whether it changes.
