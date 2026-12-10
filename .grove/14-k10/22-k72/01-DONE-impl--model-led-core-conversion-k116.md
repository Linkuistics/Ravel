# model-led-core-conversion-k116

## Goal

Convert the first half of `model-led-development` by the writing rules, before any cleanup edit
of the skill. Make no other edit.

## Context

- The files that this leaf covers:
  - `SKILL.md`
  - `references/keeping-a-log.md`
- The original text is at the snapshot commit `0a294100`, under
  `skills/design/plugins/design/craft/model-led-development/`.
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

- The conversion of `model-led-development` ends with `model-led-references-conversion-k117`. The cleanup
  leaves of the skill start after that leaf.
- `model-led-core-k102` cleans up these files after the conversion. Its review
  compares the snapshot text with the cleaned-up text, so it covers this
  conversion. This leaf cuts no review.
- Meaning wins over a rule. Where a rule would weaken the behaviour of the
  skill, keep the wording and mark a departure.
- The skill is too large for one session, so several leaves convert it. The
  integration `review-plan-k109` gives the reason.

## Decisions (running log)

**Both files matched the snapshot.** On 2026-12-10 `SKILL.md` and
`references/keeping-a-log.md` matched their text at `0a294100`. Before the
conversion, the checker found 128 hard findings in the two files.

**Each file converted whole, as its own change.** `SKILL.md` came first, then
`references/keeping-a-log.md`. Each change holds one file. Both copies of the
checker pass on both files. One copy is in the repository, and the other is the
copy that this session's gate runs.

**Four departures, all for `synonym-rotation`.** Each marker states its reason.

- The two files use "repair" for a change to code, a model or a control. They
  use "correct" for a change to prose or a specification. `keeping-a-log.md`
  also uses "fix" for the resolution of a finding. Each file carries a marker
  where the second word first appears. `keeping-a-log.md` also has one where
  the third word first appears.
- In `keeping-a-log.md`, the heading of the hypotheses section keeps
  "quietly confirmed". There, the word names a hypothesis accepted without a
  test, not a check.

**Other word choices.** Where a word of the same group had the same sense, the
conversion used one word. "Fixing the claims in advance" became "Settling the
claims in advance", because "fix" there means "settle". "Verified" became
"checked" or "covered". "Confirmed" became "agreed with" or "support". "Earns
its keep" became "pays for itself", which `keeping-a-log.md` already uses.

**No other edit.** The conversion kept every heading, link, citation key and
code span. Each quotation keeps its words on one line, so that the checker
masks it. Two runs of parallel items became lists: the five modules that
failed reachability, and the three named controls. Their words did not change.

**No pinned statement and no upstream text.** No conformance manifest pins a
phrase of either file. The design manifest has no row with an owner in
`craft/`. `PROVENANCE.md` states that the skill has no external prior art, so
no provenance comment changed.

A scan took every quoted literal of at least
12 characters from the repository's code, script and data files, `.grove/`
excepted. Eight of those literals occurred in the original files, all
incidental, such as "the specification". Each literal survives in the
converted text.

**The checks pass.** The root `check` passed after both changes, including
the design folder's conformance check.
