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
- If the work does not fit one session, decompose it as
  `references/decompose.md` directs.
