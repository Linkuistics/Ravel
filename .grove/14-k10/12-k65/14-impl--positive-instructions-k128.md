# positive-instructions-k128

## Goal

Recast the instructions of the writing pack in positive form, by the rule that
question 10 of the writing sitting added. In text for a model, an instruction
says what to do. A prohibition that must stay comes after the positive action.
Text for a person keeps the direct "Do not" before a danger.

This leaf is the second slice of the application `writing-changes-k79`. That
slice applied the other approved changes and added the rule itself, in
`references/practices.md` of `technical-communication`. This slice owns the
recast of the existing text.

## Context

- Question 10 of the running log of `writing-decisions-k78`, with the owner's
  words.
- The rule `positive-instruction` in
  `skills/writing/plugins/writing/craft/technical-communication/references/practices.md`.
- The running log of `writing-changes-k79`, for what the first slice changed.
- The conformance manifest `skills/writing/plugins/writing/conformance/rules.tsv`
  and its list of removed paraphrases.

## Done when

- Each instruction for a model in the files under
  `skills/writing/plugins/writing/` states the action first. A prohibition
  stays only where the action alone loses a restriction, and it follows the
  action.
- The shared instructions of the clarity reviewer,
  `skills/writing/docs/clarity-reviewer.md`, are text for a model too. Their
  instructions take the same positive form.
- The rule in `references/sentences.md` that asks each item of a list of
  prohibitions to start with "Do not" agrees with the new rule.
- Each reworded pinned statement has its new row in the manifest, and its
  retired wording is in the list of removed paraphrases.
- Each record of intended semantics under `skills/writing/docs/semantics/`
  still describes the text.
- The folder's checks and the root `check` pass.
- As the last act, the session cuts a `review-impl` leaf with the slug
  `writing-changes`. Its contract is the record of intended semantics. It
  covers the texts that the owner did not see in their final words. They are
  the recast and the file `references/decision-requests.md`. They are also the
  reader lines and the `coded-reference` line of the always-on instruction,
  and the rule `positive-instruction`.

## Notes

- Meaning wins over the rule. Where an action alone loses an exact
  restriction, keep the prohibition after the action.
- Text for a person keeps its direct prohibitions before a danger, as
  `references/safety.md` asks.

## Decisions (running log)
