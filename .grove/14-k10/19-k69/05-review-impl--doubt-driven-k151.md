# doubt-driven-k151

**Reviews:** doubt-driven-k90

## Goal

Challenge the cleanup of `doubt-driven-development`. The skill makes an agent
give each non-trivial decision to a fresh-context reviewer that tries to
disprove it, and it bounds that loop. Inside a Grove leaf it yields to
Grove's review routing. The regression screen runs this skill. A lost rule
here changes how later sessions test their own decisions, and how they route
a review inside Grove.

## Context

- **The original text.** The snapshot commit `9d1911bf`, under
  `packs/engineering/plugins/engineering/craft/doubt-driven-development/`.
  Compare `SKILL.md`, `references/harness-spawns.md` and
  `references/measured-workstream.md`. `looper-skills-k58` changed the
  section "Composition with Grove" after the snapshot, in commit `f8ca3a1d`.
  Its running log, `.grove/13-k55/04-DONE-impl--looper-skills-k58.md`, gives
  the reason.
- **The cleaned-up text.** The same files under
  `skills/engineering/plugins/engineering/craft/doubt-driven-development/`.
  Three commits of `doubt-driven-k90` convert one file each, and the leaf's
  last commit holds the other edits. Compare each conversion commit with the
  text before it too.
- **The contract.** The record of intended semantics,
  `skills/engineering/docs/semantics/doubt-driven-development.md`.
- **The proposals.** `skills/engineering/docs/semantics/proposals.md`, the
  section "doubt-driven-development".
- **The doubt check.** `skills/engineering/scripts/doubt-composition.sh` and
  its controls in `doubt-composition.test.sh`. The check pins phrases of
  `SKILL.md` and reads the matching phrases of Grove's core.
- **Grove's core that the skill cites.** The `grove` skill in
  `skills/looper/plugins/looper/skills/grove/`: `SKILL.md`,
  `references/execute.md`, `references/decompose.md`, `references/retire.md`
  and `references/integrate-review.md`.
- **The provenance.** `skills/engineering/plugins/engineering/PROVENANCE.md`,
  the licence file in the skill's `LICENSES/`, and the pack's `README.md`.
- **The regression screen.** `skills/scripts/regression-screen/`, whose two
  tasks run `doubt-driven-development`.
- **The method.** The running log of `doubt-driven-k90`, and the cleanup
  protocol in `_corpus-review.md`. Question 9 of `review-method-k29` defines
  a substantive change. Lesson L132 of
  `launcher/docs/documentation-lessons.md` holds the owner's rule on explicit
  words.
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of the skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **A changed rule in the conversion.** Many sentences were split, and some
   lists were rebuilt. Look for a rule whose scope, force or condition moved.
   Look hardest at these passages:
   - the description in the front matter and "When NOT to use",
   - the reasons to decline a reviewer and the four cross-model properties,
   - the stop conditions and the classification of findings,
   - the red flag on validation.
2. **The renamed concepts.** The cleanup replaced "charter", "reconciler",
   "different instrument", "Diverse-lens", "Doubt theater" and other words.
   Check that each new word names the same thing everywhere, and that no rule
   now reads in two ways. Check that "task statement" and the CONTRACT that
   the reviewer receives stay apart.
3. **The new opening.** `SKILL.md` now opens with a summary of the loop.
   Check it against the stop conditions and the rules of the body.
4. **The explanation of Grove.** "Composition with Grove" now explains Grove,
   a leaf, a mandate and a `review-*` leaf. Check each statement against
   Grove's core.
5. **The handoff passage.** Check that the order of retirement and commit,
   the predicate of ownership and the routing still match Grove's core.
6. **The measurement file.** It now explains the allowance of one in-session
   reviewer that Grove once gave a producer. Check that statement, and check
   every figure against the original.
7. **The file of spawn commands.** Check the new statements of a harness,
   Codex and pi, and the change from the name "Task".
8. **The record.** Look for a rule that the record misstates, omits or adds.
   The record states the aligned rule of `looper-skills-k58` for Grove, not
   the snapshot's. Judge whether it states both correctly.
9. **The source keys.** The cleanup replaced `gstack-G2`, `superpowers-G4`
   and `wshobson-G2` with project names. Judge the claim that remains, and
   the record's open point on it.
10. **The proposals.** Judge each one, its evidence and its recommendation.
    Look for a change in the cleaned-up text that should be a proposal and is
    not.
11. **Provenance and licence.** Check the note that says "adapted", the
    section of `PROVENANCE.md` and the licence file.
