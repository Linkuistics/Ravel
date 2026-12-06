# project-tools-k154

**Integrates:** project-tools-k153

## Goal

Triage the findings of the review of the `simplify-project` and
`using-codebase-memory` cleanup, and apply the changes that meet the agreed
acceptance and material-risk threshold. Follow the corpus-review cleanup
protocol. Keep each substantive policy change for the owner's sitting.

## Context

- Read the findings from the commit of `project-tools-k153`, not from this
  task. The producer is `project-tools-k91`.
- The reviewed text is under
  `skills/engineering/plugins/engineering/craft/simplify-project/` and
  `skills/engineering/plugins/engineering/craft/using-codebase-memory/`.
- The records and proposals are in `skills/engineering/docs/semantics/`.
- The engineering sitting follows this integration. A change to a proposal
  must be ready for that sitting, rather than applied as an approved rule.

## Done when

- Each finding is verified and classified against the original, the cleaned
  text and the contract. The record distinguishes repairs, proposed policy
  changes, accepted trade-offs and rejected findings.
- The justified repairs and proposal corrections are applied. No unapproved
  substantive change is hidden in a wording correction.
- The relevant checks pass, and their evidence is recorded.

## Notes

This is the next sibling of the review so that no intervening edit moves the
review's source coordinates. The placement serves the root's corpus-review
acceptance: each cleanup is reviewed and its findings are settled before the
owner's sitting.

## Decisions (running log)

**The findings come from the review's commit.** On 6 December 2026 this
session read the report of `project-tools-k153` in commit `ed4c5f6f`. It
compared each finding with the cleaned-up text at `534f3c45`, with the
snapshot at `9d1911bf`, and with the records and the proposals. The test of
question 9 of `review-method-k29` decides each class.

**F1 is a real issue, and it is repaired.** The snapshot searches for every
"removed" name and path. The cleanup wrote "deleted", and an agent could then
skip an old path that a move or a rename left behind. The skill now searches
for what the work removed, and it says that a move or a rename removes an old
name or path. The checker treats "remove" and "delete" as one action, so a
marked departure keeps the wider word. The record and its table of changed
names now say the same.

**F2 is a real issue, and it is repaired.** The snapshot classifies an
intentional hit that is history only. The cleanup classified every hit that
stays on purpose as history, so a supported migration script could pass as
history. The skill now uses the record's words: "each intentional hit that is
history only".

**F3 is a real issue, and it is repaired.** The snapshot separates a move
from a semantic rewrite. The cleanup wrote "a rewrite of its content", which
also covers a change of spelling or form. The skill and the record now say "a
rewrite of its meaning". The table of changed names no longer claims that the
two phrases name one thing.

**F4 is a real defect in a proposal, and it is repaired before the sitting.**
The proposed description said "make every consumer agree with the change",
which can read as the consent of each user. It now says "update or preserve
every reference that a consumer uses". Its row in the comparison table states
what "reconcile" covers and the new phrase does not.

**F5 is a real gap in the original, and it goes to the sitting.** The skill
gives no next action for an agent without MCP that cannot reach the tool
schemas. A new action is substantive, so this session did not edit the
skill. The proposal on the current release now asks its session to find a
source of the parameter names that a shell can reach. Without such a source,
the text states the limit and a fallback. The record points to that proposal.

**The clarity entries stay as the review disposed of them.** S1 to S4 and C1
to C4 are inherited, already covered by a proposal, or optional wording. C2
is F5.

**The project tasks pass after the last edit.** In `skills/engineering`,
`task check` passed with exit 0: the doubt check, and conformance alone and
in the aggregate with Grove's core. At the root, `task check:pack-form`
passed. The writing checker found no hard finding in the four changed files.
This session did not run the root `check`, because no launcher file changed.
