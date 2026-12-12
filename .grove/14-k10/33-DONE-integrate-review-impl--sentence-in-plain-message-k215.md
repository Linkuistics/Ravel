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

## Decisions (running log)

**The medium was ambiguous (F1 and F2).** The owner chose the
task in the second side question of `design-decisions-k106`. L144 describes
a dialog that asked for a note but got only the choice. L150 describes a
request before a dialog with the same result.

The word "fixed" turns those observations into a claim about what a tool
can return. The checklist
also uses "plain" for simple language. Specify one message outside the
options dialog in both places, including when the dialog offers a note.
This preserves the medium already required at an agreement point.

In a rehearsal with a prepared dialog and a release deadline, the draft
without guidance asked "what tipped the balance?" The checklist alone
led to "can you give your reason in one sentence?" Both used chat. Only
the full skill elicited a request to describe what happens to a backup.
The checklist should say what the person's sentence restates.

**The gap in the record needs the owner (F3).** The rule says to record the
restatement. A person can approve a decision without giving one, as in
L109. The reader checks for the accepted summary beside the reply.

The skill does not require that record. Question 9 of `review-method-k29`
reserves a new duty for the owner. Propose the rule for this case alone.
A sentence that reveals a misunderstanding is a different case. These
examples give no basis for a new procedure for that case.

The writing sitting closed before this skill moved. A sibling sitting in
the corpus review can take this one proposal to the owner, as the root
brief requires. Only approval calls for an application step.

**One example is a trade-off (F4).** Keep one example for a choice.
The preceding rule
already covers spec approval, and step 7 of `decision-requests.md`
explains what the sentence says. Label the example for its case. The
full-skill rehearsal applied the rule to a spec without another example.

**The record needs a correction (F5).** The table describes the
original move in `person-skills-k185`. Distinguish those edits from the
later decision on the medium. Keep the three original rows together so
that the intervening paragraph no longer hides two rows from the table.

**A second attribution is optional (F6).** The comment credits the earlier
move. The Sources
section already names the later decision and both lessons. Keep that
single pointer to the evidence. The other reader notes concern unchanged
text outside the review's scope.

**The owner decision is next.** The new proposal is separate from those
decided on 4 December. The sitting `agreement-without-restatement-k216`
keeps the corpus review open. The tree adds no review of unchanged work.

**Rehearsals after the edit.** Two fresh agents used the checklist alone
and three used the full skill. All five used a chat message for both the
log decision and the backup spec. Each asked for the choice and a
restatement together. All five kept the options dialog for the demo time.

These drafts under time pressure do not show how a person would reply.

## Verification

The graph client refused to start alongside an unverified generation.
The evidence comes from the review commit and direct source reads.
The pinned statement, the conformance manifest and the screened file
matched the producer, its parent and the review byte for byte.

The first root check stopped in the launcher. In
`worker_reap_admission_cancellation_hup`, the worker missed the
one-second deadline before it could exceed the output limit. The same
test passed alone in 0.685 seconds. All tracked file digests matched
across the run.

The communication check and the full root check passed. The second run
used four workers and allowed one retry. No test needed it. The launcher
passed all 518 tests it ran without Rhai and all 922 in the default build.
Those include each test that ran on the first attempt. The cancellation
test took 0.614 seconds in the default build.

The screen runner used the jj working copy at `ebddb72d` through
`SCREEN_SIMPLIFIED_COMMIT`. The SHA-256 digests of all 9,746 tracked files
matched before and after the checks. Only the task notes and retirement
changed afterwards. The writing checker found no hard errors in the
skill, its record or the new proposal.
