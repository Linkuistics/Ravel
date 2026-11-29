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

## Decisions (running log)

**The checker passed every file before the conversion.** On 2026-11-30 the
checker reported no hard finding in any of the seven files. `SKILL.md` had one
advisory `passive-voice` finding. Its authors wrote the skill by its own rules, so
the conversion reads for the rules that the checker cannot test. These are
`phrasal-verb` beyond the checker's list, `condition-first`, `word-class`,
`literal-sense`, `clear-pronoun`, `ing-forms`, `vertical-list` and the aim of
one meaning.

**No pinned statement changes.** Neither the writing folder's manifest nor
core's manifest pins a statement of these files. So no row changes, and the
writing folder needs no list of removed paraphrases yet.

**No provenance comment applies.** None of the seven files carries a
provenance comment or upstream prose. The licence in `LICENSES/` covers the
checker, which is code.

**The always-on files stay as they are.** `always-on/instruction.md` and
`always-on/reminder.md` break no rule on a reading. They get no change.

**Defects that the cleanup owns.** The conversion found these defects and left
them, because each fix changes a fact or a rule. `tc-core-k75` decides them.

- `references/practices.md` says "The last eight identifiers are advice". The
  table has seven identifiers after the three rules, because `clear-pronoun`
  covers two recommendations.
- In `references/safety.md`, "command-first" tells the writer to start a safe
  action with "Instead". Its example "Use the migration tool." does not.
- In `references/safety.md`, "After the step" covers a step that cannot be
  undone, and then asks how to undo it.
- `SKILL.md` names "a gate", "the log", "`auto` mode" and "always-on layer"
  without a local explanation.
- `SKILL.md` still says never to convert vendored or upstream text. Question 13
  of `review-method-k29` reverses that, and the cleanup proposes the change.

**The front matter stays as it is.** The description in `SKILL.md` breaks no
rule on a reading. Question 9 of `review-method-k29` calls a change of a
description substantive, so the conversion leaves the front matter alone.

**"Leave out" stays.** The phrasal verb "leave out" is transparent, and the
other half of the skill uses it in `articles`. The conversion replaced only
the phrasal verbs whose parts do not give the meaning: "move on", "come up",
"come back", "work out", "mix up", "hold back" and "come out".

**The checks pass, after two timing failures in the launcher.** The writing
folder's checks passed at once. Two full runs of the root `check` each
stopped at a different launcher test in `rhai:absent`. The first was the
control of `a_pattern_that_never_yields_ends_at_the_deadline_and_the_worker_is_gone`,
which exceeded its wall-clock deadline. The second was
`worker_reap_admission_primary_reports_protocol_both`, where the selection
timeout fired before the protocol fault.

These tests touch no file of this leaf. A third run of every step of the root `check` passed, the launcher's
911 tests included.
