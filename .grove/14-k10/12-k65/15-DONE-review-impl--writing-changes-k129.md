# writing-changes-k129

**Reviews:** positive-instructions-k128

## Goal

Challenge the texts of the writing pack that the owner did not see in their
final words. The owner approved the policy of each one in the writing
sitting, but the application wrote or recast the words afterwards. The
application ran as two slices, `writing-changes-k79` and
`positive-instructions-k128`, and this review covers the texts of both. A lost
restriction here reaches every session that writes by the pack, and every
later cleanup that the clarity reviewer judges.

## Context

- **The texts under review.**
  - The recast of the pack's instructions in positive form. It covers the
    files under `skills/writing/plugins/writing/` and the shared instructions
    of the clarity reviewer, `skills/writing/docs/clarity-reviewer.md`.
  - The file `references/decision-requests.md` of `technical-communication`,
    from question 3 of the sitting.
  - The block of reader lines and the `coded-reference` line of
    `always-on/instruction.md`, from question 5 and its correction.
  - The rule `positive-instruction` in `references/practices.md`, and its
    line in the instruction, from question 10.
- **The text before the recast.** Commit `f37b02e0`, which ends the first
  slice `writing-changes-k79`. Compare each file of the recast with its form
  at that commit.
- **The text before the first slice.** The snapshot commit `bfe85a9e`, under
  `packs/writing/`, for the texts of questions 3, 5 and 10.
- **The cleaned-up text.** The commit that retires
  `positive-instructions-k128`.
- **The contract.** The records of intended semantics in
  `skills/writing/docs/semantics/`, and above all `technical-communication.md`.
- **The owner's decisions.** Questions 3, 5 and 10 of the running log of
  `writing-decisions-k78`, with the owner's words. The running logs of
  `writing-changes-k79` and `positive-instructions-k128` give the method.
- **The pinned wording.** `skills/writing/plugins/writing/conformance/rules.tsv`
  and its list of removed paraphrases, `removed-paraphrases.tsv`, beside it.
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of each text.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **A restriction that moved.** A positive action can cover less or more
   than the prohibition that it replaced. Compare each recast sentence with
   its form at `f37b02e0`. Look for a qualifier that now implies a case that
   the old text did not mean. Look also for an exact restriction that is gone.
2. **The classification.** Look for an imperative prohibition in text for a
   model that still stands alone. Look also for a recast of text for a
   person that should keep its direct "Do not" before a danger.
3. **Rules that must agree.** Check that these agree with each other: the
   rule `positive-instruction`, the list rule of `references/sentences.md`,
   and the rules `command-first` and "Where and when to write safety text" in
   `references/safety.md`. Check the example of a prompt for another model
   against them.
4. **The owner's words.** Check each text of questions 3, 5 and 10 against
   the decision in the owner's words. Look for a meaning that the decision
   did not approve.
5. **The records.** Check that each record states the current text. Look for
   a record that states a rule that the text no longer carries.
6. **An unflagged change.** A substantive change without the owner's
   approval joins the proposals, for the owner.

For axis 1, give a fresh subagent only two things, as the cleanup protocol in
`_corpus-review.md` states. They are one cleaned-up skill directory and the
shared instructions of the clarity reviewer. The clarity reviewer's
instructions are themselves under review. So give a second subagent that file
alone, and ask it to explain the task that the file sets.

The integration, if the review cuts one, owns each correction.
