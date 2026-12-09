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

## Decisions (running log)

**The leaf fits one session.** This is the session's judgement. The move
carries about 1,300 words that the cleanups already converted. The new text
is four entry files, the Grove parts, ten moved rows and one new row, the
controls and the records. `process-skills-k187` moved more in one session.

**Each skill holds its rules in its own `SKILL.md`.** This is the session's
judgement. Each moved section is short, so no skill needs a supporting file.
A provenance comment names the section of `references/execute.md` that each
skill came from, as `asking-a-person-to-decide` does.

**The moved text states its Grove points in general words.** This is the
session's judgement, by the map and the record on layers.

- `maintaining-a-taskfile` keeps the approved sentence of question 10 and the
  binding sentence unchanged. The sentence on `.grove/` stays in
  `references/execute.md`. The skill keeps its general half: "The Taskfile
  belongs to the project. It stays after the work that added a task ends."
- `checking-a-repository-wide-claim` names no directory in the example of a
  hidden directory. A code span such as `.cache/` is a path that the runner
  cannot classify. The example's commands are `old-tool` and `new-tool`.
  The skill gains four headings, and the rule on a rescued clause sits under
  its own heading, so that its occasion is visible.
- `taking-a-measurement` opens with "The `checking-a-repository-wide-claim`
  skill is about the pattern you searched for", in place of "the section
  above". The pinned sentence says "launched", and the agreed description
  says "start". So the paragraph marks a departure from `synonym-rotation`.
- `supervising-delegated-work` holds the visibility of each task, the
  inline progress and log without a pane, and the supervisor's control. The
  paragraph on `grove run`, its transcript, its log and `--ui auto` stays in
  `references/execute.md`.

**The register lines.** This is the session's reading of the map.

<!-- tc: depart synonym-rotation because the entry records the choice between the two words -->
- The claim line directs the load of `checking-a-repository-wide-claim`
  before a claim about the whole repository. Its second sentence directs the
  load before a session deletes a false clause from prose. It says "delete",
  because the common skill already uses that word, and the row's trigger is
  "deleting prose". The words "or correct" left the line, because a
  correction is also a claim, and the line went over the sentence limit.
- A new line directs the load of `taking-a-measurement` before a session
  prepares a measurement, and before it reports or compares a measured
  result.
- A new line sends a session that delegates work to the section on visible
  delegated work in `references/execute.md`. That section directs the load of
  `supervising-delegated-work`.
- The register line for the first step of work still points to
  `references/execute.md`. Its section directs the load of
  `maintaining-a-taskfile` at the first step of work of every session.

**The 11 rows.** This is the session's record. The ten rows keep their IDs,
classes and phrases. Their owners are the four `SKILL.md` files.

The rows `reusable-development-tasks` and `verify-repo-claims-with-controls`
keep their triggers in `grove/SKILL.md`. The four claim rows with a moved
trigger name `checking-a-repository-wide-claim/SKILL.md`.
`check-the-rescued-clause` takes `on(deleting prose) @ grove/SKILL.md`. The
three measurement rows take `on(preparing a measurement) @
taking-a-measurement/SKILL.md`. The new row
`taskfile-cites-machine-environment-with-fallback` pins "The local task and
environment rules below bind when the skill is absent", with the predicate of
`reusable-development-tasks`.

`supervising-delegated-work` owns no row,
because no row pinned its text.

**Two old findings of the hub are fixed.** This is the session's record. The
checker found a sentence of 26 words and a paragraph of 7 sentences in
`references/grove.md`. Both were there at `HEAD`. Each split keeps the words,
and no row pins either passage.

**The controls give each core fixture the engineering skills.** This is the
session's judgement. The spine now loads them, so the fixture folder
`documents` copies the four skills. Its manifest takes the rows of the
engineering manifest whose owners it ships. The counts of the general fixture
became 15 skills, with 53 and 54 rows whose entry half is checked.

**The new control routes were seen to fail.** This is the session's
measurement, on scratch copies of the skills tree. With the load of
`taking-a-measurement` cut from the register, the run of core failed on the
three measurement rows: their predicate bound no kind. With the load of
`maintaining-a-taskfile` cut from `references/execute.md`, the run of core
failed on `reusable-development-tasks` for each kind. Without the copies of
the engineering skills, 55 of 215 controls failed. The shipped controls
passed, 215 in all.

**Grove's citation test follows the move.** This is the session's record.
Both entries of `machine-environment` left the registry of
`plugin_fallback.rs`. The registry holds five citations across four files.

**Each load names the first moment of its rules.** This is the session's
reading, because the runner reads no trigger.

<!-- tc: depart synonym-rotation because the entry quotes the register line and the agreed description, which use different words -->
- The claim line of `SKILL.md` loads `checking-a-repository-wide-claim`
  before a claim about the whole repository. Its second sentence loads it
  before a session deletes a false clause from prose, with no claim. The
  description names both occasions: "before you make or correct such a claim,
  or remove a false clause from prose".
<!-- tc: depart synonym-rotation because the entry quotes the agreed description, and the pinned sentence says "launched" -->
- The measurement line of `SKILL.md` names the preparation of a measurement
  first, then the report and the comparison of a measured result. The
  description names the start of the run first: "before you start such a
  run". Both come before the two rules that act before the run, the finished
  edits and the first digest.
- The opening of each of the two skills names the same moments. So a session
  that loads a skill by its description meets them at once.
- The Taskfile rule loads at the first step of work of every session, as
  before the move. The section of `references/execute.md` that every session
  opens at that step directs the load.

**No engineering skill names a Grove task, kind, file or command.** This is
the session's measurement. A scan took every code span of the four
`SKILL.md` files, outside the provenance comments and the front matter. It
classified each one. Each is a project file, the owner's craft skill
`machine-environment` or a ripgrep flag or command of the worked example.
The rest are an example name, a project path and the general skill
`checking-a-repository-wide-claim`.

A word scan for Grove's names found only the provenance comments and
"leaves" as a verb. The same word scan found 23
lines in `references/execute.md`, so the instrument reads a Grove word where
one exists.

**No run of this leaf reads both folders that hold the pinned phrase.** This
is the session's reading of the runner. The design folder's
`model-led-development` holds the phrase of
`verify-repo-claims-with-controls` in `references/instruments.md`. The
runner reads the `craft/` skills of a general folder only, and the design
folder is not one. Its Taskfile passes it with `--pack`. So the phrase has
one owner in each run, and the task's conflict does not arise.

The design folder's skill stays unchanged.

**The changed prose passes the writing rules.** This is the session's
measurement. The checker reports no hard finding in the four skill files, the
four records, the engineering README and its provenance file. The changed
Grove files, the record `grove.md` and the pack contract have none either. Two old findings of
`references/grove.md` are fixed. The engineering folder keeps two old
findings in the description of `using-codebase-memory`, which this leaf did
not touch.

**The checks pass on the finished tree.** This is the session's
measurement, on the uncommitted working tree after the last edit of a
subject file. The root `task check` exited 0. Its parts included 215
controls of the conformance runner, with none failed, and 1,368 tests of the
looper's Rust crates.

The digests of 10,705 subject files matched before and after the run. The
files were everything under `skills/`, `looper/crates/`,
`looper/docs/specs/`, `looper/scripts/`, `launcher/crates/` and
`universal-grammar/`, and the root `Taskfile.yml`. Only the task tree changed
during the run, and no check reads it.

**The check of the tree against the root brief finds no signal.** This is
the session's reading. The leaf grew no structure. It added notes to two
sibling leaves: `move-records-k189` and `screen-rerun-k190`.
