# coding-styles-k89

## Goal

Clean up the six coding styles and the six kind skills of `impl` and
`prototype`. Follow the cleanup protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `craft/coding-style-bash/`, `craft/coding-style-elixir/`,
    `craft/coding-style-python/`
  - `craft/coding-style-rust/`, `craft/coding-style-swift/`,
    `craft/coding-style-typescript/`
  - `skills/grove-impl/`, `skills/grove-review-impl/`,
    `skills/grove-integrate-review-impl/`
  - `skills/grove-prototype/`, `skills/grove-review-prototype/`,
    `skills/grove-integrate-review-prototype/`
- The original text is at the snapshot commit `9d1911bf`, under
  `packs/engineering/plugins/engineering/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `9d1911bf` with the cleaned-up
  text, against the record of intended semantics.
- The regression screen compares the original, simplified and no-guidance
  variants of `coding-style-python` on its two tasks: Claude Code, three
  sessions for each variant.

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

## Notes

- The six styles share one shape. Keep that shape the same in all six.
