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

**The recast reaches imperative prohibitions.** The sweep classed each line
with "Do not", "Never" or "must not" in the files under
`skills/writing/plugins/writing/` and in the clarity reviewer's instructions.
An imperative prohibition in text for a model now states the positive action
first.

Three classes stay as they are. The first is a description of what a
program or a rule does. The second is a mention of the words "do not". The
third is the examples of safety text, which are text for a person.

**A prohibition after its action stays.** Where an action already comes
first and its prohibition adds an exact restriction, the prohibition stays.
Examples are "Do not draft from the sources alone" in `grove-draft` and the
pinned "never fixed here" in `grove-copy-edit`.

**The namespace sentence stays.** Grove's prompt for a session and every other
pack carry the sentence "Do not assume one" word for word. It already follows
its positive action. A change in this pack alone would fork a shared
sentence, so the writing skills keep it.

**A prompt for another model gives the action before the warning.** The
section of `safety.md` on a prompt for another model asked for a list of
warnings alone. It now asks for the action first, then each warning, and its
example gains the action. The rule `command-first` names the case. A warning
for a person keeps "Do not" first.

**The rule on a list of prohibitions splits by reader.** In text for a model,
each item of a list of instructions says what to do. A needed prohibition
follows the action in its item. In text for a person, a list of prohibitions
still starts each item with "Do not".
