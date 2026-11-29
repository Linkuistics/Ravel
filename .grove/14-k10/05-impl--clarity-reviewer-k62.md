# clarity-reviewer-k62

## Goal

Write the shared instructions of the clarity reviewer. Every review of a
cleanup gives the same text to a fresh subagent, which judges whether a person
can read and understand the cleaned-up skill.

## Context

- The running log of `review-method-k29`, questions 7 and 8 and the entry
  "The clarity reviewer carries every lesson learnt".
- `launcher/docs/documentation-lessons.md`, every lesson, and lesson L41 in
  particular.
- Linkuistics/Ravel#8, its findings and its reader checks.
- Grove's teaching rules and exchange rules in
  `skills/looper/plugins/looper/skills/grove/references/execute.md`, and its
  house style in `references/house-style.md` beside it.
- The writing rules, `skills/writing/plugins/writing/craft/technical-communication/`.

## Done when

- One file outside `.grove/` holds the instructions, so that it survives the
  grove and `clarity-kind` can start from it. The file names its sources.
- The instructions tell the subagent what it receives: the cleaned-up skill
  and these instructions, and nothing else.
- The instructions tell the subagent to explain the skill in its own words.
  The subagent also marks each passage that a person could misread, with the
  reason.
- They carry the reader checks of issue 8. An identifier appears only after a
  plain statement of what it names. A project term stays only where the reader
  needs it. The text describes a mechanism before it names it.
- They carry every recorded lesson about documents and communication that
  applies to a skill. A lesson that does not apply is listed with the reason.
- They state the limit of lesson L41: a model stands in for a person, and the
  report says so.
- They state that the checker gives no evidence for clarity to a person.
- As the last act of the work, this leaf cuts its `review-impl` with
  `leaf-insert` on the next sibling entry. The owner requires that review,
  because every cleanup review depends on these instructions.

## Notes

- The file is text for a model, so the writing rules apply to it.
- A good place is the writing folder's documentation, because the writing
  pack owns the rules for readers. Record the chosen place in the running log.
- The review body gives the reviewer the instructions and their sources. It
  states two doubts. Does a subagent that follows them catch the failures that
  issue 8 records? Does it pass a text that a person reads easily? It does
  not say that the instructions are complete.
