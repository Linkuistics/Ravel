# tc-core-k122

**Reviews:** tc-core-k75

## Goal

Challenge the cleanup of the first half of `technical-communication`. Every
session that applies the writing rules holds this text, and the regression
screen measures it. A lost rule or a wrong statement here reaches each of
those sessions.

## Context

- **The original text.** The snapshot commit `bfe85a9e`, under
  `packs/writing/plugins/writing/craft/technical-communication/`. Compare these
  files:
  - `SKILL.md`
  - `always-on/instruction.md` and `always-on/reminder.md`
  - `references/practices.md`, `references/safety.md`,
    `references/procedures.md` and `references/descriptions.md`
- **The cleaned-up text.** The same files under
  `skills/writing/plugins/writing/craft/technical-communication/`, in the
  commit of `tc-core-k75`. Between the snapshot and the cleanup, two earlier
  leaves changed these files. `pack-form-k28` moved the hooks into the front
  matter, and `tc-core-conversion-k110` converted the text.
- **The contract.** The record of intended semantics,
  `skills/writing/docs/semantics/technical-communication.md`, its first half.
- **The proposals.** `skills/writing/docs/semantics/proposals.md`, its section
  for this half of the skill.
- **The hook scripts.** `scripts/tc-hook`, `scripts/tc_hook.py` and
  `scripts/ste-lint.py` in the skill. They are code, and the record describes
  their behaviour.
- **The requirements of the proposals.** The `Done when` of `tc-core-k75`,
  question 13 of `review-method-k29`, and Linkuistics/Ravel#8, with its
  suggestions for the writing rules and for the hooks.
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

1. **Did a rule, an exception or a threshold change?** Compare each file of
   the original with its cleaned-up form, sentence by sentence. Look for a
   rule that is weaker, stronger or gone. Look also for a changed example,
   count or scope. Look for a new instruction that the agent would act on.
2. **Does the new text about the hooks and the checker state what the
   scripts do?** Check each statement of `SKILL.md` about the hooks, the gate,
   the reply log and the checker. Compare it with the three scripts.
3. **Does the record state the original?** Look for a rule of the first half
   that the record leaves out. Look for a statement of the record that
   misstates the original or the scripts.
4. **Do the proposals carry what the leaf requires?** The leaf requires the
   four suggestions of issue 8 for the writing rules. It requires the four hook
   suggestions of issue 8, with the change of the record
   `documents-are-gated-replies-are-measured`. It also requires the change to
   the rule on upstream text. Check that each proposal gives the original
   text, the proposed text, the reason and the axis. Check also that each
   hook proposal states its cost to the series of the reply log. Challenge
   each recommendation inside a proposal.
5. **Is a change unflagged?** A substantive change that the cleanup made
   without a proposal joins the proposals, for the owner.

For axis 1, give a fresh subagent only two things, as the cleanup protocol in
`_corpus-review.md` states. They are the cleaned-up skill directory and the
shared instructions of the clarity reviewer. Compare the explanation of the
subagent with the record.

The subagent reads the whole skill directory. The five reference files of the
second half belong to the cleanup `tc-references-k76`, which runs after this
review. Report a finding about those files under its own heading, so that the
integration can pass it on.

The integration, if the review cuts one, owns each correction.
