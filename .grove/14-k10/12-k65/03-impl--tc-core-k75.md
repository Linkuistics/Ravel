# tc-core-k75

## Goal

Clean up the first half of `technical-communication`. Follow the cleanup
protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `SKILL.md`
  - `always-on/instruction.md` and `always-on/reminder.md`
  - `references/practices.md`, `references/safety.md`,
    `references/procedures.md` and `references/descriptions.md`
  - the behaviour of the hook scripts, for the record only, because they are
    code
- The original text is at the snapshot commit `bfe85a9e`, under
  `packs/writing/plugins/writing/craft/technical-communication/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `bfe85a9e` with the cleaned-up
  text, against the record of intended semantics.
- The regression screen compares the original, simplified and no-guidance
  variants of `technical-communication` on its two tasks: Claude Code and
  Codex, three sessions for each variant.

## Done when

- The conversion leaves `tc-core-conversion-k110` to `tc-references-conversion-k111`
  converted `technical-communication` whole. This leaf starts from that text, and it
  converts no file. After its edits, the checker passes, or a marked
  departure accepts each finding.
- The record of intended semantics covers each skill or part that this leaf
  covers.
- The edits that are not substantive are made, and each substantive change is
  a proposal in the folder's `proposals.md`.
- The proposals carry the suggestions of Linkuistics/Ravel#8 for the writing
  rules. They are the reader item in the precedence order and the hard rule
  `coded-reference`. They also include the reference file for a decision
  request and the reader lines of the always-on instruction.
- The proposals carry the four hook suggestions of issue 8. Two are a score
  for every text of a turn and the check of the question dialog. The other two
  are the blocking stop and the check of the text in diagram boxes. The
  proposals also carry the matching change of the record
  `documents-are-gated-replies-are-measured`.
- A proposal changes the instruction never to convert upstream text, so that
  the rules agree with question 13 of `review-method-k29`.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- `tc-references` writes the rest of the skill's record. Start the record with
  a section for each half.
- The test of need for `domain-terms` belongs to `tc-references`, because its
  rule text is in `references/words.md`. The summary in `SKILL.md` follows
  that proposal.
- The always-on instruction is the text that every session holds. A change to
  its rules is substantive.
- A score for every text of a turn, and a gate on replies, both break the
  series of the reply log. Each proposal states that cost.
- The running log of `tc-core-conversion-k110` lists the defects that the
  conversion found and left, because each fix changes a fact or a rule.
  Decide each of them here.
