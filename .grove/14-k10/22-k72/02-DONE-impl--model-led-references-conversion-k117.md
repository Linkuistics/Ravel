# model-led-references-conversion-k117

## Goal

Convert the second half of `model-led-development` by the writing rules, before any cleanup edit
of the skill. Make no other edit.

## Context

- The files that this leaf covers:
  - `references/routing-table.md` and `references/instruments.md`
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

- This leaf ends the conversion of `model-led-development`. No cleanup edit of the
  skill comes before it.
- `model-led-references-k103` cleans up these files after the conversion. Its review
  compares the snapshot text with the cleaned-up text, so it covers this
  conversion. This leaf cuts no review.
- Meaning wins over a rule. Where a rule would weaken the behaviour of the
  skill, keep the wording and mark a departure.
- The skill is too large for one session, so several leaves convert it. The
  integration `review-plan-k109` gives the reason.

## Decisions (running log)

**Both files matched the snapshot.** On 2026-12-10 `references/routing-table.md`
and `references/instruments.md` matched their text at `0a294100`. Before the
conversion, the checker found 62 hard findings in the routing table and 39 in
`instruments.md`.

**The routing table converted whole, as its own change.** Both copies of the
checker pass on it. One copy is in the repository, and the other is the copy
that this session's gate runs. The change kept every heading, link, code span,
quotation, citation key and table row. A script compared these spans between
the two versions.

**The routing table carries one departure, for `synonym-rotation`.** It
follows the convention of `model-led-core-conversion-k116`. "Repair" names a
change to code, a model or a control. "Correct" names a change to prose or a
specification, here the rows of a reachability table. The marker is on the row
where "corrected" first appears.

**Word choices in the routing table.** Where a word of the same group had the
same sense, the conversion used one word. "Confirmed" became "supported" and
"agreed with". "Verified" and "verifies" became "checked" and "checks". The
adjective "silently correct" became "silently right". "A halting branch"
became "the branch that stops at such a name".

The question cells keep their dashes, because no rule asks for a change there.

**`instruments.md` converted whole, as its own change.** Both copies of the
checker pass on it. The same comparison found every heading, link, code span,
quotation, citation key and table row in the converted text.

**`instruments.md` carries one departure, for `synonym-rotation`.** It has the
same reason as the routing table's marker. "Repair" names the change to code in
the third sharpening and in the repair of two trait-shape defects. "Correct"
names the four rows of the reachability table. The marker is on the paragraph
where "corrected" first appears.

**Word choices in `instruments.md`.** "A fix" became "a repair", because it
names a change to code.
"A correct helper that nothing calls"
became
"a helper that nothing calls, and that has no defect".
"A halting branch" became
"the branch that stops at such a name",
as in the routing table. One paragraph of the error-message section split in
two, to keep six sentences at most. Its words and its order did not change.

**The pinned phrase keeps its words.** The design brief notes that
`instruments.md` repeats a phrase that the engineering skill
`checking-a-repository-wide-claim` pins: "clean-here plus dirty-there cannot be
produced by a broken instrument". The conversion kept it word for word, and only
a "But" now opens its sentence. The phrase still has one site in the file, as at
the snapshot. `model-led-references-k103` replaces the copy with a pointer.

**No pinned statement and no upstream text.** No row of the design manifest has
an owner in `craft/`, so no manifest row and no removed paraphrase changed.
`PROVENANCE.md` states that the skill has no external prior art, so no
provenance comment changed. A scan took every quoted literal of at least 12
characters from the repository's code, script and data files, `.grove/`
excepted. Each literal that occurred in the two original files is incidental,
such as "implementation". Each survives in the converted text, and so does "the
species follows from the parts", which also occurs in a source file of
`ordinal-fs-tree`.

**The checks pass.** The root `check` passed after both changes, including the
design folder's conformance check. No review names this leaf, so no provider
evidence changed. This retirement closes no node, because `design-review-k72`
still has live leaves.
