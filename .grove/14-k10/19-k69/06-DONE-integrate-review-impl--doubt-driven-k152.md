# doubt-driven-k152

**Integrates:** doubt-driven-k151

## Goal

Triage the findings of the review of `doubt-driven-development`, and apply the
findings that meet Grove's acceptance and material-risk threshold. Preserve
the owner's control over substantive policy changes.

## Context

- Read the findings from the commit of `doubt-driven-k151`, including its
  report and the disposition of the fresh clarity read. This task does not
  turn those findings into its obligations.
- The producer is `doubt-driven-k90`. Its converted skill, intended-semantics
  record and proposals are the artifacts to assess.
- The corpus-review brief's cleanup protocol governs which changes can be
  applied and which go to the engineering sitting.

## Done when

- Each finding has been verified against the artifacts and classified by the
  integration procedure.
- Valid repairs within the agreed contract are applied and verified through
  the appropriate project tasks.
- Any substantive choice is recorded for the owner's engineering sitting,
  with the semantics record and proposals consistent with the resulting text.

## Notes

This is the next sibling before `project-tools-k91`, so that the integration
reads the review's committed artifact before another cleanup can edit shared
decision material. It completes the existing corpus-review acceptance step;
it introduces no new review round or scope.

## Decisions (running log)

**The findings come from the review's commit.** On 6 December 2026 this
session read the report of `doubt-driven-k151` in commit `a955f9e5`. It
compared each finding with the cleaned-up text at `8d3d5bb9`, with the text
before the conversion, and with the record and the proposals. The test of
question 9 of `review-method-k29` decides each class. A repair that leaves
the record of what the agent must, must not or may do true is applied. A
choice between two original rules goes to the sitting as a proposal.

**F1 is a real issue, and it is repaired.** The cleanup added the opening,
and the opening named neither the alternatives to a reviewer nor Grove's
routing nor two of the three stop conditions. The new opening names them and
points to the detailed rules. The checklist "Verification" now names findings
that the agent already considered, as STOP does.

**F2 is a real issue, and it is repaired.** The word "only" in the new heading
turned a question into a condition. The heading now asks what a reviewer
would see that the agent did not, as the snapshot's paragraph does.

**F3 is an unclear statement, and a rewording repairs it.** RECONCILE used
"graded against" for a reader that weighs the findings as evidence. The red
flag used the same words for a reader whose acceptance is the finding list.
RECONCILE now says "weighs a finding list as evidence", and the red flag says
"whose acceptance is a list of findings". The record stays true, so the change
is not substantive.

**F4 is a conflict between two original rules, and it goes to the sitting.**
EXTRACT passes an assertion's claim, and step 3 forbids the CLAIM. Each
resolution changes where the agent puts the claim, so the record would change.
`proposals.md` holds the proposal.

**F5 is necessary safety work, and it is repaired.** The commands of
`references/harness-spawns.md` put the prompt in a quoted argument, and pi ran
with tools that run commands. The body's properties (c) and (d) forbid both.
The file now points to the four properties, and it warns against a quoted
argument. Its commands read the prompt from a file and run read-only.

The flags come from the help of pi 0.84.2 and codex-cli 0.172.0 on this
machine, and from pi's README. No command ran. The record already states the
properties, so it stays true. Option B of the replacement proposal now keeps
the safe forms.

**F6 is a real defect in the decision material, and it is repaired.** pi's
README for version 0.84.2 says "No sub-agents". Option A now gives a route for
a harness without a subagent tool. The route ends in the existing decline for
a harness that forbids the spawn.

**F7 is a real issue, and it is repaired in the record and the body.** The 45
tree-level findings come from all nine chains, and the reviewer wrote the task
body in five of them. The 4 of 24 in-session findings were graded a trade-off
or noise, not lost. Both texts now state those populations and categories. The
figures stay as they were.

**F8 is a wrong attribution, and it is repaired.** The removed survey, read
from Grove at the parent of `3699e04a1ed`, says that gstack-G2 and
superpowers-G4 reached the rule "do not bias the reviewer". Its wshobson-G2 is
the preset teams of reviewers, which the skill credits in the paragraph on
several reviewers. The skill, the record and `PROVENANCE.md` now say so.
`PROVENANCE.md` also no longer claims to keep source keys that no skill uses.

**F9 is a conflict between two original rules, and it goes to the sitting.**
Rule 1 of RECONCILE requires a next cycle after a change to the contract. The red flag
calls a new spawn on an unchanged artifact stalling. Narrowing the red flag
would weaken a rule, so `proposals.md` holds the proposal.

**One entry of the clarity table becomes a proposal.** A clear instruction can
also introduce branching logic, and the fresh reader paused there first. The
review named it as a candidate for the owner. The other entries stay as the
review disposed of them: each is inherited, already covered by a proposal, or
optional wording.

**The project tasks pass after the last edit.** In `skills/engineering`,
`task check` passed: the doubt check's 7 assertions and 16 controls, and
conformance alone and in the aggregate with Grove's core. At the root,
`task check:pack-form` and `task check:regression-screen` passed. The writing
checker found no hard finding in the five changed files of the pack. This
session did not run the root `check`, because no launcher file changed. The
semicolon on line 34 is in the review session's body, and this session left it.
