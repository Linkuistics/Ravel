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
- The contract is that producer's task and running log, the node brief and
  the root brief. It is also question 8, the follow-ups on names and
  question 10 in `looper-decisions-k100`.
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
  agreed choices. A finding is not permission to reopen them without cause.
- The review was inspection-only. It ran no tests, build, lint or format
  command, and the graph tool refused to start. Distinguish its source-derived
  findings from any claim about a future conformance run.

## Decisions (running log)

**The basis of the triage.** The findings are in commit `0ccfe192`, in the
retired task file of `practices-move-k181`. The session checked each one
against the producer's files at `83d7a4c8` and the current source. The review
changed nothing outside `.grove/`, so the two agree. The graph tool failed to
connect, so the session read the source directly.

**Evidence: how a rule reaches a session today.** This is the session's
measurement. The ten moving rules are in `references/execute.md`. The first
register line of `SKILL.md` sends every session to that file at its first
step of work. The ownership record says that a session that opened a file
has reached every rule in it. So each moving rule binds every kind from the
first step, whatever its trigger in the file.

A search for "rescued", "false clause" and "deleting prose" found the rule
only in `references/execute.md` and in core's manifest. The same holds for
"Digest every subject" and "measured result". No other skill loads either
group early.

**Evidence: the runner reads no trigger.** This is the session's
measurement. In `skills/scripts/conformance.awk`, `bound_kinds` takes only the
file after `@` in `on(t) @ F`. It binds each kind whose loaded path holds that
file, and it never compares the trigger `t` with any text. So no conformance
run can show that a load comes at the right moment.

**F1 is a valid issue, and the session repairs the design.** The design loads
`checking-a-repository-wide-claim` only before a claim about a whole
repository. A session that removes a false clause without such a claim never
reaches `check-the-rescued-clause`, as a copy-edit session can. The
description names only claims, so a session outside Grove misses the case
too. The layering record forbids that loss: "The move keeps each current
obligation." This task's done criteria name it as well.

- The register line of `SKILL.md` directs the load before a claim about a
  whole repository, and before a session removes a false clause from prose.
- The row's predicate becomes `on(deleting prose) @ grove/SKILL.md`. It
  records the register line as the sentence that triggers the rule, as
  `verify-repo-claims-with-controls` does.
- The description names both occasions.
- The skill keeps the name that the owner chose. That is a visible
  trade-off: the name names the main activity, and the description carries
  the case of a false clause. The owner placed the six rules in this skill,
  and the finding gives no cause to reopen that.

**F2 is a valid issue, and the session repairs the design.** The design loads
`taking-a-measurement` before a session reports a measured result. Two of its
rules act before the run: "Finish every edit, then measure" and "Digest every
subject before and after". A load at the report cannot supply a digest that
the session did not take. Today the session holds the rules from its first
step.

- The register line directs the load before a session prepares a
  measurement, and before it reports or compares a measured result.
- The three rows take the trigger `on(preparing a measurement)` at the
  receiving skill. The ownership record files a rule at the first moment that
  it can apply, and preparation comes first.
- The description names the start of the run first.

**The application checks each load condition by reading.** This is the
session's judgement, from the evidence on the runner. The application reads
the register lines and the descriptions of the claim and measurement skills.
Each must name the first moment of its rules. A path check alone proves no
moment.

**F3 is a valid issue, and the session reconciles the records.** The
ownership record, `corpus-rules-have-one-owner`, asks about two subjects. It
also keeps "a rule of general working practice" in Grove's skills, with the
check of a claim about the repository as its example. The dependency record
names only the communication and process folders for a general rule. A later
author would put the moved rules back in Grove. `ADR-FORMAT.md` requires a
minimum coherent set, so this session edits both records in place.

- The layer test asks about three subjects: communication with a person, a
  project record and a working practice of implementation work.
- The order of the layers decides a rule with more than one subject. That
  extends "communication wins" to a third subject. No moving row has both a
  project record and a working practice as its subject, so it moves no rule.
- The dependency record names the engineering folder. It also keeps the
  distinction that the review asked for. `maintaining-a-taskfile` is a
  required load, and its citation of `machine-environment` stays optional.

**The application gets the consequences of the runner contract.** This is
the session's judgement, from the review's other evidence. Every run that
reads core needs the three general folders, not only the run of core. That
includes the aggregate run of each pack and `looper/scripts/check-packs.sh`.
The engine `conformance.awk` makes only `grove-*` skills into kinds, so its
inventory and path checks change with the wrapper. The control on a missing
folder names three folders.

**No further review round.** This is the session's judgement, by the rule in
`references/decompose.md`. Each repair adds an occasion that the rule already
has today, or names a folder that the owner already chose. None rethinks the
design. The review that follows `looper-changes-k101` reads the two changed
descriptions and register lines in their applied form. So no change here needs
an independent challenge of its own.

**Evidence: the records and the map agree.** This is the session's
measurement. Rows 120 and 121 of the layering record name the same occasions
as the node brief's map and the application task. The two other records name
the engineering folder.

A search for the removed sentences found none outside `.grove/`, and the same
search found the old sentence at `HEAD`. No test,
script or inventory names the three edited records. With the same flags, the
search found a known record name in the runner's comments.
