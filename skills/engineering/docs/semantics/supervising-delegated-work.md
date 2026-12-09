# supervising-delegated-work: intended semantics

This record states what the general skill `supervising-delegated-work` makes
an agent do, what it forbids the agent, and what it leaves the agent free to
do. The agent is any session that delegates work to a subagent or a
background job. A review compares each later change of the skill with this
record. A change that would make the record false is substantive, and the
owner decides it.

The skill is new in `engineering-skills-k188`. That task moved its rules out
of Grove's common skill, `grove`, by the design of `practices-move-k176` and
the owner's decisions in `looper-decisions-k100`. The owner named the skill
when that design was agreed on 9 December 2026. The move changed no rule. It
took the general part of one section, as
`docs/adr/skills-are-layered-by-subject.md` directs.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it, in
  the section "Visible delegated work" of
  `looper/plugins/grove/skills/grove/references/execute.md`. That commit holds
  Grove's `main` at commit `a0e7825e`, the release commit of Grove v22.15.0.
- **Upstream.** The rules adapt no upstream text.
- **Changes before the move.** The conversion `spine-loop-conversion-k112`
  and the cleanup `spine-loop-k95` reworded the section by the writing rules.
  The cleanup explained the supervisor and its completion authority in plain
  words.
- **The move.** The general part of the section became this skill's
  `SKILL.md`, under two headings. The part on Grove's command for one-shot
  work stayed in Grove.

## Purpose and when the skill applies

The skill lets a session hand work to a subagent or a background job and
still answer for it. The session reads it before it starts delegated work.
Its rules also bind while the session watches that work and when it reports
it. The description names the same occasions, the earliest first.

A Grove session reaches the skill through a directed load. The register of
Grove's common skill sends a session that delegates work to the section
"Visible delegated work" of `references/execute.md`. That section loads the
skill.

## What the skill makes the agent do

- **Keep each delegated task visible.** The session announces the purpose of
  each background, delegated or spawned task. Where the harness has a
  nested-task UI, it shows each task's progress there. It reports the outcome
  of each task.
- **Keep progress inline without a view.** When no embedded UI or pane is
  available, the session keeps inline progress and a log.
- **Keep control in the parent session.** The supervisor, the parent session
  that delegated the work, keeps the terminal and its panes. A child does not
  inherit the terminal, the multiplexer connection or the completion
  authority, the right to run the commands that end the parent's session.

## What the skill forbids

- No delegated task without an announced purpose and a reported outcome.
- No silent detachment.
- No child that inherits the parent's terminal, multiplexer connection or
  completion authority.

## What the skill leaves the agent free to do

- Whether to delegate, and to which kind of helper.
- How to show progress, within what the harness offers.

## What stays in Grove

The skill names no Grove task, kind, file or command, except in its
provenance comment. `references/execute.md` keeps Grove's part, in its section
"Visible delegated work". That section loads the skill before a session
delegates work. It sends external one-shot work to `grove run`, with a kind
that the owner's policy routes. It names the live transcript and the
persistent log as the baseline.

In a supported active multiplexer, `--ui auto` can add a view. Grove enforces the skill's rule on the terminal
for a `grove run` child. It runs the child as a detached job, and it removes
the multiplexer variables and the loop controls from the child's environment.

## Names that changed in the move

| Original name | Name now | Where |
|---|---|---|
| "Visible delegated work", a section | "Supervising delegated work", with two headings | the title |

The sentences of the general part keep their words. Only their order
changed: the inline progress and the log follow the visibility of each task.

## Pinned wording

No row pins a phrase of this skill, and the engineering manifest has no row
whose owner is this skill. No Rust test or script pins its text.
