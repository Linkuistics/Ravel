# tc-references-k124

**Reviews:** tc-references-k76

## Goal

Challenge the cleanup of the second half of `technical-communication`. The
five files of this half hold the rules for words, verbs, sentences,
punctuation and noun clusters. Every session that applies the writing rules
can read them, and the regression screen measures the skill. A lost rule or
a wrong statement here reaches each of those sessions.

## Context

- **The original text.** The snapshot commit `bfe85a9e`, under
  `packs/writing/plugins/writing/craft/technical-communication/`. Compare these
  files:
  - `references/words.md`, `references/verbs.md` and
    `references/sentences.md`
  - `references/punctuation.md` and `references/noun-clusters.md`
- **The cleaned-up text.** The same files under
  `skills/writing/plugins/writing/craft/technical-communication/`, in the
  commit of `tc-references-k76`. The conversion leaf
  `tc-references-conversion-k111` reworded them before the cleanup. That
  commit also changed `SKILL.md`. Compare its diff of `SKILL.md` too.
- **The contract.** The record of intended semantics,
  `skills/writing/docs/semantics/technical-communication.md`. Its second
  half covers these files. Its first half covers the rest of the skill, and
  `tc-core-k122` reviewed that half.
- **The proposals.** `skills/writing/docs/semantics/proposals.md`, its
  section for the other reference files.
- **The checker.** `scripts/ste-lint.py` in the skill. It is code, and
  several passages of these files describe what it does.
- **The requirements of the proposals.** The `Done when` of
  `tc-references-k76`, and finding 2 and the suggestion on `domain-terms` of
  Linkuistics/Ravel#8.
- **The passages that the first review passed on.** The body of
  `tc-references-k76` lists C13 to C18, with coordinates at commit
  `79acd6fd`.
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
   count or scope, and for a new instruction that the agent would act on.
   Check each replaced example against the rule that it illustrates.
2. **Do the statements about the checker state what it does?** Check each
   statement of these files about the checker against `ste-lint.py`. The
   statements cover the word count, code spans and quoted text. They also
   cover the reply log and its two fields, the verb groups and the patterns
   of each hard rule. Run
   the checker on a small sample where the code alone does not settle a
   statement.
3. **Does the record state the original?** Look for a rule of these files
   that the record leaves out or misstates. Look also for a statement of the
   record that is true of the cleaned-up text but not of the original.
4. **Does the proposal carry what the leaf requires?** The leaf requires the
   test of need for `domain-terms` from issue 8. Check that the proposal
   gives the original text, the proposed text, the reason and the axis.
   Challenge its recommendation on the reach of the test, and its scope.
   Check how it fits the proposals on the reader and on coded references.
5. **Is a change unflagged?** A substantive change that the cleanup made
   without a proposal joins the proposals, for the owner.

For axis 1, give a fresh subagent only two things, as the cleanup protocol in
`_corpus-review.md` states. They are the cleaned-up skill directory and the
shared instructions of the clarity reviewer. Compare the explanation of the
subagent with the record.

The two halves share one record, so the subagent reads the whole skill. A
finding about a file of the first half goes under its own heading.

The integration, if the review cuts one, owns each correction.
