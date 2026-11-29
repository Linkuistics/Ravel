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
2. `spine-loop`, `spine-growth`, `spine-formats` and `spine-documents` clean
   up the skill `grove` in four parts, by file.
3. `looper-kinds` cleans up `configure-grove`, `grove-finish` and the three
   planning kinds.
4. `looper-decisions` is the sitting.
5. `looper-changes` is the application.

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
- The design folder's review comes after this node. When the receiving skill
  is in the design folder, its cleanup and sitting cover the moved rules.
