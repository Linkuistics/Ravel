# taking-a-measurement: intended semantics

This record states what the general skill `taking-a-measurement` makes an
agent do, what it forbids the agent, and what it leaves the agent free to do.
The agent is any session that runs a suite, a script or a sweep and reports
what it measured. A review compares each later change of the skill with this
record. A change that would make the record false is substantive, and the
owner decides it.

The skill is new in `engineering-skills-k188`. That task moved its rules out
of Grove's common skill, `grove`, by the design of `practices-move-k176`, as
`practices-move-k182` changed it, and the owner's decisions in
`looper-decisions-k100`. The owner named the skill when that design was
agreed on 9 December 2026. The move changed no rule. It replaced Grove's
words with words for any session, as
`docs/adr/skills-are-layered-by-subject.md` directs.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it, in
  the section "The provenance of a measurement" of
  `looper/plugins/grove/skills/grove/references/execute.md`. That commit holds
  Grove's `main` at commit `a0e7825e`, the release commit of Grove v22.15.0.
- **Upstream.** The rules adapt no upstream text.
- **Changes before the move.** The conversion `spine-loop-conversion-k112`
  and the cleanup `spine-loop-k95` reworded the section by the writing rules.
  The cleanup explained a digest in plain words.
- **The move.** The section became this skill's `SKILL.md`.

## Purpose and when the skill applies

The skill lets a session report a number that describes what it meant to
measure. The session reads it before it prepares a run of a suite, a script
or a sweep. It reads it also before it reports a measured result, and before
it compares two runs. The description names the same occasions, the earliest
first. Two rules act before the run, so a later load could not supply them.

A Grove session reaches the skill through a directed load. The register of
Grove's common skill loads it before a session prepares a measurement, and
before it reports or compares a measured result.

## What the skill makes the agent do

- **Treat a suite, a script or a sweep as an instrument.** An instrument that
  the session adjusts while it reads has not read anything.
- **Finish every edit, then measure.** The session edits no script or input
  while a run reads it, however harmless the edit looks. A restart costs less
  than a run that it has to discard.
- **Digest every subject before and after the run, and name those files.**
  The subjects are everything that the run reads, including its manifest,
  its notes of exclusions and its fixtures. A run whose subject moved does not
  measure what it reports on.
- **Give each measurement one writer.** Two runs that append to one output
  produce a reading that contradicts itself.
- **Wait for the work, not the launcher.** A launcher's return shows that the
  launch succeeded. It shows nothing about whether a background job finished.
- **Confirm a rerun item by item.** The session compares the record of each
  item, not the totals. Without a record of each item, the rerun confirms
  nothing.

## What the skill forbids

- No edit of an instrument or its subjects during a run.
- No reading from two writers in one output.
- No inference that a background job finished from its launcher's return.
- No rerun confirmed by matching totals alone.

## What the skill leaves the agent free to do

- The choice of digest and of the files that it names, as long as they cover
  every subject of the run.
- Whether to restart a run after an edit or to discard it.

## What stays in Grove

The skill names no Grove task, kind, file or command, except in its
provenance comment. No Grove operation stays: the register line of
`grove/SKILL.md` directs the load at each occasion.

## Names that changed in the move

| Original name | Name now | Where |
|---|---|---|
| "The provenance of a measurement", a section | "Taking a measurement" | the title |
| "The section above is about the pattern you searched for" | "The `checking-a-repository-wide-claim` skill is about the pattern you searched for" | the opening |

The pinned sentence on a background job says "launched", and the agreed
description says "start". So that paragraph marks a departure from the
writing rule `synonym-rotation`.

## Pinned wording

The engineering manifest pins three rows of this skill. Each takes the
trigger "preparing a measurement", in this skill.

| Row | Pinned phrase |
|---|---|
| `measure-a-frozen-subject` | "an instrument you adjust mid-reading has not read anything" |
| `one-measurement-one-writer` | "never infer that a background job has finished from the return of the thing that launched it" |
| `re-run-is-confirmed-item-by-item` | "Confirm a re-run item by item, not by matching totals" |
