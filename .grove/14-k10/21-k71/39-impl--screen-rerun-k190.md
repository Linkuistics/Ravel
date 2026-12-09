# screen-rerun-k190

## Goal

Run the regression screen again for each screened skill whose text this node
changed after `screen-run-k70`. Amend that leaf's summary report with the
results.

## Context

- `general-skill-conformance-k184` changed the text of
  `technical-communication` and `doubt-driven-development`. Its running log
  gives each change and the owner's decision to rerun the screen.
- `documents-and-figures-k186` changed the text of `grove-draft`, and it
  added the draft stage's part to this leaf. Its running log gives each
  change.
- The frozen manifest of `screen-fixtures-k63`, the task of
  `screen-harness-k64` and the summary report of `screen-run-k70`, with its
  running log on the harness versions and the models.

## Done when

- The screen ran the parts of `technical-communication`,
  `doubt-driven-development` and the draft stage, `grove-draft`, on their new
  text. Each part runs the sessions and the judges that `screen-run-k70` ran
  for that skill.
- The run used the frozen manifest of `screen-fixtures-k63` and the task of
  `screen-harness-k64`, with the screen's identifiers and frozen inputs.
- The summary report of `screen-run-k70` names the commit of each new text
  that it measured, and its results for each part.
- Each regression has a next step, as `screen-run-k70` states it. Each
  disagreement of the judges goes to the owner.

## Notes

- The changes of `general-skill-conformance-k184` change no rule. In
  `technical-communication`, each bare name of a reference file gained the
  prefix `references/`. In `doubt-driven-development`, two sentences name
  Grove's procedures in words instead of by path, and the provenance link
  lost its code span. The screen still measures the final text, as questions
  5 and 9 of `review-method-k29` require.
- The notes of `looper-changes-k101` on the screen bind this run. The
  original and simplified variants of the draft stage hold one Grove spine,
  pinned by commit, and the report names that commit. The run maps the
  renamed folder explicitly: `packs/writing` became `skills/communication`,
  and `packs/engineering` became `skills/engineering`. It supplies the
  general skills that the draft stage loads when the run happens.
- The changes of `documents-and-figures-k186` to `grove-draft` change no
  rule. The skill now also loads the general skill `writing-documents`. Its
  two citations name `document-contract-format.md` and
  `references/teaching-the-reader.md` of that skill, in place of the common
  skill's `DOCUMENT-CONTRACT-FORMAT.md` and the section "Teaching the reader"
  of `references/execute.md`. The rules of those files moved with the same
  words, except the words that named Grove.
- In a run of the draft stage, the variants need `writing-documents` beside
  the pinned spine, at the commit of the new text. The pinned spine must be a
  commit at or after `documents-and-figures-k186`, so that it no longer holds
  the moved files. A spine from before it would hold the contract format and
  the teaching rules twice. The report names that commit, and it names as a
  limitation any moved rule that a variant repeats or leaves out.
- The draft stage now loads `editorial-family`, `writing-documents` and,
  through the common skill, `maintaining-a-taskfile` and the other general
  skills that the later move slices add. Supply each general skill that the
  draft stage loads at the commit of the run.
- The screen spends subscription usage, and the owner's sign-in must be live.
  If it is not, ask the owner, and keep this leaf live.
- `person-skills-k185` added two general skills that the common skill loads
  in every session: `communicating-clearly` and `asking-a-person-to-decide`.
  `communicating-clearly` loads `writing-documents` before the first text for
  a person. The draft stage therefore loads both new skills. Supply them at
  the commit of the run, as the note above requires. No screened skill's own
  text changed in that leaf.
- `process-skills-k187` added three general skills of the process folder:
  `recording-decisions`, `writing-specs` and `keeping-the-glossary`. The
  register of the common skill loads each one under a condition, and
  `asking-a-person-to-decide` loads the first two before a decision at an
  agreement point. So the draft stage can reach all three. Supply them at the
  commit of the run, as the note above requires. No screened skill's own text
  changed in that leaf.
- `engineering-skills-k188` added four general skills of the engineering
  folder: `maintaining-a-taskfile`, `checking-a-repository-wide-claim`,
  `taking-a-measurement` and `supervising-delegated-work`. The common skill
  loads `maintaining-a-taskfile` in every session, and the other three under
  the conditions of its register. So the draft stage can reach all four.
  Supply them at the commit of the run, as the note above requires. The
  pinned spine must be a commit at or after `engineering-skills-k188`, or the
  spine and the new skills hold the working rules twice. No screened skill's
  own text changed in that leaf.
