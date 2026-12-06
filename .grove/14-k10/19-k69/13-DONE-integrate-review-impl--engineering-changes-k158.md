# engineering-changes-k158

**Integrates:** engineering-changes-k157


## Goal

Triage the review of the engineering application and apply the findings that
meet the agreed acceptance and material-risk threshold.



## Context

- Read the findings from the commit of `engineering-changes-k157`.
- The reviewed producer is `engineering-changes-k93`, commit `5312b12e`.
- The engineering sitting `engineering-decisions-k92` holds the owner's
  decisions. The records in `skills/engineering/docs/semantics/` describe
  the approved text.

## Done when

- Each finding is verified against the artifact and classified under the
  common integration procedure.
- Each accepted correction is applied and verified. Accepted trade-offs and
  rejected findings have their reasons recorded.
- Any substantive policy choice beyond the owner's decisions returns to the
  owner. Optional improvements do not expand this task's acceptance.
- Any changed skill, record or README remains consistent with the approved
  contract, and the relevant project checks pass.

## Notes

This is the next sibling so that later edits do not stale the review's
coordinates. It completes the engineering review chain required by the root
brief's corpus review. The two approved follow-up implementation tasks retain
their own scope.

## Decisions (running log)

**The findings come from the review's commit.** On 6 December 2026 this
session read the report of `engineering-changes-k157` in commit `094678d8`.
The report raises one finding, F1. Its other notes judge the named doubts and
keep the fresh readers' marks for context. The report itself classifies those
marks as inherited and optional, so they set no repair obligation here.

**F1 is a contract stated unclearly, and it is repaired.** The six style bodies
said that the rules are "the default for a repository that has not chosen its
own". Question 5 of `engineering-decisions-k92` removed that phrase from the
six descriptions. The owner's stated reason was that a model could skip the
whole style in a configured repository. The body sentence carries the same
phrase in the same role, so that reason applies to it too. The screened skill
`coding-style-python` meets this case in the screen task `py-config`, so the
risk is material.

**The repair follows the owner's reading, and it adds no policy.** Each body
now says that each rule is the default on a point where the repository has not
chosen its own. It also says that a choice on one point does not remove the
defaults on the other points. The six records state the new wording, and each
has a section that gives the reason. No question returns to the owner, because
question 5 already settles the reading.

**No new review round.** The repair is one sentence in six files, and it
follows a reading that the owner settled. The review asked for no repeat
adversarial task. The regression screen will run on the final text of
`coding-style-python` in `screen-run`.

**Checks.** The writing checker finds no hard finding in the twelve changed
files. The engineering pack check, `check:pack-form`, the regression-screen
check and `check:regression-screen` pass. This session did not run the root
`check`, because the other components share no file with this change.
