# design-review-k72 — brief

## Goal

Review the eight skills of the design folder, have the owner decide their
proposals, and apply the approved changes.

## Done when

- `model-led-development`, `cli-tool-design`, `codebase-design`,
  `decision-records`, `grove-design`, `grove-review-design`,
  `grove-integrate-review-design` and `visual-design-discussion` each have a
  record of intended semantics.
- The review chain of each cleanup leaf is settled.
- The owner decided every proposal of the folder in one sitting. That
  includes the suggestions of Linkuistics/Ravel#8 for Grove's moved rules,
  when `core-rules-move` assigned them here.
- The application applied the approved changes.

## Decomposition

1. `model-led-core-conversion` and `model-led-references-conversion`
   convert `model-led-development` whole, in two halves, by file.
2. `model-led-core` and `model-led-references` then clean up the skill in
   the same two halves.
3. `design-crafts` cleans up `cli-tool-design`, `codebase-design` and
   `decision-records`.
4. `design-kinds` cleans up the three design kinds and
   `visual-design-discussion`.
5. `design-decisions` is the sitting.
6. `design-changes` is the application.

Each cleanup leaf inserts its review before the sitting.

## Pointers

- The DesignSkills snapshot commit is `0a294100`. The original paths are under
  `skills/design/` at that commit.
- `visual-design-discussion` came back in `50056e43`, from the Grove
  workstream's line. That commit is its original.
- The conformance manifest is in `plugins/design/conformance/` in this folder.

## Notes

- `decomposition-design` stays out of the review. Linkuistics/Ravel#9 applies
  the review's rules when it revises the skill.
- When the rule move put rules into a skill of this folder, that skill's
  cleanup covers them.
- The rule move puts no rule into this folder. `decision-records` leaves it
  for the process folder, by `docs/adr/skills-are-layered-by-subject.md`.
- Skill names. The owner's rule names each skill for the activity that it
  lets the model do, as `looper-decisions-k100` records.
  `skill-renames-k178` puts every new name to the owner, so this node's
  cleanups and sitting decide no names. The skill `decision-records` takes
  the name `recording-decisions` when it merges into the process folder.
- `model-led-development/references/instruments.md` repeats a pinned phrase
  word for word: "clean-here plus dirty-there cannot be produced by a broken
  instrument". After `looper-changes-k101`, that phrase lives in the
  engineering skill `checking-a-repository-wide-claim`. The cleanup
  `model-led-references-k103` replaces the copy with a pointer to that skill.
  A conformance run that reads both folders fails on a phrase with two sites.
  `practices-move-k176` found the copy.
