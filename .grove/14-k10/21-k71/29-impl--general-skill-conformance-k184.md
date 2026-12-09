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
