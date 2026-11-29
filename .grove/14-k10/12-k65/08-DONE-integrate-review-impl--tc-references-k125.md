# tc-references-k125

**Integrates:** tc-references-k124

## Goal

Triage the review of the second half of `technical-communication`. Apply the
corrections that meet the agreed acceptance and material-risk bar, before the
writing folder's sitting.

## Context

- Read the findings from the commit of `tc-references-k124`, not from this
  charter. The review names the producer commit and gives the coordinates.
- The producer is `tc-references-k76`. Its original text is at `bfe85a9e`,
  under `packs/writing/plugins/writing/craft/technical-communication/`.
- The current skill is in
  `skills/writing/plugins/writing/craft/technical-communication/`.
- The intended semantics and the owner's proposals are in
  `skills/writing/docs/semantics/technical-communication.md` and
  `skills/writing/docs/semantics/proposals.md`.
- The review separates the first-half observations of its whole-skill read.
  The existing proposals already own several choices from `tc-core-k123`.
- The writing folder's sitting is `writing-decisions-k78`.

## Done when

- Each finding is checked against the source and classified as an unclear
  contract, a real issue, a visible trade-off or noise.
- The corrections that meet the agreed bar are made. Each substantive
  policy change stays a proposal for the owner, rather than being applied.
- The skill, record and proposals agree on the surviving corrections.
- Verification fits the changes and uses the project Taskfiles.
- The running log records the dispositions and verification evidence.

## Notes

Optional improvements do not widen the scope. This is a bounded integration,
not another review round. Readbacks and checker scores are not evidence of
human clarity or measured model effectiveness. The root and folder briefs
keep their existing acceptance criteria.

## Decisions (running log)

The findings are in the message of commit `d3d35c7e`. Each finding below was
checked against the producer text at `819f96e8`, the snapshot `bfe85a9e` and
the checker code. Every defect in the skill text is inherited from the
snapshot.

- **F1 is a real issue in an example.** In `verbs.md`, "The build has failed"
  became "The build failed at 10:02" or "The build fails now". The source
  gives neither the time nor a failure that holds now, so the example adds a
  fact, which the precedence order forbids. The example now gives "The build
  failed". The rule does not change, so the edit is not substantive.
- **F2 is a real issue in the text and in the record.** The checker masks a
  quotation or a code span only within one source line. Its patterns exclude
  a newline, and `_prepare` passes each line alone to the masking functions.
  A sample run showed it. A one-line quotation with a semicolon gave no
  finding and 5 words. The same quotation across two lines gave a hard
  `semicolon` finding and 8 words. A wrapped code span behaved the same way.
  In an `off` region, the wrapped quotation gave no finding and no words.
  `punctuation.md` now states the limit, in "semicolon", "word-count" and
  the paragraph on the reply log. The rule that quoted text counts nothing
  stays, and the text points to the `off` region that `SKILL.md` already
  requires for a quotation. The record states the same limit. The checker is
  vendored code, and this leaf does not change it. A change of its masking would
  be an optional later improvement.
- **F3 is a real issue in an example.** The semicolon rule, the core table of
  `SKILL.md` and the record all give a full stop as the replacement. The
  second example kept one sentence with a comma and "so". The example now
  splits the sentence and starts the second with "So". The prose now says
  "the second sentence", and it names no connector. The list of connectors
  stays in `connect-sentences`, which the text points to. The edit forbids
  nothing new: the example of
  `connect-sentences` still joins two clauses with "so". No proposal is
  needed, because no rule changes.
- **F4 is a real issue in an example.** In `descriptions.md`, the example of
  `gradual-order` lost two facts: the validator checks each row before the
  importer reads it, and the API publishes the schema. It also added a fact,
  that only valid rows reach the queue. The example now keeps both facts and
  drops the added one. The edit belongs to the first half, and the charter of
  this leaf owns it.
- **C16, C18 and C9 are F1, F3 and F4.**
- **C15 and C19 need no change here.** Both rules stay in the text and the
  record. The proposal on the test of need puts the choice of terms to the
  owner, and the sitting can clarify both readings with it.
- **C3, C4, C6 and C12 need no change here.** The existing proposals on the
  departure in the instruction, the checkpoints and the safety report already
  carry them.
- **C1, C2, C5, C7, C8, C10, C11, C13, C14 and C17 are optional polish.** They
  concern the order of explanations, plain headings, local qualifiers and
  comments. No rule is wrong, and none blocks acceptance. A later pass can
  take them from the review commit.
- **The proposals do not change.** No correction changes a rule, and no
  proposal quotes a corrected passage.
- **Verification before the commit.** `task check` in `skills/writing`
  passed: the checker's self-test, the hook lint and both conformance runs.
  The root `task check` passed each step through `check:pack-form` and the
  screen's own tests. Then `check:regression-screen` refused, because the
  working tree changed a screened skill with no commit. The producer met the
  same prerequisite. That step and the two Universal Grammar checks run
  after the commit. The checker reports no hard finding in each edited file.
