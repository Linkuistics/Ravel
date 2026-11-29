# tc-references-k76

## Goal

Clean up the second half of `technical-communication`. Follow the cleanup
protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `references/words.md`, `references/verbs.md` and `references/sentences.md`
  - `references/punctuation.md` and `references/noun-clusters.md`
- The original text is at the snapshot commit `bfe85a9e`, under
  `packs/writing/plugins/writing/craft/technical-communication/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `bfe85a9e` with the cleaned-up
  text, against the record of intended semantics.
- The regression screen compares the original, simplified and no-guidance
  variants of `technical-communication`, as `tc-core` states.

## Done when

- The conversion leaves `tc-core-conversion-k110` to `tc-references-conversion-k111`
  converted `technical-communication` whole. This leaf starts from that text, and it
  converts no file. After its edits, the checker passes, or a marked
  departure accepts each finding.
- The record of intended semantics covers each skill or part that this leaf
  covers.
- The edits that are not substantive are made, and each substantive change is
  a proposal in the folder's `proposals.md`.
- The record of `technical-communication` is complete.
- The proposals carry the test of need for `domain-terms` from
  Linkuistics/Ravel#8. In text to the human, a project term stays only when
  the decision needs it. A physical description comes first.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- The review of this leaf reads the whole skill, because the two halves share
  one record.
- The running log of `tc-references-conversion-k111` lists the defects that
  the conversion found and left, because each fix changes a fact or adds
  teaching. Decide each of them here.
