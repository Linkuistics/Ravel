# looper-changes-k101

## Goal

Apply the changes that the owner approved in the looper sitting. Follow the
cleanup protocol in the corpus-review brief.

## Context

- The running log of the looper sitting.
- `skills/looper/docs/semantics/proposals.md` and the records beside it.

## Done when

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
  - A run of core without one of the two folders fails on the unanswered
    load.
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
