# sentence-in-plain-message-k215

**Integrates:** sentence-in-plain-message-k214

## Goal

Triage the findings of the review of the plain-message rule in
`asking-a-person-to-decide`. Read the findings from the commit of
`sentence-in-plain-message-k214`, not from this task's body. Apply only the
corrections that meet the agreed acceptance or material-risk threshold.

## Context

- The implementation is `sentence-in-plain-message-k207`, at commit
  `edbf4089`. Its parent is `5ad4b317`.
- The contract is
  `skills/communication/docs/semantics/asking-a-person-to-decide.md`.
  The owner's choice is the answer to the second side question in the
  running log of `design-decisions-k106`. Lessons L109, L144 and L150 of
  `launcher/docs/documentation-lessons.md` hold the evidence.
- The review is inspection evidence. It ran no test, build, lint, format,
  conformance run or harness session. Its fresh reader saw only the skill
  and `reader.md`.

## Done when

- Each finding has a disposition that its source supports, under the
  integration procedure.
- A correction that adds a rule or changes a rule's force is a
  substantive change. It goes to the owner as the cleanup protocol of the
  corpus brief directs, and it is not applied without the owner's answer.
- The pinned statement `restate-agreement-point-decisions` and the
  screened file `decision-requests.md` keep their bytes, or the change
  arranges the usual rerun.
- The record of intended semantics describes the skill as it then stands.
- The communication folder's checks and the root `check` pass.

## Notes

Findings that concern text outside the producer's change impose no repair
obligation here.
