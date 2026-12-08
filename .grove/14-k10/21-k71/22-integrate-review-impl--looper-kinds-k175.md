# looper-kinds-k175

**Integrates:** looper-kinds-k174

## Goal

Triage the findings in the commit of `looper-kinds-k174`, the review of the
cleanup `looper-kinds-k99`, and apply the justified repairs. Preserve the
snapshot's rules. Leave substantive policy choices to the sitting
`looper-decisions-k100`.

## Context

- Read the findings from the review's commit, not from this body.
- The cleanup covers `configure-grove`, `grove-finish`, `grove-planning`,
  `grove-review-planning` and `grove-integrate-review-planning`, under
  `skills/looper/plugins/looper/skills/`, and their records under
  `skills/looper/docs/semantics/`.
- The review's body names the original snapshot, contract, proposals and
  supporting evidence. The shared clarity instructions are in
  `skills/writing/docs/clarity-reviewer.md`.
- The next sitting decides the folder's substantive proposals. This task
  neither applies those proposals nor brings forward the release rewrite.

## Done when

- Each finding has a reasoned disposition against the artifact and contract.
- Justified repairs preserve the existing rules, and the semantics records
  match them. Any substantive choice is proposed for the sitting.
- The relevant checks pass through the repository's Taskfiles, including
  the folder's checks and root `check` for changed skill text.
- No further review is cut without a concrete change or new evidence that
  requires independent challenge.

## Notes

Keep the work within the reviewed cleanup. Named dependencies can resolve a
clarity concern, and a finding may be rejected when its evidence does not
support repair. The review's length does not create an obligation.
