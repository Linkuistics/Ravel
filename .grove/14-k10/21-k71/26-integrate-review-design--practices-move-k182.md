# practices-move-k182

**Integrates:** practices-move-k181

## Goal

Triage the findings of `practices-move-k181` and apply the justified repairs
to the design before `looper-changes-k101` applies it.

## Context

- Read the findings from the commit that names `practices-move-k181`, in that
  review's retired task file. Its running log holds F1 to F3, their source
  locations, counterexamples and acceptance connection. Do not take this
  task's body as a restatement of those findings.
- The reviewed producer is `practices-move-k176`, commit `83d7a4c8`.
- The contract is that producer's task and running log, the node brief, the
  root brief, and question 8, the follow-ups on names and question 10 in
  `looper-decisions-k100`.
- The design lives in `docs/adr/skills-are-layered-by-subject.md` and the
  engineering sections of this node's brief. Read the related ownership and
  optional-dependency records named by the review.

## Done when

- Each finding is checked against its source and classified by the
  integration's acceptance threshold.
- Each valid finding has a bounded design repair, or a visible accepted
  trade-off against the agreed bar. Every rejected finding has its reason.
- The decision-record set and the split map agree. Their load conditions
  preserve when each rule first binds, for Grove sessions and for a session
  that finds a general skill by its description.
- The application task has the instructions it needs to apply the repaired
  design and check the relevant conditions.

## Notes

- This is design integration. The application owns production changes and
  the post-application checks. The owner's four skills and their names are
  agreed choices; a finding is not permission to reopen them without cause.
- The review was inspection-only. It ran no tests, build, lint or format
  command, and the graph tool refused to start. Distinguish its source-derived
  findings from any claim about a future conformance run.
