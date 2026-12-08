# spine-formats-k97

## Goal

Clean up the format part of the skill `grove`. Follow the cleanup protocol in
the corpus-review brief.

## Context

- The files that this leaf covers:
  - `TASK-FORMAT.md`, `BRIEF-FORMAT.md` and `CONTEXT-FORMAT.md`
  - `ADR-FORMAT.md` and `SPEC-FORMAT.md`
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
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- The design of `core-rules-move` moves `ADR-FORMAT.md`, `SPEC-FORMAT.md` and
  `CONTEXT-FORMAT.md` to the process folder. `TASK-FORMAT.md` and
  `BRIEF-FORMAT.md` stay, and they take lower-case names. Mark in the record
  what moves. `docs/adr/skills-are-layered-by-subject.md` and
  `docs/adr/project-data-has-one-naming-grammar.md` state the design.
- Several rules of the moving formats hold a Grove operation too. The section
  "The rule move, row by row" of the node brief names each split and the Grove
  owner of the part that stays. Mark both parts in the record.
- The review of the loop part, commit `7b93c0ff`, gives observations for this
  cleanup under "spine-formats-k97". They cover "On the horizon", a session at
  the cap, the scope of `TASK-FORMAT.md` and `CONTEXT-FORMAT.md`, and the
  pointers to a "Retire" heading. Assess each one in this cleanup.
  `spine-loop-k167` did not repair them.
- The review of the growth part, commit `0d3d4e39`, gives observations for
  this cleanup under "spine-formats-k97". They cover "On the horizon" against
  the rule for a precise leaf, and file paths in a brief's pointers. They
  also cover a session at the cap, the claim of two independent corpora and
  "grilling" in `SPEC-FORMAT.md`. The fresh reader also marked the fog and ticket metaphor,
  which `BRIEF-FORMAT.md` cites by name. Assess each one in this cleanup.
  `spine-growth-k169` did not repair them.
