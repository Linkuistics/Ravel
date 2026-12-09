# maintaining-a-taskfile: intended semantics

This record states what the general skill `maintaining-a-taskfile` makes an
agent do, what it forbids the agent, and what it leaves the agent free to do.
The agent is any session that starts or continues work in a project. A review
compares each later change of the skill with this record. A change that would
make the record false is substantive, and the owner decides it.

The skill is new in `engineering-skills-k188`. That task moved its rule out of
Grove's common skill, `grove`, by the design of `practices-move-k176` and the
owner's decisions in `looper-decisions-k100`. The owner named the skill when
that design was agreed on 9 December 2026. The move changed no rule. It
replaced Grove's words with words for any session, as
`docs/adr/skills-are-layered-by-subject.md` directs.

## Sources

- **The original text.** The snapshot commit `d6f362ff` on `main` holds it, in
  the section "Reusable development tasks" of
  `looper/plugins/grove/skills/grove/references/execute.md`. That commit holds
  Grove's `main` at commit `a0e7825e`, the release commit of Grove v22.15.0.
- **Upstream.** The rule adapts no upstream text.
- **Changes before the move.** The conversion `spine-loop-conversion-k112`
  and the cleanup `spine-loop-k95` reworded the section by the writing rules.
  The cleanup explained a Taskfile in plain words. `looper-changes-k101`
  applied the owner's approved text of question 10 on the owner's
  `machine-environment` skill.
- **The move.** The section became this skill's `SKILL.md`, under two
  headings. The sentence that the Taskfile is not the task notes under
  `.grove/` stayed in Grove.

## Purpose and when the skill applies

The skill lets a session run a project's repeatable work the same way each
time. The session reads it when it starts or continues work in a project,
before its first setup, build, test or release command. The description names
the same occasions, the earliest first.

A Grove session reaches the skill through a directed load. The register of
Grove's common skill sends every session to `references/execute.md` at its
first step of work. That file's section "Reusable development tasks" loads
the skill.

## What the skill makes the agent do

- **Use the documented environment.** The session invokes reusable tasks in
  the environment that the repository and the machine's owner document.
- **Use the owner's `machine-environment` skill when it is installed.** The
  session uses it before setup or development commands. That skill chooses
  the tools and says who owns the machine's configuration. Its personal paths
  apply when the documented local setup is present. Elsewhere, the
  environment contract of the repository and the machine's owner applies.
- **Check for a Taskfile in every project.** When none exists, the session
  always suggests a repository-root `Taskfile.yml`. When one exists, it uses
  and extends it. A settled project choice stands, and the session does not
  repeat the suggestion.
- **Treat the Taskfile as the entry point for deterministic reusable work.**
  That covers setup, formatting, linting, tests, builds, checks, releases and
  other repeatable workflows. The session captures each concrete reusable
  task that the work reveals, from real needs only. It wraps existing scripts
  and tools where they already own the mechanics.
- **Use the tasks on later runs.** The session runs the tasks instead of
  having a model rebuild the command sequences. It checks a new or changed
  task before it relies on it.
- **Keep judgement explicit.** A step that needs a person's or a model's
  judgement stays explicit. A recipe may call a configured model step, supply
  its inputs and check its outputs.

## What the skill forbids

- No speculative task that no real need supports.
- No claim that a model's judgement is deterministic.
- No repeated suggestion against a settled project choice.

## What the skill leaves the agent free to do

- How many tasks to capture. The work decides it.
- Which existing scripts and tools to wrap.
- The depth that the owner's `machine-environment` skill adds. Without that
  skill, the local task and environment rules of this skill bind as they
  stand.

## What stays in Grove

The skill names no Grove task, kind, file or command, except in its
provenance comment. `references/execute.md` keeps Grove's part, in its section
"Reusable development tasks". It loads the skill at the first step of work of
every session. It states that the project's Taskfile survives the grove, and
that it is distinct from the markdown task notes under `.grove/`.

## Names that changed in the move

| Original name | Name now | Where |
|---|---|---|
| "Reusable development tasks", a section | "Maintaining a Taskfile", with two headings | the title |
| "This executable task file belongs to the project and survives the grove" | "The Taskfile belongs to the project. It stays after the work that added a task ends" | the last paragraph. The sentence on `.grove/` stays in Grove |

## Pinned wording

The engineering manifest pins two rows of this skill.
`reusable-development-tasks` pins "The Taskfile is the entry point for
deterministic reusable development work".
`taskfile-cites-machine-environment-with-fallback` pins "The local task and
environment rules below bind when the skill is absent". Both take the trigger
of the register line on starting or continuing work, in `grove/SKILL.md`.
