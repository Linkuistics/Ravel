# process-skills-k187

## Goal

Create the general skills `recording-decisions`, `writing-specs` and
`keeping-the-glossary` in the process folder. Move their rules and rows out of
the common skill, and add the directed loads that the move design names.

## Context

- The notes of `looper-changes-k101`. This leaf is the sixth slice of that
  leaf's flat split.
- The node brief, section "The rule move, row by row", subsections
  "Process: 18 rows", "Rows that stay and change" and "Text that no row
  pins".
- The running log of `looper-decisions-k100`, follow-up B.
- `docs/adr/skills-are-layered-by-subject.md` and
  `docs/adr/project-data-has-one-naming-grammar.md`, section "The specs".

## Done when

- `recording-decisions` holds the decision record format. `writing-specs`
  holds the spec format, with the rules on test seams and their citation of
  `codebase-design`. `keeping-the-glossary` holds the glossary format. Each
  skill states where its record lives, by the naming record's section "The
  specs".
- Each moved file takes the lower-case name that its new skill gives it.
- The 18 rows of the map move from the looper manifest to the process
  manifest in the same change.
- Each Grove part stays at the owner that the map names, and that owner
  directs the load. `references/grove.md` keeps the short life of the task
  tree and the rule that a durable result lands in a durable record. It loads
  the process skills there, and the table of record locations leaves it.
- The flow line of the spec format, from requirements to execution, stays in
  `references/grove.md`.
- The pointers of `references/retire.md` to the decision record format, the
  set of decision records and the glossary each direct the load of the
  receiving skill. The row `reconcile-records-at-retire` stays in
  `retire.md`.
- The entries of `codebase-design` and `decision-records` leave the list of
  `plugin-prerequisite`, with their rules. Each citation that moves leaves the
  registry of `looper/crates/grove/tests/plugin_fallback.rs`. The process
  manifest pins its binding sentence as a row.
- No skill of the process folder names a Grove task, kind, file or command.
  A text that used a Grove example, or cited one of Grove's seven
  constraints, states its point in its own words.
- Each record of intended semantics describes the new text. Each new skill
  has a record in `skills/process/docs/semantics/`.
- The checks of each touched folder and the root `check` pass.

## Notes

- The existing skill `decision-records` stays in the design folder. It takes
  the name `recording-decisions` when it merges, at the design folder's
  sitting. Until then, the two skills overlap, and the record of
  `recording-decisions` says so.
- The owner's rule on explicit words, lesson L132, reaches the glossary rules
  of the glossary format. The cleanup applied it, so move the converted text.
- The spec format still says "grilling". The requirements skills say "the
  full interview". Use the explicit words of the requirements skills in the
  moved text.
- The node brief's map says that the restatement rule points to the skills
  for decision records and specs at an agreement point. `person-skills-k185`
  moved that rule to `asking-a-person-to-decide`, in its section "Ask for the
  person's own sentence at an agreement point". The two process skills did
  not exist then, so the pointer waits for this leaf. Add it there, in words
  for any session, and bring the record
  `skills/communication/docs/semantics/asking-a-person-to-decide.md` into
  line.

## Decisions (running log)

**The leaf fits one session.** This is the session's judgement. The move
carries about 2,850 words that the cleanups already converted. The new text
is three entry files, the Grove parts, 18 moved rows and two new rows, the
controls and the records.

**The moved files take explicit names.** This is the session's judgement, by
the owner's rule on explicit words. `ADR-FORMAT.md` becomes
`decision-record-format.md` of `recording-decisions`. `SPEC-FORMAT.md`
becomes `spec-format.md` of `writing-specs`. `CONTEXT-FORMAT.md` becomes
`glossary-format.md` of `keeping-the-glossary`, because the file states the
format of the glossary, and `CONTEXT.md` is only its file name.

**The licence notices follow their texts.** This is the session's judgement.
`LICENSES/openspec.LICENSE` moves to `writing-specs`, because only the spec
format adapts OpenSpec. `keeping-the-glossary` gets a copy of
`LICENSES/mattpocock-skills.LICENSE`. Grove keeps its copy, because
`brief-format.md`, `references/decompose.md` and `grove-planning` still adapt
that upstream.

**The moved text states its Grove points in general words.** This is the
session's judgement, by the map and the record on layers.

- The decision record format reads only "the ADRs that its task cites" in
  place of the brief chain. It cites no constraint of Grove. A dangling
  citation is chased "in the notes that plan the work", in place of the
  briefs. The file names `keeping-the-glossary` for `CONTEXT-MAP.md`.
- The spec format keeps no flow of Grove's kinds. Its membership test asks
  about "an unrelated future task", and a text that fails it belongs in "the
  notes of the work". The design and the seams that no spec records stay in
  "the notes that the work's tasks share". The synthesis rule names the full
  interview that settled the requirements, as the requirements skills say.
- The spec format says "the person" in place of "the human", as the
  communication skills do. No pinned phrase holds the word.
- The glossary format names no Grove part, so only its provenance comment
  and its title change.

**The binding sentence of `codebase-design` has new words.** This is the
session's judgement. "Those three rules are grove's own" names Grove. The
new sentence is "Without that skill, these three rules and the definition of
a seam above bind as they stand." The definition replaces the short
explanation in `references/grove.md`, which leaves with the entry. The row
`spec-format-cites-codebase-design-with-fallback` pins it. The row
`decision-record-format-cites-decision-records-with-fallback` pins "What
binds without it is stated here", which did not change. Each takes the
trigger of the moment that the citation serves.

**The 18 rows keep their IDs, classes, triggers and phrases.** This is the
session's record. Only the owner and the file of a moved trigger change, by
the map. No pinned phrase of the moved rows changed, so the process folder
gets no list of removed paraphrases.

**One pinned phrase of the hub changed.** This is the session's record. The
table of four artifacts left `references/grove.md`, so "The first three
**outlive the grove**" lost its referent. The row `durable-artifact-set`
now pins "The three durable records **outlive the grove**". The retired
wording joins the looper folder's list of removed paraphrases.

**The three looper paraphrases of moved rules stay.** This is the session's
judgement. They guard `references/grove.md` and
`references/integrate-review.md`, which stay in core. The runner sweeps a
retired wording over every file of the run, and it ties no entry to its
rule's manifest.

**The Grove halves of the spec rules stay in the hub.** This is the session's
record. A new subsection of `references/grove.md` holds the flow line of
Grove's kinds and the three places: the running log of the `requirements`
leaf, and the node's brief for the design and for the seams. The register
line on an agreement point points to it.

**The loads.** This is the session's reading of the map.

- The register lines of `SKILL.md` on a decision record, a spec and a term
  direct the loads at their first moments: considering a record, an
  agreement point, and a settled term.
- The hub loads each skill when a term is resolved or used loosely, when a
  session considers a record, and at an agreement point.
- `references/retire.md` loads `recording-decisions` before the bar of a
  record, before the reason of a superseded path is written, before a
  promoted decision and before the reconciliation. It loads
  `keeping-the-glossary` before a promoted term.
- `references/integrate-review.md` loads `recording-decisions` for the
  rework of `integrate-review-design`.
- `task-format.md` and `brief-format.md` name the skills without a load.
  Core loads both elsewhere, so the citation test treats neither as a
  citation.
- `grove-requirements` loads `writing-specs` before it sketches the seams,
  and its `interview.md` loads `keeping-the-glossary` and
  `recording-decisions`. They named the moved files, which no longer resolve
  in `grove`.
- `asking-a-person-to-decide` loads both skills before it asks for a
  decision at an agreement point, as the task's notes require. So every kind
  also reaches them through the common skill's load of that skill.

**The controls give each core fixture the process skills.** This is the
session's judgement. The spine now loads them, so the fixture folder
`documents` copies the three skills, and its manifest takes the rows of both
general manifests. The control on a supporting file named `ADR-FORMAT.md` as
a file that resolves in the spine. It now names `brief-format.md`. The
counts of the general fixture became 11 skills, with 42 and 43 rows whose
entry half is checked.

**The new control routes were seen to fail.** This is the session's
measurement, on a scratch copy of the skills tree. Without the copy of the
process skills, 55 of 215 controls failed. With the loads of
`writing-specs` cut from `SKILL.md` and the hub, the run of core failed on
the unresolved `spec-format.md`. The shipped controls passed, 215 in all.

**Grove's citation test follows the move.** This is the session's record.
Four citations left the registry of `plugin_fallback.rs`: `decision-records`
and `codebase-design`, each in its moved format file and in the hub. The
registry holds seven citations across five files. The acceptance test reads
the two produce steps in the process folder. Its retirement step asserts the
load of `recording-decisions`, and its check of files that cite no craft
skill exempts the general skills that core loads. With the old exemption,
the test failed on `retire.md`, and the restored file passed all nine tests.

**No process skill names a Grove task, kind, file or command.** This is the
session's measurement. A scan took every code span of the six files under
`skills/process/plugins/process/craft/`, outside provenance comments, and
classified each one. Each is a project path, a general skill, a skill's own
file, a heading of the spec template or an example identifier of the
glossary. A word scan for Grove's names found three lines, and each uses
"leaves" as a verb. The same word scan found 18 lines in `SPEC-FORMAT.md` at
`HEAD`, so the instrument reads a Grove word where one exists.

**The records follow the move.** This is the session's record. The new
records are `skills/process/docs/semantics/recording-decisions.md`,
`writing-specs.md` and `keeping-the-glossary.md`. The record of
`recording-decisions` states its overlap with `decision-records`. The records
`grove.md`, `grove-requirements.md` and `asking-a-person-to-decide.md`
describe the new text. The process README gains its skills and a provenance
file. The requirements and design READMEs and the pack contract's paragraph
on format files name the new places. `move-records-k189` now lists the
records that still name the old places, and `screen-rerun-k190` names the
three skills that the draft stage can reach.

**Each load names the first moment of its rules.** This is the session's
reading, because the runner reads no trigger. Each description names its
earliest occasion first: deciding whether a decision needs a record,
deciding whether a design needs a spec, and a loose or conflicting term. The
register lines load at the same moments, and `grove-requirements` loads
`writing-specs` before it sketches the seams.

**The changed prose passes the writing rules.** This is the session's
measurement. The checker reports no hard finding in the six skill files, the
records, the READMEs, the provenance file and the changed Grove and
requirements files. The pack contract has the same findings as at `HEAD`. A
sentence with four known faults made the checker fail.

**The checks pass on the finished tree.** This is the session's
measurement, on the uncommitted working tree after the last edit of a
subject file. The root `task check` exited 0. Its parts included 215
controls of the conformance runner, with none failed, and 1,368 tests of the
looper's Rust crates. The digests of 4,235 subject files matched before and
after the run. The files were everything under `skills/`, `looper/crates/`
and `looper/docs/specs/`, and the root `Taskfile.yml`. Only the task tree
changed after the run, and no check reads it.

**The check of the tree against the root brief finds no signal.** This is
the session's reading. The leaf grew no structure. It added notes to two
sibling leaves: `move-records-k189` and `screen-rerun-k190`.
