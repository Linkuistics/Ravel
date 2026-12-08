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

## Decisions (running log)

**The findings come from commit `00b589f4`.** The review gives four findings,
R1 to R4. This session checked each against the cleaned text, the snapshot `d6f362ff`
and the sources that the review cites.

**R1 is a real issue, and this session repairs it.** The original said only
that `request.prompt` holds "the mandate". The cleanup explained the mandate
as the instruction that names the session's leaf. But `policy.md` says that a
`grove run` job has no task file and no task identity. `looper/docs/USAGE.md`
line 201 calls the prompt of every route "your mandate".

The repair keeps the
word and its explanation, and it scopes the leaf to a lifecycle session. The
record's settled reading changes with it. No rule changes.

**R2 is a real issue, inherited from the snapshot, and this session repairs
it.** `model-selection.md` names `examples/grove-review.ts`. The skill admits
only Ravel 2.x, and `looper/assets/ravel-policy/README.md` assigns the `.ts`
example to Ravel 1.x and the `.rhai` example to Ravel 2.x. `policy.md` and the
record already name `grove-review.rhai`.

The repair names the `.rhai` file.
No test pins the reference. It is a broken reference, not a policy choice.

**R3 is a contract stated incompletely, and this session repairs the
record.** `policy.md` keeps five obligations that the record omits.

The agent
authorises imported code before activation. It grants only the environment
names that the selection code reads. It adapts the fixture for absolute
commands or wrappers. It verifies the prompt and the context when selection
reads them. It inspects the selection before the fixtures run. The record
gains these rules, and the skill text does not change.

**R4 is a contract stated unclearly, and this session repairs the sentence.**
The planning sentence keeps its original words, "Tie each prerequisite to the
next working behaviour and its finite handoff". The reader could not say what
to write.

`grove/references/decompose.md` lines 20 to 24 state the intended
requirement: name the acceptance step, the present obstacle and the finite
handoff that lets the dependent task proceed. The repair states that
requirement through the existing reference, and it adds no form, field or
gate. The record's open point closes.

**No further review is cut.** The four repairs restore or state existing
rules, and none redesigns a skill. The sitting `looper-decisions-k100` keeps
every substantive proposal.

**The checks pass after the repairs.** The writing checker reports no hard
finding on the changed files. The root `task check` exits 0, and it includes
the check of `skills/looper` with its conformance controls.
