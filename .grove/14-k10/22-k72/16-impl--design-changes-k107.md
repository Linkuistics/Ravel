# design-changes-k107

## Goal

Apply the changes that the owner approved in the design sitting. Follow the
cleanup protocol in the corpus-review brief.

## Context

- The running log of the design sitting, `design-decisions-k106`. It records
  each decision in the owner's words. Its entry "The texts that the owner
  agreed" holds the sitting's own texts.
- `skills/design/docs/semantics/proposals.md` and the records beside it.

## Done when

- Each approved change is applied, in the owner's text where the owner
  changed it.
- No rejected proposal is applied.
- Each record of intended semantics describes the new text.
- Each reworded pinned statement has its new row in the conformance manifest,
  and its retired wording is in the list of removed paraphrases.
- The folder's checks and the root `check` pass.
- The task applies the sitting's own texts as the log's entry "The texts that
  the owner agreed" gives them:
  - the principle "Treat stored files as an interface"
  - the description of `codebase-design`
  - the wording on reopening
  - the section "The policy" of the naming record
- The skill names the source of the new principle, the decision record
  `project-data-has-one-naming-grammar`, as it names the source of the
  deletion test. Then the sentence "These rules apply `O1–O5` and `H1–H2`."
  no longer reads as the source of every principle.
- Step 5 of the merge also covers seven files that name `decision-records`
  today: `looper/README.md`, `looper/plugins/README.md`,
  `looper/CONTEXT-MAP.md`, `looper/docs/specs/external-pack-contract.md`,
  `looper/docs/specs/pack-membership.md`,
  `looper/docs/specs/owner-skill-delivery.md` and
  `looper/docs/adr/a-skill-states-what-binds-without-its-dependencies.md`.
  The mentions in history stay, such as the changelog, inventories, logs and
  fixtures.
- As the last act of the work, a `review-impl` with the slug
  `design-changes` is cut with `leaf-add` in this node. The sitting's own
  texts need that review, because no rewrite wrote them.

## Notes

- The open points that the records of intended semantics list stay open. The
  owner did not decide them in the sitting.
- The running log names one difference for the review. The new third sentence
  of the description says "files that other tools use directly". The
  principle says "files that people or other tools use directly".

## Decisions (running log)

**`owner-skill-delivery.md` keeps its two mentions.** This is the session's
judgement. The spec opens as a "Historical rollout plan" that "preserves the
original cutover's decisions". No commit changed it after the snapshot
`d6f362ff`, and the earlier moves of skills left its table of sources alone.
So its mentions are history, and this task's own rule keeps history. The
review weighs this departure from the list of seven files.

**The figure `membership-formats.mmd` changes too.** This is the session's
finding. The sitting's search named seven files, and this figure of the
external pack contract is a current eighth. It shows `decision-records` as a
DesignSkills node that deepens the formats. Its caption in `diagrams.json`
changes with it.

**The layering record and `pack-membership.md` take present-state notes.**
This is the session's judgement. Both state the merge as a future event.
`decision-record-format.md` asks every citation of a merged record to be
reconciled. The notes follow the pattern of `move-records-k189`, which added
one paragraph for the rule move.

**The design folder's `PROVENANCE.md` converts first.** This is a fact. It has
ten hard findings of the checker. The writing rules convert an existing
document as its own change before an edit. `looper/README.md` has one
semicolon, which the same change repairs.
