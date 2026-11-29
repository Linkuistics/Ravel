# writing-review-k65 — brief

## Goal

Review the seven skills of the writing folder, have the owner decide their
proposals, and apply the approved changes. This folder comes first, because
its sitting sets the rules that every later cleanup is written and judged
under.

## Done when

- Each of the seven skills has a record of intended semantics.
- The review chain of each cleanup leaf is settled.
- The owner decided every proposal of the folder in one sitting. That
  includes the suggestions of Linkuistics/Ravel#8 for the writing rules and
  for the hooks.
- The application applied the approved changes. The approved hook changes go
  to the node `hook-checks` instead.
- The shared instructions of the clarity reviewer agree with the approved
  reader rules.

## Decomposition

1. `tc-core-conversion` and `tc-references-conversion` convert
   `technical-communication` whole, in two halves, by file.
2. `tc-core` and `tc-references` then clean up the skill in the same two
   halves.
3. `editorial-skills` cleans up the editorial family, its four stages and the
   walkthrough skill.
4. `writing-decisions` is the sitting.
5. `writing-changes` is the application.

Each cleanup leaf inserts its review before the sitting.

## Pointers

- The snapshot commit is `bfe85a9e`. The original paths are under
  `packs/writing/` at that commit.
- The conformance manifest is `plugins/writing/conformance/rules.tsv` in this
  folder.
- Records in play: `documents-are-gated-replies-are-measured`,
  `behavioral-acceptance-is-closed-unmet` and
  `technical-communication-carries-no-standard-text`, in this folder's
  `docs/adr/`.

## Notes

- `technical-communication` and `grove-draft` are screened. Their reviews and
  integrations land before `screen-run`.
- `writing-code-walkthroughs` stays out of the screen, and its record
  `behavioral-acceptance-is-closed-unmet` stays as it is.
- The vendored checker and the hook scripts are code, outside the writing
  rules. Their behaviour still belongs in the skill's record.
- The writing rules tell an editor never to convert upstream text. The owner
  decided in `review-method-k29` that upstream text converts. A cleanup leaf
  proposes the matching change to that instruction.
