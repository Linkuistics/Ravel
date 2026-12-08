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

- The conversion leaves `spine-loop-conversion-k112` to `spine-documents-conversion-k115`
  converted `grove` whole. This leaf starts from that text, and it
  converts no file. After its edits, the checker passes, or a marked
  departure accepts each finding.
- The record of intended semantics covers each skill or part that this leaf
  covers.
- The edits that are not substantive are made, and each substantive change is
  a proposal in the folder's `proposals.md`.
- The record of `grove` is complete.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- The design of `core-rules-move` moves `FIGURE-FORMAT.md`,
  `DOCUMENT-CONTRACT-FORMAT.md`, `references/house-style.md` and
  `references/documentation-toolchain.md` to the communication folder. It
  moves the table of record locations in `references/grove.md` to the process
  folder. Mark in the record what moves.
  `docs/adr/skills-are-layered-by-subject.md` states the design.
- In `references/grove.md`, the rule on durable artifacts stays, without the
  record locations. The entries for `technical-communication`,
  `codebase-design` and `decision-records` leave the list of cited craft
  skills with their rules.
- `DOCUMENT-CONTRACT-FORMAT.md` holds two Grove operations: where a contract
  is declared, and the cut of a reader checkpoint. They stay in
  `references/decompose.md`. The section "The rule move, row by row" of the
  node brief names each split. Mark both parts in the record.
- The review of the loop part, commit `7b93c0ff`, gives observations for this
  cleanup under "spine-documents-k98". They cover the inventory of artifacts,
  the status of `references/documentation-toolchain.md`, and three marks of
  clarity. Assess each one in this cleanup. `spine-loop-k167` did not repair
  them.
- The review of the growth part, commit `0d3d4e39`, gives observations for
  this cleanup under "spine-documents-k98". They cover the inventory of
  records in `references/grove.md`, the precedence paragraph of
  `DOCUMENT-CONTRACT-FORMAT.md` and the unexplained C4 views in
  `FIGURE-FORMAT.md`. Assess each one in this cleanup. `spine-growth-k169`
  did not repair them.
- The review of the format part, commit `76cd55e1`, gives observations for
  this cleanup under "Observations for spine-documents-k98". They add the
  timing of a reader checkpoint "after proof" and the defaults for an absent
  structure brief and a first format. They also add the SVG of an inline
  diagram and the "reflexive list of three" in `references/house-style.md`.
  Assess each one in this cleanup. `spine-formats-k171` did not repair them.
