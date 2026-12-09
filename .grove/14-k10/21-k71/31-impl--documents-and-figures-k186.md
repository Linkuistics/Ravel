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
