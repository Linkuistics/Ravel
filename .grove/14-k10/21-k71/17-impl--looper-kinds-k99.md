# looper-kinds-k99

## Goal

Clean up `configure-grove`, `grove-finish` and the three planning kinds.
Follow the cleanup protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `configure-grove/`, with its references
  - `grove-finish/`
  - `grove-planning/`, `grove-review-planning/` and
    `grove-integrate-review-planning/`
- The original text is at the snapshot commit `d6f362ff`, under
  `looper/plugins/grove/skills/`.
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
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.
