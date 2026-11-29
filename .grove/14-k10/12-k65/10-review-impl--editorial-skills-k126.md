# editorial-skills-k126

**Reviews:** editorial-skills-k77

## Goal

Challenge the cleanup of the editorial skills and of the walkthrough skill.
The family skill `editorial-family` binds the four editorial kinds `draft`,
`copy-edit`, `art` and `proof`, which run without a human. The craft skill
`writing-code-walkthroughs` serves a session of any kind. `grove-draft` is
screened. A lost rule or a wrong statement here reaches every editorial
session.

## Context

- **The original text.** The snapshot commit `bfe85a9e`, under
  `packs/writing/plugins/writing/`. Compare these files:
  - `skills/editorial-family/SKILL.md`
  - `skills/grove-draft/SKILL.md`, `skills/grove-copy-edit/SKILL.md`,
    `skills/grove-art/SKILL.md` and `skills/grove-proof/SKILL.md`
  - `craft/writing-code-walkthroughs/SKILL.md`
- **The cleaned-up text.** The same files under
  `skills/writing/plugins/writing/`. Six commits of `editorial-skills-k77`
  convert one file each, and the leaf's last commit holds the other edits.
  Compare each conversion commit with the snapshot too.
- **The contract.** The six records of intended semantics in
  `skills/writing/docs/semantics/`: `editorial-family.md`, `grove-draft.md`,
  `grove-copy-edit.md`, `grove-art.md`, `grove-proof.md` and
  `writing-code-walkthroughs.md`.
- **The proposals.** `skills/writing/docs/semantics/proposals.md`, section
  "The editorial skills and the walkthrough skill".
- **The pinned wording.** `skills/writing/plugins/writing/conformance/rules.tsv`,
  the rows whose owners are these files.
- **The spine that the skills cite.** Grove's `grove` skill in
  `skills/looper/plugins/looper/skills/grove/`: `DOCUMENT-CONTRACT-FORMAT.md`,
  `FIGURE-FORMAT.md`, `references/execute.md` and `references/retire.md`. The
  review section of the family file cites `references/execute.md` as it stood
  in Grove commit `f45c5a53`.
- **The method.** The running log of `editorial-skills-k77`, and the cleanup
  protocol in `_corpus-review.md`.
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of each skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **A changed rule.** Look for a rule, an exception, a threshold or a
   checkpoint that changed. Compare each file of the original with its
   cleaned-up form, sentence by sentence. Look hardest where the text changed
   shape:
   - the opening and the correction run of the family file,
   - the layout item of `grove-copy-edit` and the lists of `grove-proof`,
   - the declined figure of `grove-art`,
   - the table and the lists of `writing-code-walkthroughs`.
2. **The new explanations.** Check each explanation that the cleanup added
   against the spine, or against the skill that owns the term. The terms are
   a leaf, a node, a cut, a node file and the bootstrap. They also include a
   document set, an entry route, a reader checkpoint and the public seam.
3. **The split description.** The description of `writing-code-walkthroughs`
   became two sentences with the same words. Question 9 of
   `review-method-k29` counts a changed description as substantive. Judge
   which rule governs this split.
4. **The records.** Check that each record states the original. Look for a
   rule that a record leaves out or misstates. Look also for a statement that
   is true of the cleaned-up text but not of the original.
5. **The proposals.** Challenge each one. Check the proposal on the review
   section against the current spine. Challenge the recommendation on the
   current stage in a correction run. Weigh the risk of one name for two
   kinds of reference.
6. **An unflagged change.** A substantive change that the cleanup made
   without a proposal joins the proposals, for the owner.

For axis 1, give a fresh subagent only two things, as the cleanup protocol in
`_corpus-review.md` states. They are one cleaned-up skill directory and the
shared instructions of the clarity reviewer. Give each of the six skills its
own subagent. A stage skill loads the family skill, so its subagent notes the
family as a dependency. Compare each explanation with its record.

The integration, if the review cuts one, owns each correction.
