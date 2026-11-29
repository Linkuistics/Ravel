# tc-core-conversion-k110

## Goal

Convert the first half of `technical-communication` by the writing rules, before any cleanup edit
of the skill. Make no other edit.

## Context

- The files that this leaf covers:
  - `SKILL.md`
  - `always-on/instruction.md` and `always-on/reminder.md`
  - `references/practices.md`, `references/safety.md`,
    `references/procedures.md` and `references/descriptions.md`
- The original text is at the snapshot commit `bfe85a9e`, under
  `packs/writing/plugins/writing/craft/technical-communication/`.
- Question 13 of `review-method-k29`: the conversion of a skill is its own
  change, before any other edit of that skill.
- The cleanup protocol in the corpus-review brief, steps 1 to 4.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Done when

- Each file that this leaf covers is converted whole, as its own change. The
  checker passes, or a marked departure accepts each finding.
- Quotations of a person and licence texts keep their words. Upstream prose
  converts, and its provenance comment says "adapted".
- Each reworded pinned statement has its new row in the folder's conformance
  manifest, in the same change. Its retired wording is in the folder's list
  of removed paraphrases.
- The leaf made no other edit. It removed no repetition, moved no text and
  changed no meaning.
- The folder's checks and the root `check` pass.

## Notes

- The conversion of `technical-communication` ends with `tc-references-conversion-k111`. The cleanup
  leaves of the skill start after that leaf.
- `tc-core-k75` cleans up these files after the conversion. Its review
  compares the snapshot text with the cleaned-up text, so it covers this
  conversion. This leaf cuts no review.
- Meaning wins over a rule. Where a rule would weaken the behaviour of the
  skill, keep the wording and mark a departure.
- The skill is too large for one session, so several leaves convert it. The
  integration `review-plan-k109` gives the reason.
