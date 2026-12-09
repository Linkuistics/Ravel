# looper-changes-k101

## Goal

Apply the changes that the owner approved in the looper sitting. Follow the
cleanup protocol in the corpus-review brief.

This leaf is the first slice of a flat split. It applies the approved texts
that change Grove's core skills in place, before any rule moves. Seven sibling
leaves after it carry the rule move and the rest of the original goal. The
running log maps each original completion condition to its owner.

## Context

- The running log of the looper sitting.
- `skills/looper/docs/semantics/proposals.md` and the records beside it.

## Done when

- The approved texts of questions 9, 10, 11, 12, 14 and 17 are in Grove's
  core skills, in the owner's approved words.
- No rejected proposal is applied.
- Each record of intended semantics describes the new text.
- Each reworded pinned statement has its new row in the conformance manifest,
  and its retired wording is in the list of removed paraphrases.
- The folder's checks and the root `check` pass.
- The seven sibling leaves exist before `provider-evidence-removal-k177`, and
  each original completion condition below has an owner.

The original completion conditions, which the split keeps:

- Each approved change is applied, in the owner's text where the owner
  changed it.
- No rejected proposal is applied.
- Each record of intended semantics describes the new text.
- Each reworded pinned statement has its new row in the conformance manifest,
  and its retired wording is in the list of removed paraphrases.
- The folder's checks and the root `check` pass.
- The rules moved as the agreed design of `core-rules-move` states, and
  Grove's skills load or cite them as that design states.
- The conformance manifests of every folder that the move touches match the
  move.
- The runner checks the entry half and the Grove half of each general row,
  as the section "Checks" of the layering record defines. Each of these
  controls was seen to fail before the clean run counted:
  - A Grove skill without its directed load of a general skill fails the run
    of core, for a row that binds that kind.
  - A general skill whose `SKILL.md` no longer reaches a rule's owner fails
    its alone run.
  - A run of core without one of the three general folders fails on the
    unanswered load.
  - A moved behavioural row whose predicate binds no kind fails the run of
    core.
- When this leaf changes the text of a screened skill, it cuts an `impl`
  leaf `screen-rerun` with `leaf-add` in this node. That leaf runs the
  screened skill's part of the screen on its new text. It uses the frozen
  manifest of `screen-fixtures-k63` and the task of `screen-harness-k64`,
  and it amends the summary report of `screen-run-k70`.

## Notes

- The screen measures the final text of the four screened skills, as
  questions 5 and 9 of `review-method-k29` require. A change after the
  screen therefore goes back through it.
- In a run of the draft stage, the original and simplified variants hold one
  Grove spine, pinned by commit, as question 3 requires. The report names
  that commit. It also names, as a limitation, any moved rule that the pin
  repeats or leaves out in a variant.
- The agreed design of `core-rules-move` is larger than four rules.
  `docs/adr/skills-are-layered-by-subject.md` and
  `docs/adr/project-data-has-one-naming-grammar.md` state it. It covers this
  work:
  - Rename the writing folder to `communication`, and add the folder
    `process`.
  - Move the communication rules and the record formats into new general
    skills, under the names that the sitting decided.
  - Add the directed loads of the new skills to each Grove skill that their
    rules bind.
  - Extend the conformance runner to the general skills of both folders, and
    move the 69 rows. Supply both folders to the conformance run of core.
  - Give the seven format files lower-case names. Change the names that
    Grove's code, Grove's tests and the conformance runner read.
  - Reconcile the records that name the old places. They include the pack
    contract, `pack-membership.md`, `documentation-guidance.md`, Grove's
    glossary, the READMEs and the records of intended semantics.
- `core-rules-move-k164` changed the design after its review:
  - The section "The rule move, row by row" of the node brief maps each
    moved row, each unpinned passage and each Grove part that stays. Follow
    it, and do not derive the split again.
  - Write each Grove part at the owner that the map names, with its directed
    load. A general skill names no Grove task, kind, file or command.
  - Move each citation of a craft skill with its rule. Take it out of the
    registry of `plugin_fallback.rs`, and pin its binding sentence in the
    receiving folder's manifest.
  - The naming grammar governs chosen tokens. Keep the task tree's structure
    as it is. Write the list of fixed names into the layout section of the
    pack contract.
  - Reconcile rule 3 of `corpus-rules-have-one-owner` and its `artifact:`
    domain with the format files that remain. Reconcile the pack contract's
    statement that craft skills keep their own checks.
- The draft stage's run of the screen keeps the screen's identifiers and
  frozen inputs. It maps the renamed folder explicitly, and it supplies the
  general skills that the draft stage now loads. The report keeps its note on
  the pinned spine and on moved rules that a variant repeats or leaves out.
- If the work does not fit one session, decompose it as
  `references/decompose.md` directs.
- The sitting `looper-decisions-k100` decided every proposal of this folder,
  the four suggestions of issue 8 and the names of the new skills. Its running
  log holds each approved text. Apply them from that log, and not from
  `proposals.md` alone.
- The owner's decisions change the agreed design of the move:
  - The communication folder gets four new skills: `communicating-clearly`,
    `asking-a-person-to-decide`, `drawing-figures` and `writing-documents`.
    The running log says which rules each skill holds.
  - The process folder's skills are `recording-decisions`, `writing-specs` and
    `keeping-the-glossary`.
  - The rules for asking bind each exchange in which a session asks a person
    to decide. The rules on terms and plain names bind every text for a
    person.
  - The working rules go to the engineering folder, by the design of
    `practices-move-k176`. Apply that design too.
- `practices-move-k182` changed the engineering design after its review. The
  node brief's map holds the result:
  - The register line of the claim also directs the load of
    `checking-a-repository-wide-claim` before a session removes a false
    clause from prose. `check-the-rescued-clause` takes the predicate
    `on(deleting prose) @ grove/SKILL.md`.
  - The register line of the measurement directs the load of
    `taking-a-measurement` before a session prepares a measurement. It keeps
    the report and the comparison of a measured result as later occasions.
    The three measurement rows take the trigger "preparing a measurement".
  - The descriptions of those two skills name the same occasions, in the
    words of the node brief.
  - The runner reads no trigger. So read each changed register line and
    description, and check that each names the first moment of its rules.
    Record that reading in the running log.
  - Each run that reads core supplies the three general folders. That covers
    the run of core, the aggregate run of each pack and
    `looper/scripts/check-packs.sh`. Change the inventory and path checks of
    `skills/scripts/conformance.awk` as well as `conformance.sh`.
  - The records `corpus-rules-have-one-owner` and
    `a-skill-states-what-binds-without-its-dependencies` already name the
    engineering folder. Leave their layer test and their general loads as
    they are.
- Bring the decision records `skills-are-layered-by-subject` and
  `project-data-has-one-naming-grammar` into line. They state the four
  communication skills, the names, the wider reach and the owner's rule for
  names.
- Leave the provider evidence alone here. `provider-evidence-removal-k177`
  removes it after this task.
- Leave the sentence of question 15 to `configure-grove-rewrite-k180`.
- The session worded several approved texts, so a review reads them after
  this task writes them. They are the scope sentence of question 1, the clause
  of question 2 and the rule of question 3. They are also the checklist of
  question 4, the figure rule of question 7 and the passage of question 12.
  The changed phrases of question 17 and the description of question 18
  complete the list.
- As the last act of the work, cut a `review-impl` of these texts with
  `leaf-insert` on the next sibling entry, so that the review runs before
  `provider-evidence-removal-k177`.

## Decisions (running log)

**The leaf splits flat into eight slices.** This is the session's judgement.
The work moves 79 rows into three folders and creates eleven general skills.
It also renames a folder and files that Grove's code reads, and it extends
the conformance runner. That does not fit one session.

The slices share this node's purpose and context, so they are sibling leaves,
not a child node. Each leaves the checks passing. The order follows the
dependencies:

1. `looper-changes-k101`, this leaf: the approved texts that change Grove's
   core skills in place.
2. `folder-layout-k183`: the renamed communication folder, the empty process
   folder and the lower-case names of the files that stay.
3. `general-skill-conformance-k184`: the runner for general skills, with the
   four controls.
4. `documents-and-figures-k186`: `drawing-figures` and `writing-documents`.
5. `person-skills-k185`: `communicating-clearly` and
   `asking-a-person-to-decide`.
6. `process-skills-k187`: the three process skills.
7. `engineering-skills-k188`: the four engineering skills.
8. `move-records-k189`: question 18, the decision records, the remaining
   records and the cut of the review.

**The documents slice comes before the person slice.** This is the
session's judgement. `communicating-clearly` points to the house style and
the teaching rules, which `writing-documents` receives. So the session
swapped the two positions after it inserted them. The rule of question 7
names `communicating-clearly`, so it goes with the person slice.

**Each original completion condition has an owner.** This is the session's
record of the split.

- The approved changes: this leaf for questions 9, 10, 11, 12, 14 and 17.
  `person-skills-k185` takes questions 1 to 4 and 7, and `move-records-k189`
  takes question 18. Question 13 belongs to `provider-evidence-removal-k177`,
  and questions 15 and 16 belong to `configure-grove-rewrite-k180`.
- No rejected proposal, the records of intended semantics, the pinned rows
  and the checks: each slice for its own changes.
- The move and the loads: the four move slices. The manifests of every
  touched folder: each move slice, and `move-records-k189` checks the whole.
- The runner and its four controls: `general-skill-conformance-k184`.
- The cut of `screen-rerun`: `documents-and-figures-k186`, which changes the
  text of `grove-draft`.
- The cut of the review: `move-records-k189`, as its last act.

**Question 18 waits for the last slice.** This is the session's judgement.
The approved description names only the formats of a task file and a brief.
Five other format files stay in the common skill until the move slices move
them. So the description would be false until then.

**Question 10 is applied in place before its rule moves.** This is the
session's judgement. The node brief says that the move carries the converted
text. So `engineering-skills-k188` moves the approved sentence with its rule.

**No pinned phrase changed in this slice.** This is the session's
measurement. The texts of questions 9, 10, 12 and 14 keep the phrases of
`stale-launch-stops`, `reusable-development-tasks`,
`restart-equals-continuation` and `contract-absent-parts-default`. The
binding sentence of the `machine-environment` entry in
`plugin_fallback.rs` stays in `references/execute.md`. No row pins a
description or the second constraint. So neither manifest nor list of
removed paraphrases changes.

**The check of the tree against the root brief finds no signal.** This is
the session's reading. Each new leaf carries out an owner's decision that
the original leaf already held. Each serves the root brief's corpus review.
The split adds no review cycle, and the one review stays at the end.

**The checks pass.** This is the session's measurement. The looper folder's
`task check` passed, with 163 controls passed and none failed. The root
`task check` exited 0 after every edit to the skill files. During that run
the session edited only the records under `skills/looper/docs/semantics/` and
the task tree. No check reads either.
