# model-led-references-k103

## Goal

Clean up the second half of `model-led-development`. Follow the cleanup
protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `references/routing-table.md` and `references/instruments.md`
- The original text is at the snapshot commit `0a294100`, under
  `skills/design/plugins/design/craft/model-led-development/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.
- The commit of `model-led-core-k199` records a fresh reader's marks on this
  leaf's two files, under "Out-of-scope reader observations". This leaf
  judges them as part of its cleanup.

## Comparisons

- The review compares the original text at `0a294100` with the cleaned-up
  text, against the record of intended semantics.
- No skill of this leaf is screened. Its review judges the text alone.

## Done when

- The conversion leaves `model-led-core-conversion-k116` to `model-led-references-conversion-k117`
  converted `model-led-development` whole. This leaf starts from that text, and it
  converts no file. After its edits, the checker passes, or a marked
  departure accepts each finding.
- The record of intended semantics covers each skill or part that this leaf
  covers.
- The edits that are not substantive are made, and each substantive change is
  a proposal in the folder's `proposals.md`.
- The record of `model-led-development` is complete.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- The review of this leaf reads the whole skill, because the two halves share
  one record.

## Decisions (running log)

**The files start from the conversion.** On 2026-12-10 only the two
conversion commits of `model-led-references-conversion-k117` had changed
`routing-table.md` and `instruments.md` since `0a294100`. Both passed both
copies of the checker before this leaf began. This leaf converted no file.

**The log explains the obscure passages.** The cleanup read the entries of
`looper/docs/formalism-findings.md` behind each passage that it explained.
They are entries 003, 010, 012, 016, 022, 023 and 025, and the early routing
table. It also read the note on the distillation, and the hypothesis that
compared temporal and executable models. From them, "landings" are the shifts of
entries, and "the contract stage" is the step that removes the old
implementation. "An unchanged inode says nothing read them" means that the
library did not read the file and write it again.

**The routing table explains its words in one place.** A lookup table has no
first passage that every reader meets. So `routing-table.md` gains a section
before its tables that states the two campaigns, the words of the field that
stay, and the library's own words. Each other change replaces a coined word
with an explicit one, as the first half did. The record lists each pair.

**The library's "leaf" and "node" stay where the table explains them.** The
quoted refusal *a leaf, which holds nothing* is the library's own text. The
table's new section says that the library calls a file a leaf and a directory
a node. Everywhere else, "leaf" became "task" or "file".

**Two statements of the evidence are corrected, not proposed.**
`instruments.md` said that every instrument costs minutes and needs no
tooling. The log records a cost for a mutation round and for a sweep only. The
opening now gives those two costs. The inode row read two ways, and entry 016
settles it.

`model-led-core-k200` set the precedent: a correction of a statement of the
evidence changes no rule. The review checks both.

**Lean is stated from general knowledge.** The log names Lean and says nothing
more. The routing table calls it a proof assistant that proves a claim for
every input. The record names this as an open point.

**The pinned phrase is now a pointer.** `instruments.md` no longer repeats
"clean-here plus dirty-there cannot be produced by a broken instrument". It
keeps the rule to pair a sweep with both controls, and it points to
`checking-a-repository-wide-claim` for the controls. Question 9 counts a
pointer that replaces a repeated statement as not substantive. A search of
`skills/design` for the phrase now finds nothing.

**Three anchors changed with their headings.** "Routing itself", "Consumer-side
questions" and "The instrument-reports-less-than-it-has failure" have new
headings. A search of every Markdown file outside `.grove/` found no link to
the old anchors. The same command found the new anchors, and `git grep` found
the old one at `HEAD` in the routing table alone.

**A script compared the two versions.** Every citation key, code span and
number of the converted text survives in the cleaned-up text. The number of
table rows is the same. Only the three renamed anchors left the links.

**No proposal.** Each change rewords a passage, explains a term, corrects a
statement of the evidence or replaces a repeated statement with a pointer.
`proposals.md` now says that this half added no proposal.

**The record is complete.** `skills/design/docs/semantics/model-led-development.md`
now covers all four files. It gains two sections for the rules of the routing
table and of `instruments.md`. It also gains these parts:

- three rules that the agent must not break, and one freedom
- the names and headings that changed, and the explanations
- two corrections, two open points and the pinned wording

**The fresh reader's marks are settled.** The commit of `model-led-core-k199`
listed five marks on these files. Each is settled:

- The local library terms are explained.
- The inode row says what an unchanged inode shows.
- Lean is introduced.
- The opening of `instruments.md` no longer promises minutes and no tooling
  for every instrument.
- "The contract stage" became "before the old implementation is removed".

**The root check passed.** After the last edit of the skill, the record and
the proposals, the root `check` reported that all 18 principal checks pass,
with exit 0. That includes the design folder's conformance check, alone and in
the aggregate. A digest of every file under `skills/design/`, `target/`
excepted, was the same before and after the run. Both copies of the checker
report no hard finding on the two skill files, the record, the proposals and
this log.

**The review is cut.** `leaf-insert` placed `model-led-references-k201`, kind
`review-impl`, on the next sibling entry, `design-crafts-k104`, before the
sitting. Its body gives the original, the cleaned-up text, the record, the
proposals and eight doubts, and no conclusion of this leaf. The session
environment holds no `GROVE_PROVIDER_EVIDENCE`, and this session is not a
legacy dispatch, so the review has no `**Creator:**` line. Live siblings
remain, so no node closes.
