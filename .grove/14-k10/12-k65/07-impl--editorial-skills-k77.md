# editorial-skills-k77

## Goal

Clean up the editorial family, its four stages and the walkthrough skill.
Follow the cleanup protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `skills/editorial-family/`
  - `skills/grove-draft/`, `skills/grove-copy-edit/`, `skills/grove-art/` and
    `skills/grove-proof/`
  - `craft/writing-code-walkthroughs/`
- The original text is at the snapshot commit `bfe85a9e`, under
  `packs/writing/plugins/writing/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `bfe85a9e` with the cleaned-up
  text, against the record of intended semantics.
- The regression screen compares the original, simplified and no-guidance
  variants of `grove-draft` on its two tasks: Claude Code, three sessions for
  each variant.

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

- `writing-code-walkthroughs` stays out of the screen, and its record
  `behavioral-acceptance-is-closed-unmet` stays as it is.
- The family file binds the four stages. Clean it up first, so that the stages
  point to its final text.
