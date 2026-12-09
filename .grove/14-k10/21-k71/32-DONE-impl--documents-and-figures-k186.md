# documents-and-figures-k186

## Goal

Create the general skills `drawing-figures` and `writing-documents` in the
communication folder. Move their rules and rows out of the common skill, and
add the directed loads that the move design names.

## Context

- The notes of `looper-changes-k101`. This leaf is the fourth slice of that
  leaf's flat split.
- The node brief, section "The rule move, row by row", subsection
  "Communication: 51 rows". This leaf takes the rows of the roles
  **figures** and **documents**. Follow the map, and do not derive the split
  again.
- The running log of `looper-decisions-k100`, questions 5, 7 and 14 and
  follow-up A.
- `docs/adr/skills-are-layered-by-subject.md`, sections "What moves" and
  "How a moved file splits".

## Done when

- `drawing-figures` holds the figure format with its paragraph on sketches.
  Its rows are the eleven rows of the role **figures** in the map.
- `writing-documents` holds the house style, the section "Teaching the
  reader", the document contract format and
  `references/documentation-toolchain.md`. Its rows are the rows of the role
  **documents** in the map. The row of question 14 moves with the contract
  format in its approved words.
- Each moved file takes the lower-case name that its new skill gives it.
- Each Grove part stays at the owner that the map names, and that owner
  directs the load of the general skill. `grove-art`, `grove-proof`,
  `grove-design` and `grove-requirements` load `drawing-figures`.
  `editorial-family`, `grove-draft` and `grove-copy-edit` load
  `writing-documents`. `references/decompose.md` keeps the Grove parts of
  `contract-declared-by-path` and `reader-checkpoints-scheduled-after-proof`.
- Neither skill names a Grove task, kind, file or command. A provenance note
  may name the origin of a text.
- Each moved row leaves the looper manifest and joins the communication
  manifest in the same change. The rows of the writing stages that quote the
  old places change their wording. Each reworded pinned phrase has its retired
  wording in the receiving folder's list of removed paraphrases.
- Each record of intended semantics describes the new text. Each new skill
  has a record in `skills/communication/docs/semantics/`.
- The checks of each touched folder and the root `check` pass.
- This leaf changes the text of `grove-draft`, a screened skill. So it adds
  the draft stage's part to the existing `impl` leaf `screen-rerun-k190` in
  this node, which `general-skill-conformance-k184` cut for two other
  screened skills. That leaf then runs the draft stage's part of the screen
  on its new text. It uses the frozen
  manifest of `screen-fixtures-k63` and the task of `screen-harness-k64`, and
  it amends the summary report of `screen-run-k70`. Its body carries the
  notes of `looper-changes-k101` on the screen. They cover the pinned spine
  and the renamed folder. They also cover the general skills that the draft
  stage loads when the rerun runs.

## Notes

- The rule of question 7, on the text of a figure, waits for
  `person-skills-k185`. It names `communicating-clearly`, which that leaf
  creates. That leaf also adds the load of `communicating-clearly` to
  `drawing-figures`.
- The words for the stages become words for the editorial work, as the map
  states. "`draft` alone" becomes drafting alone, and the same holds for
  copy-editing. The hand-back from `copy-edit` to `draft` goes to
  `editorial-family`.
- The design names `grove-design` as a loader, and the design folder's
  review comes after this node. Change `grove-design` only to add the load.

## Decisions (running log)

**The leaf fits one session.** This is the session's judgement. The move
carries about 5,600 words that the cleanups already converted. The new text
is two entry files, the Grove parts and the records. The controls of the
runner need a fixture of the two skills, because the common skill now loads a
general skill for the first time.

**The file layout of the two skills.** This is the session's judgement.
`drawing-figures` holds `figure-format.md` and the C4 licence notice.
`writing-documents` holds `document-contract-format.md`,
`references/teaching-the-reader.md`, `references/house-style.md`,
`references/documentation-toolchain.md` and the licence notice of Google's
guide. Each `SKILL.md` names the occasions and points to its files, and it
states no pinned rule.

**The loads.** This is the session's reading of the map.

- `grove-art`, `grove-proof`, `grove-design` and `grove-requirements` load
  `drawing-figures`.
- `editorial-family`, `grove-draft` and `grove-copy-edit` load
  `writing-documents`.
- The register line of the common skill on a document contract directs the
  load of `writing-documents`, as the map's "Unchanged" states. So every
  kind reaches the document rows in the check.
- The new section of `references/decompose.md` directs the same load for a
  document's task.
- The exchange section of `references/execute.md` stays until
  `person-skills-k185` moves it. It directs the load of `writing-documents`
  for the house style and the teaching rules, and it names `drawing-figures`
  for a view. `grove-requirements` and `grove-design` then reach both.
- `drawing-figures` directs a load of `writing-documents` before a renderer
  choice that turns on a dated fact, because the dated facts are in its
  toolchain file. A general skill may name another general skill.

**Two Grove parts keep a pin.** This is the session's judgement. The general
rows of `contract-declared-by-path` and
`reader-checkpoints-scheduled-after-proof` lose their Grove words, so their
phrases change. Their Grove parts stay in `references/decompose.md`.

Without a row, no check would pin those two obligations. So two new looper rows pin
them: `document-task-names-its-contract-path` and
`reader-checkpoint-leaf-follows-proof`. The second keeps the old wording of
the moved row, so that wording is not retired.

**The exchange section names both skills until it moves.** This is the
session's judgement. The section stays in `references/execute.md` for
`person-skills-k185`. It now directs the load of `writing-documents` for the
house style and the teaching rules, and it names `drawing-figures` for a
view. The paths `FIGURE-FORMAT.md` and `references/house-style.md` would no
longer resolve from the common skill.

**Two retired wordings are not retired.** This is the session's measurement.
The runner folds case before it compares a phrase. The new phrases of
`art-meets-the-figure-contract` and
`editorial-stage-reads-the-document-contract` differ from the old ones only
in the case of a file name. So the list of removed paraphrases holds three
entries: `copy-edit-binds-the-teaching-rules`,
`draft-binds-the-teaching-rules` and `contract-declared-by-path`.

**The runner no longer fails a listed kind that the run lacks.** This is the
session's judgement, and it changes the runner of
`general-skill-conformance-k184`. `sketch-clauses` binds only the
requirements and design kinds. The run of core ships neither, so the rule
"a general row that binds no kind fails the run of core" failed it. The rule
assumed that every kind comes from core or a general folder.

A row that lists only absent kinds now has its Grove half not checked, as in an alone run. A
trigger that binds no kind still fails. The aggregate with the requirements
pack checks `sketch-clauses`. The pack contract, the runner's comments and
the layering record state the narrowed rule.

**Each core fixture of the controls gets the two skills.** This is the
session's judgement. The spine now loads `writing-documents`, so a core
fixture without it fails on the load. `new_skill_set` copies both skills
into a fixture general folder `documents`. Its manifest takes the
structural rows, and the behavioural rows that can bind a kind of the run.
The pinned rules of the two skills run in an alone run of that folder.

**The new controls were seen to fail.** This is the session's measurement,
on scratch copies of the skills tree.

- Without the runner's new branch, the new control and the run of core over
  the shipped skills failed: 5 controls in all.
- With the branch also excusing a trigger, the existing control "a general
  row whose predicate binds no kind fails the run of core" failed.
- With a fixture manifest that keeps every row, 26 controls failed.

**The design guide names the toolchain file in words.** This is the
session's judgement. `references/visual-design-discussion.md` of
`grove-design` named `references/documentation-toolchain.md`, which a
skill-relative path cannot reach through a load of a load. The guide is not
converted, and the design folder's cleanup owns it. So the repair changes
the name of the figure format and that one pointer, and nothing else.

**The common skill's description loses a count.** This is the session's
judgement. "The six format documents" became "the format documents",
because two of them left. `move-records-k189` replaces the description with
the approved text of question 18.

**The checks pass before the records.** This is the session's measurement,
on the uncommitted working tree. The controls passed, 211 in all. The
`task check` of each of the seven skill folders exited 0. `task check:packs`
passed all five packs, alone and in the aggregate.

**The rows moved as the map states.** This is the session's record. The 45
rows of the roles **figures** and **documents** left the looper manifest and
joined the communication manifest. Each keeps its rule ID, class and load
predicate, except two changes that the map names.

The 15 house-style rows
take the trigger at `writing-documents/document-contract-format.md`. The
phrases of `contract-declared-by-path` and
`reader-checkpoints-scheduled-after-proof` follow their general text. Four
rows of the writing stages name the new files.

**The records follow the move.** This is the session's record. The new
records are `skills/communication/docs/semantics/writing-documents.md` and
`drawing-figures.md`. The records of `grove`, `editorial-family`,
`grove-art`, `grove-proof`, `grove-draft`, `grove-copy-edit` and
`grove-requirements` state the new loads and names. `grove-design` has no
record yet, because the design folder's cleanup writes it.

**Two live readers name the new places.** This is the session's judgement.
The clarity reviewer's list of sources and the pack contract's list of
upper-case format files acted on the old places, so they follow the move.
Dated records, the changelog, the evaluation logs and the records that
`move-records-k189` reconciles keep the old names. That leaf's body now
lists them.

**The provenance file keeps its old findings.** This is the session's
measurement. `PROVENANCE.md` of the communication folder had 19 hard
findings of the writing rules before this work, in text that came from
Grove. The new section adds none. Each other changed prose file has no hard
finding, or the same findings as before. `grove-design` is not converted,
and the design folder's cleanup converts it.

**The screen rerun carries the draft stage.** This is the session's record.
`screen-rerun-k190` now names the draft stage's part, the changes to
`grove-draft`, and the commit that its pinned spine needs.

**The checks pass on the finished tree.** This is the session's
measurement, on the uncommitted working tree after the last edit. The
digests of 2,565 subject files under `skills/` matched before and after.
The files were the skill files, the manifests, the scripts, the Taskfiles and the
licence notices. The `task check` of each of the seven skill folders exited
0, with 211 controls passed. `task check:packs` passed all five packs, alone
and in the aggregate.

**The first root check failed one Grove test.** This is the session's
measurement, on the committed tree. Of 18 parts, `cargo nextest` failed, with
1 of 1,367 tests: `the_citation_registry_is_exhaustive_over_the_corpus` in
`plugin_fallback.rs`. The test counted each skill that core names and does
not ship as an optional plugin. So the new loads of `writing-documents` and
the name `drawing-figures` were four unaudited citations.

**A general skill that core loads is no citation.** This is the session's
judgement. The layering record makes the load of a general skill a required
dependency, as the load of the common skill is. So no sentence can state what
binds without it. The test now drops each general skill that core directs a
load of. A general skill that core only names stays a citation, as
`technical-communication` does until `person-skills-k185` moves its rule.

The exchange section named `drawing-figures` without a load, because the
kinds of an exchange load it. Its pointer now names `drawing-figures` as the
general skill that those kinds load.

**The new control was seen to fail.** This is the session's measurement. A
copy of `required_skills` that took every general skill failed the new
control and the registry test. So did a copy that took none. The restored
file passed all nine tests, the run of core and the 211 controls.

**The root check passes on the committed tree.** This is the session's
measurement. The second root `task check` ran on commit `7b048605`, with an
empty change on top, and it exited 0. Only this running log changed after
that run, and no check reads the task tree.
