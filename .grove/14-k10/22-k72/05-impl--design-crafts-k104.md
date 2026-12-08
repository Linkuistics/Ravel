# design-crafts-k104

## Goal

Clean up `cli-tool-design`, `codebase-design` and `decision-records`. Follow
the cleanup protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `craft/cli-tool-design/`
  - `craft/codebase-design/`
  - `craft/decision-records/`
- The original text is at the snapshot commit `0a294100`, under
  `skills/design/plugins/design/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `0a294100` with the cleaned-up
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

## Notes

- By the design of `core-rules-move`, `decision-records` moves to the process
  folder at this folder's sitting. It merges there with Grove's format of
  decision records. Write that move as a proposal.
  `docs/adr/skills-are-layered-by-subject.md` states the design.
