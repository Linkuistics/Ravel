# spine-documents-k98

## Goal

Clean up the document part of the skill `grove`. Follow the cleanup protocol
in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `DOCUMENT-CONTRACT-FORMAT.md` and `FIGURE-FORMAT.md`
  - `references/house-style.md`, `references/documentation-toolchain.md` and
    `references/grove.md`
  - `references/review.md` and `references/integrate-review.md`
- The original text is at the snapshot commit `d6f362ff`, under
  `looper/plugins/grove/skills/grove/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `d6f362ff` with the cleaned-up
  text, against the record of intended semantics.
- No skill of this leaf is screened. Its review judges the text alone.

## Done when

- Each file that this leaf covers is converted whole, as its own change,
  before any other edit. The checker passes, or a marked departure accepts
  each finding.
- The record of intended semantics covers each skill or part that this leaf
  covers.
- The edits that are not substantive are made, and each substantive change is
  a proposal in the folder's `proposals.md`.
- The record of `grove` is complete.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- `FIGURE-FORMAT.md` holds the figure rule that `core-rules-move` moves.
