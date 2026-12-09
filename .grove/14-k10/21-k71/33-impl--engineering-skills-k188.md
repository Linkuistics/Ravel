# engineering-skills-k188

## Goal

Create the four general skills of the engineering folder, and move the working
rules of `references/execute.md` into them. Follow the agreed design of
`practices-move-k176`, as `practices-move-k182` changed it.

## Context

- The notes of `looper-changes-k101`. This leaf is the seventh slice of that
  leaf's flat split.
- The node brief, sections "Engineering: 10 rows and one new row" and
  "Engineering text that no row pins". The descriptions of the four skills
  are there too.
- The running log of `looper-decisions-k100`, questions 8 and 10.
- `docs/adr/skills-are-layered-by-subject.md`.

## Done when

- `skills/engineering/plugins/engineering/craft/` holds
  `maintaining-a-taskfile`, `checking-a-repository-wide-claim`,
  `taking-a-measurement` and `supervising-delegated-work`. Each has the
  description that the node brief gives.
- `maintaining-a-taskfile` holds the Taskfile rule. It keeps the approved
  sentence of question 10 on the owner's `machine-environment` skill, which
  `looper-changes-k101` wrote. The new row
  `taskfile-cites-machine-environment-with-fallback` pins the sentence that
  states what binds without that skill.
- The ten rows move from the looper manifest to the engineering manifest in
  the same change. Each takes the load predicate and trigger that the map
  gives.
- The Grove parts stay where the map names them. The register lines of
  `SKILL.md` direct the loads, at the moments that the map names.
- Both entries of `machine-environment` leave the registry of
  `looper/crates/grove/tests/plugin_fallback.rs`. Its entry leaves the list of
  craft skills in `references/grove.md`.
- No engineering skill names a Grove task, kind, file or command.
- Each new skill has a record in `skills/engineering/docs/semantics/`. The
  record `grove.md` loses the working rules. The engineering README and
  `skills/engineering/plugins/engineering/PROVENANCE.md` name the four skills
  and their source, `references/execute.md` at the Grove snapshot.
- The running log records a reading of each changed register line and of the
  descriptions of the claim and measurement skills. Each names the first
  moment of its rules: the removal of a false clause and the preparation of a
  measurement. The runner reads no trigger, so this reading is the only check.
- The checks of each touched folder and the root `check` pass.

## Notes

- No pinned phrase changes its words, so the list of removed paraphrases does
  not change.
- The design folder's `model-led-development` repeats the pinned phrase of
  `verify-repo-claims-with-controls` in `references/instruments.md`. A run
  that reads both folders would find a second owner. The design folder's
  cleanup replaces that copy. Check whether any run of this leaf reads both
  folders. If one does, record the conflict in the running log and do not
  edit the design folder's skill.
- The records `corpus-rules-have-one-owner` and
  `a-skill-states-what-binds-without-its-dependencies` already name the
  engineering folder. Leave their layer test and their general loads as they
  are.
