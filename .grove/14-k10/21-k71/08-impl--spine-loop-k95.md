# spine-loop-k95

## Goal

Clean up the loop part of the skill `grove`. Follow the cleanup protocol in
the corpus-review brief.

## Context

- The files that this leaf covers:
  - `SKILL.md`
  - `references/bootstrap.md`, `references/driver.md` and
    `references/execute.md`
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

- `references/execute.md` holds the exchange and teaching rules. The design
  of `core-rules-move` moves three of its parts to the communication folder.
  They are the general part of *Handing a question back to a human*, the
  exchange section and *Teaching the reader*. The handoff that keeps a
  blocked leaf live stays. Mark that boundary in the record.
  `docs/adr/skills-are-layered-by-subject.md` states the design.
- *Human-facing communication* in `SKILL.md` moves too, to the skill for
  talking with a person. The register lines that name a moved file stay as
  conditions, and each directs a load. Mark both in the record.
- The rules of `references/execute.md` on reusable tasks, claims about the
  repository, measurements and the general part of delegated work stay. The
  sitting asks the owner whether a further layer receives them.
- The section "The rule move, row by row" of the node brief maps each moved
  row and each unpinned passage. Use its boundary in the record.
- Start the record of `grove` with a section for each of the four parts.
