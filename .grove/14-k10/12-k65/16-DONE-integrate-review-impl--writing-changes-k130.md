# writing-changes-k130

**Integrates:** writing-changes-k129

## Goal

Triage the findings of the review of the writing application's final wording.
Apply the corrections that meet Grove's acceptance and material-risk bar.
Read the findings from the commit of `writing-changes-k129`, not from this body.

## Context

- The application ran in `writing-changes-k79`, ending at `f37b02e0`, and
  `positive-instructions-k128`, ending at `39d89cb1`.
- The reviewed texts are under `skills/writing/plugins/writing/`, and the
  shared instructions are `skills/writing/docs/clarity-reviewer.md`.
- The owner's decisions are in the running log of `writing-decisions-k78`.
- The records and proposals are under `skills/writing/docs/semantics/`.
- The review separates a material finding from optional clarity observations.
  Its evidence is inspection and two fresh model readers, with no new trial.

## Done when

- Each finding has a disposition supported by the source, under the
  integration procedure.
- Each surviving correction is applied and verified. The skill text, its
  record, the shared instructions and any pinned wording agree.
- The owner's approved conditions stay intact. Any new substantive choice
  remains a proposal for the owner.
- The relevant checks pass, and the evidence states what each establishes.

## Notes

This bounded integration serves the root's reviewed-corpus acceptance and
allows the writing node to close against its brief. Optional polish creates
no new review round or evaluation campaign. The approved hook mechanisms
remain the work of the node `hook-checks`.

## Decisions (running log)

- **F1, the condition for a restatement: a contract stated unclearly. Fixed.**
  The source shows it. The decision-request item of
  `skills/writing/docs/clarity-reviewer.md` defers to the item on an
  agreement point. That item never said which decisions qualify. Only the
  source map named the condition, and the reviewer need not apply that map.
  The item now opens with the owner's condition from question 3 of
  `writing-decisions-k78`: a spec or a decision record will hold the
  decision. The new sentence copies that condition and adds no wider
  definition. The skill's `decision-requests.md`, its record and the source
  map already state the same condition. No row of `rules.tsv` pins the item.
- **The skill reader's marks: noise for this session, or approved limits.**
  The checker-clean shortcut is the procedure that question 16 approved. The
  reader line before a question is the owner's exact text. The other marks
  are inherited first-read costs, and the review found no loss of the
  contract. No change follows.
- **The marks of the reader of the shared instructions: a visible trade-off
  of an isolated read.** Five marks remain. They concern descendant files, a
  local term beside an outside dependency, the threshold for a mark and
  "stating" a term. The fifth is a copy whose source is outside the
  directory. A fix here would set new policy for the reviewer. `clarity-kind-k74` now points to them instead.
- **Verification.** The checker reports 0 hard findings on the edited file,
  before and after the edit. `task check` in `skills/writing` passes. It runs
  the checker's self-test, the ShellCheck lint of `tc-hook` and the
  conformance manifest. The manifest check reads the skills, not the shared
  instructions, so it shows only that no pinned wording moved. No fresh
  reader reran, and no human read the new sentence.
- **The writing node closes.** Each condition of `writing-review-k65` holds.
  Seven records exist, each review chain is settled, the sitting decided every
  proposal, and the application ran. The hook changes went to `hook-checks`,
  and the shared instructions now carry the approved condition. Its notes need
  no promotion. `hook-checks` cites the sitting, the skill now converts
  upstream prose, and `screen-run` holds the screen.
