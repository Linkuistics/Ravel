# sentence-in-plain-message-k214

**Reviews:** sentence-in-plain-message-k207

## Goal

Check how a session asks a person to decide when a spec or a decision
record will hold the decision. Can a session follow the skill and still
use a dialog with fixed options if the dialog offers a box for a note?

## Context

- Compare the skill in commit `5ad4b317bc98db85d21ad1f5e5519efd6b628f24`
  with the same file in the producer's commit. The path in both is
  `skills/communication/plugins/communication/craft/asking-a-person-to-decide/SKILL.md`.
- The contract is `skills/communication/docs/semantics/asking-a-person-to-decide.md`.
  Its Sources section traces the original rules to the Grove snapshot
  `d6f362ff`, at `looper/plugins/grove/skills/grove/references/execute.md`.
  The pack's proposals are in `skills/communication/docs/semantics/proposals.md`.
- Read the second side question and the owner's answer in
  `design-decisions-k106`. Lessons L144 and L150 in
  `launcher/docs/documentation-lessons.md` give the evidence.

## Done when

- Apply the review protocol in the corpus brief. Include the fresh reader
  and judge clarity for a person, effectiveness for the model and fitness
  for the skill's purpose.
- Compare the checklist, the full rule, the example and the contract.
  Test their meaning for a choice between options, approval of a spec
  and a decision outside an agreement point. What can the session record
  if the reply contains only the choice?
- Check the pinned statement against the original and the row
  `restate-agreement-point-decisions` in
  `skills/communication/plugins/communication/conformance/rules.tsv`.
  Check the scope of the change against the producer's task.
- Report each finding with its location and consequence.

## Notes

Give the fresh reader only the skill and the instructions in
`skills/communication/plugins/communication/skills/grove-clarity-review/reader.md`.
