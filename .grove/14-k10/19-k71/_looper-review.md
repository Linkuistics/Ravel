# looper-review-k71 — brief

## Goal

Review Grove's six core skills, and move four rules out of them as the owner
decided. Have the owner decide their proposals, and apply the approved
changes.

## Done when

- `grove`, `configure-grove`, `grove-finish`, `grove-planning`,
  `grove-review-planning` and `grove-integrate-review-planning` each have a
  record of intended semantics.
- The owner agreed the design of the rule move. It names the receiving skill
  for the charter rule, the figure rule, the exchange rules and the
  restatement rule. It also states how Grove's core points to them.
- The review chain of each cleanup leaf is settled.
- The owner decided every proposal of the folder in one sitting.
- The application applied the approved changes and the agreed move.

## Decomposition

1. `core-rules-move` (`design`) designs the move of the four rules. It comes
   first, so that the cleanups know which text moves.
2. Four conversion leaves convert the skill `grove` whole, in four parts, by
   file. They are `spine-loop-conversion`, `spine-growth-conversion`,
   `spine-formats-conversion` and `spine-documents-conversion`.
3. `spine-loop`, `spine-growth`, `spine-formats` and `spine-documents` then
   clean up the skill in the same four parts.
4. `looper-kinds` cleans up `configure-grove`, `grove-finish` and the three
   planning kinds.
5. `looper-decisions` is the sitting.
6. `looper-changes` is the application.

Each cleanup leaf inserts its review before the sitting.

## Pointers

- The Grove snapshot commit is `d6f362ff`. The original paths are under
  `looper/plugins/grove/skills/` at that commit, and `f8ca3a1d` moved them
  here. Grove's `main` was `a0e7825e`, the release commit of v22.15.0.
- The conformance manifest is in `plugins/looper/conformance/` in this folder.
  Several rule statements of the spine are pinned verbatim there.
- The running log of `review-method-k29`, question 10 and its follow-up, holds
  the owner's words about the rule move.

## Notes

- The conversion comes before the move. The cleanups convert the rules that
  will move, and the application moves the converted text.
- A moved pinned statement changes the conformance manifest of both folders in
  the same change.
- The screen ran before this node. When the move puts a rule into a screened
  skill, `looper-changes` cuts a run of that skill's part of the screen.
- The design folder's review comes after this node. When the receiving skill
  is in the design folder, its cleanup and sitting cover the moved rules.
- The owner's rule on explicit words, lesson L132, reaches Grove's core. This
  node applies it to the rule for questions in `references/execute.md`, to
  the glossary rules in `CONTEXT-FORMAT.md` and to Grove's coined names.
- The owner's word for the spine is "the common skill". The running log of
  `requirements-decisions-k84` holds the owner's words.
- The session's reading, which the owner did not correct: a glossary records
  the explicit word for each thing, and a new term needs a reason.
- A new command name changes the product. So the sitting of this node puts
  each new command name to the owner.
- The requirements skills no longer say "grilling". They say "the full
  interview", and `grilling.md` is now `interview.md`. Grove's core still says
  "grilling" in `SPEC-FORMAT.md`, `references/decompose.md` and
  `references/driver.md`, and the provenance comment of `CONTEXT-FORMAT.md`
  names `grilling.md`. The running log of `requirements-changes-k85` lists
  the explicit words of the requirements skills.
