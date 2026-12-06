# research-changes-k148

**Reviews:** research-changes-k88

## Goal

Challenge the texts of the research application that no review has read. The
owner approved five changes to the research skills in the sitting
`research-decisions-k87`. Four approved texts differ from the cleanup's
proposals, because the sitting changed them before the owner approved them.
No review has read those four texts in the skills. A changed rule here
changes how each research session writes its survey, and how each combining
session judges an agreement.

## Context

- **The text before the application.** The parent of this task's producer
  commit, under `skills/research/plugins/research/skills/`:
  `research-family/SKILL.md`, `grove-research-a/SKILL.md`,
  `grove-research-b/SKILL.md` and `grove-combine-research/SKILL.md`.
- **The text after the application.** The same skills in the producer
  commit.
- **The original text.** The snapshot commit `2136d0de`, under
  `packs/research/plugins/research/skills/`.
- **The decisions.** The running log of `research-decisions-k87` holds each
  decision in the owner's words and the full text of each approved change.
- **The proposals.** `skills/research/docs/semantics/proposals.md`. It keeps
  the cleanup's texts, so it shows how each approved text differs from them.
- **The contract.** The four records of intended semantics in
  `skills/research/docs/semantics/`.
- **The manifest.** `skills/research/plugins/research/conformance/rules.tsv`.
- **The other changed file.** `skills/research/README.md`.
- **Grove's core that the skills cite.** The `grove` skill in
  `skills/looper/plugins/looper/skills/grove/`, in particular
  `references/decompose.md` for the decomposition of a leaf and for a
  research pair.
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

The review answers these doubts. The first four are the texts that no review
has read.

1. **The split into one survey file.** In `research-family`, a research
   session now decomposes its own leaf when its question proves too big.
   "Every part adds to the one file that its kind writes." Judge whether a
   session knows what to do with that file when several parts run. Judge
   whether the rule meets the decomposition rules of Grove's core without a
   conflict.
2. **The note for each case where the search found no primary source.** The
   note now names a known item for each place that the search looked in.
   Judge whether a researcher can tell what counts as a known item and as a
   place. Judge whether the note still tells a reader how much confidence a
   claim deserves.
3. **The record of sources.** In `grove-combine-research`, the session now
   records the sources of each agreed claim and how far they are
   independent. Judge whether the session can write that record without a
   form or labels. Judge also how it meets the warning sign in the same
   paragraph.
4. **The three repaired descriptions.** The descriptions of
   `grove-research-a`, `grove-research-b` and `grove-combine-research` differ
   from the cleanup's. Judge whether each says what the session does. A
   harness shows the descriptions in its list of skills. Judge whether that
   list gives a person enough to choose a skill.
5. **Each approved change.** Compare each change in the sitting's running log
   with the new text. Each approved text must match the running log word for
   word. Look for a change that is not in the owner's text, and for a
   rejected or unapproved change.
6. **The records.** Check that each record describes the new text. Look for
   a rule that a record leaves out or misstates.
7. **The manifest.** Check the two new rows and their loads. Judge whether a
   pinned phrase is missing.

For axis 1, give a fresh subagent only two things, as the cleanup protocol in
`_corpus-review.md` states. They are one skill directory after the
application and the shared instructions of the clarity reviewer. Give
`research-family` and `grove-combine-research` a subagent each. The two kind
skills changed only in their descriptions, so the review judges those
descriptions itself. Compare each explanation with its record.

No skill of this folder is screened, so the review judges the text alone.

The integration, if the review cuts one, owns each correction.
