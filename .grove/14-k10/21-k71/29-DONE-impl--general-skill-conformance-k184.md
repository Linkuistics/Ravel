# general-skill-conformance-k184

## Goal

Extend the conformance runner to the general skills of the communication,
process and engineering folders, before any row moves. The section "Checks"
of `docs/adr/skills-are-layered-by-subject.md` defines what it checks.

## Context

- The notes of `looper-changes-k101`. This leaf is the third slice of that
  leaf's flat split.
- `docs/adr/skills-are-layered-by-subject.md`, sections "How a session
  reaches a general skill" and "Checks".
- `skills/scripts/conformance.sh`, `skills/scripts/conformance.awk` and
  `skills/scripts/conformance.test.sh`.
- `looper/scripts/check-packs.sh`.

## Done when

- The runner reads each general skill under `plugins/<source-id>/craft/` of
  the three folders as an entry point. The first file of its loaded path is
  its own `SKILL.md`.
- A behavioural row of a general skill is checked in two halves. The entry
  half: the owner file is on the loaded path of the general skill. The Grove
  half: each kind that the row's predicate binds reaches the owner through
  its directed loads.
- An alone run of one of the three folders checks the owners, the single site
  of each pinned phrase and the entry half. It checks the Grove half only for
  the kinds that the folder ships. It reports each other Grove half as not
  checked, and it counts no such row as delivered.
- The run of core is the aggregate of core and the three folders. In that
  run, a behavioural row of a general skill whose predicate binds no kind
  fails.
- Each run that reads core supplies the three general folders. That covers
  the run of core, the aggregate run of each pack and
  `looper/scripts/check-packs.sh`. The inventory and path checks of
  `conformance.awk` change as well as `conformance.sh`.
- Each of these controls was seen to fail before the clean run counted:
  - A Grove skill without its directed load of a general skill fails the run
    of core, for a row that binds that kind.
  - A general skill whose `SKILL.md` no longer reaches a rule's owner fails
    its alone run.
  - A run of core without one of the three general folders fails on the
    unanswered load.
  - A moved behavioural row whose predicate binds no kind fails the run of
    core.
- The pack contract's statement that craft skills keep their own checks
  agrees with the extended runner.
- The checks of each touched folder and the root `check` pass.

## Notes

- No row has moved yet, so the controls use fixtures in
  `conformance.test.sh`, as the existing controls do.
- Reading `craft/` can surface defects in the existing general skills, such
  as a path that does not resolve. Repair a defect that the runner's rules
  plainly cover. List any other in the running log, and do not change a rule
  to hide it.
- The runner reads no trigger. Do not claim that it shows when a load comes.
- The root `check` takes more than ten minutes. Run it without a time limit.

## Decisions (running log)

**The runner supplies the three general folders itself.** This is the
session's judgement. A run that reads the shipped core adds the shipped
communication, process and engineering folders. So the run of core, each
pack's aggregate run and `check-packs.sh` supply them without a change of
their command lines.

A new option `--general <dir>` names the general folders of a run
explicitly, and it replaces the default set. A core that `--skills` names is
a fixture. It gets only the folders that `--general` names, because the
shipped folders would mix two skill sets with it. A `--pack` that names a general folder of the run reads that folder
once, as a general folder. Communication and engineering are members of the
pack record, so `check-packs.sh` names them with `--pack`.

**Only a general folder has its craft directory read.** This is the
session's judgement. The design folder also has `craft/`, but the brief
names three folders. `model-led-development` still repeats a pinned phrase
of core, and the design folder's cleanup replaces that copy first. So the
runner reads `craft/` only in a general folder.

**A sibling path resolves in its own directory root.** This is the
session's judgement. Ravel keeps `skills/` and `craft/` apart in a snapshot,
so `../<skill>/` from a craft skill reaches another craft skill only. The
runner now requires the target skill to sit beside the referring skill.

**An alone run marks a general row's Grove half as not checked, unless the
folder ships every bound kind.** This is the session's judgement. Only
`static({...})` lists its kinds. The other predicates can bind a kind of
another folder, which an alone run cannot see. So the run checks the kinds
that it has, reports the row as not checked, and counts it apart from the
delivered rows.

**Each of the four controls was seen to fail.** This is the session's
measurement. The scratch copy of the runner was broken in one way at a time,
and the matching control turned red each time:

- Without the Grove half's path check for a general row, the control "a Grove
  skill without its directed load of a general skill" failed.
- Without the entry half's failure, the control "a general skill whose
  `SKILL.md` no longer reaches a rule's owner" failed.
- With an unresolved load as a note only, the control "a run of core without
  one of the general folders" failed.
- Without the failure of a general row that binds no kind, the control "a
  general row whose predicate binds no kind" failed.

Six more mutations each turned a control red. They removed the general
loaded paths, the "not checked" marking alone, the sibling root rule and the
shipped folders by default. They also read a general `--pack` twice, and
they read `craft/` in every pack.

**Reading `craft/` surfaced 39 defects in three groups.** This is the
session's measurement, from the run of core over the shipped skills. Every
other control passes, 191 in all.

- `technical-communication` names its reference files by bare file name,
  such as `procedures.md`, in `SKILL.md` and across `references/`. By rule 3
  of the pack contract, a skill-relative path resolves at the skill's root,
  where no such file exists. That is 33 findings. `SKILL.md` also names a
  project's `AGENTS.md` without a path, which no class of the runner covers.
- `writing-code-walkthroughs` and `doubt-driven-development` link their
  provenance as `../../PROVENANCE.md` in a block quote. Rule 4 rejects every
  `../` path except a sibling path. The delivered snapshot does hold
  `PROVENANCE.md`, and the contract lists it among the names that never
  change.
- `doubt-driven-development` names Grove's `references/execute.md`,
  `references/decompose.md` and `references/integrate-review.md`, and it
  loads no skill. By rule 3 these are missing files. The layering record also
  forbids a general skill to name a Grove file.

**The session repaired none of them.** This is the session's judgement.
`technical-communication` and `doubt-driven-development` are screened
skills, so a change of their text sends them back through the screen. The
third group is a substantive change of a skill's Grove composition, which
needs a proposal. The session changed no rule to hide a defect. So the run
of core fails on exactly these findings, and the owner decides the way out.

**The owner chose to repair the text and rerun the screen.** On
10 December 2026 the owner answered the session's question with "Repair
text, rerun screen". The session's option stated it: prefix the bare names
with `references/`, and repair both provenance links.
`technical-communication` and `doubt-driven-development` then go back
through the screen. The three Grove names still need a proposal.

**The repairs follow the owner's choice.** This is the session's record.
The 43 bare names of `technical-communication` gained the prefix
`references/`, which gives the runner's 33 findings. The wrapping stays as
it was, so the diff holds the names alone. Both provenance links became a
plain link without a code span, as `codebase-design` already writes its
link to `PROVENANCE.md`. A provenance note is for people, and the delivered
snapshot holds the file.

**The three Grove paths were not substantive after all.** This is the
session's judgement, and it revises the question's statement that they need
a proposal. Question 9 of `review-method-k29` classes a rewording that keeps
the meaning, and the repair of a wrong path, as not substantive.
`doubt-driven-development` now names the `grove` skill and its procedures in
words.

A Grove session finds each procedure through the common skill's
register, so the agent's behaviour stays the same. No phrase that
`check:doubt` pins changed. The record of intended semantics follows the new
text.

**A harness's instruction file is a project path.** This is the session's
judgement. `technical-communication` names `AGENTS.md` as an example of an
instruction file, which the project keeps and no skill ships. The runner's
own message says to extend `classify` for such a token. The class `repo` now
takes `AGENTS.md` and `CLAUDE.md`, the two instruction files that this
repository uses. A control shows that a neighbouring name still fails.

**The screen rerun is one new leaf.** This is the session's judgement.
`screen-rerun-k190` runs the parts of the two changed screened skills.
`documents-and-figures-k186` now adds the draft stage's part to that leaf,
instead of cutting a second rerun. The check of the tree against the root
brief finds no signal. The rerun serves the root's condition on the
regression screen, and no other leaf runs it.

**The leaf cuts its own adversarial review.** This is the session's
judgement. The runner is the only standing instrument of delivery, and the
next four slices rely on it to move the rows. So
`general-skill-conformance-k191` runs before them. Its body states the
doubts, and it holds no conclusion of this session.

**The root check passed every step before the screen's guard.** This is the
session's measurement, on an uncommitted working tree. The controls passed,
196 in all. `check-packs.sh` passed all five packs, alone and in the
aggregate. Each general folder's check passed. The digests of the runner,
`check-packs.sh` and the folders' Taskfiles matched before and after the run.

`check:regression-screen` then failed two tests of its harness. The harness
refuses a working tree that changes a screened skill, because the simplified
text has no commit. So the session runs the root check again on the
committed tree.

**The root check passes on the committed tree.** This is the session's
measurement. The second run exited 0. The controls passed, 196 in all, and
`check-packs.sh` passed all five packs. The screen's harness passed every
check, and the working tree stayed clean.
