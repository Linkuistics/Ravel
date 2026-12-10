# model-led-core-k102

## Goal

Clean up the first half of `model-led-development`. Follow the cleanup
protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `SKILL.md`
  - `references/keeping-a-log.md`
- The original text is at the snapshot commit `0a294100`, under
  `skills/design/plugins/design/craft/model-led-development/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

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
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- `model-led-references` writes the rest of the skill's record.

## Decisions (running log)

**The files start from the conversion.** On 2026-12-10 only the four
conversion commits of `model-led-core-conversion-k116` and
`model-led-references-conversion-k117` had changed the skill since
`0a294100`. Both files of this leaf passed both copies of the checker before
the cleanup. This leaf converted no file.

**The source log explains the obscure passages.** Ravel holds Grove's
`docs/formalism-findings.md` and `docs/candidate-lessons.md` in
`looper/docs/`. The cleanup read the entries behind each passage that it
explained: 005, 015, 018, 021, 024, 045 and the synthesis. From them, a
"species" is the kind of an entry, and an "argument surface" is the set of
arguments that a command accepts. A "column" is one tool's set of models, a
"slice" is one increment of a model, and the "replay" checked each tool's
findings against the other tool's models. A "node" is a group of related
tasks.

**Entry 045 does not define `k`.** The skill now says that `k` is the number
of actions enabled at each step. That is the plain reading of `(1/k)^20`. The
record says so, and the review checks it.

**Explicit words replace the coined ones.** By lesson L132, the cleanup
replaced "leaf", "node", "column", "slice", "census", "producer",
"load-bearing" and other words. The record's table "Names that changed" lists
each pair. "Leaf" names a unit of evidence here, not a Grove command, so the
rule that keeps Grove's names in other skills does not apply. Each file states
that a task is one unit of planned work, done in one session.

**"Green" and "red" stay.** A first draft replaced them with "passing" in some
places. That gave one thing two names, so the cleanup kept the familiar words.
The opening of `SKILL.md` now says what each means.

**The opening names the duty to log.** `keeping-a-log.md` tells every session
that reaches for a formalism or runs one to append an entry. `SKILL.md`
reached that rule only through its provenance block. The opening now restates
it as a pointer. Question 9 of `review-method-k29` counts a pointer to an
existing rule as not substantive.

**The links to Grove stay.** The skill links the two records in the archived
Grove repository. The links resolve, and Ravel's copies in `looper/docs/` are
the same files. The record names this as an open point.

**Two proposals.** `skills/design/docs/semantics/proposals.md` is new, and
its section "model-led-development" holds them:

1. A plain description, without "argument surface" and "for free".
2. A rule for where the log lives. The recommendation is option A: one
   Markdown file in the project's repository, beside its design documents.

Each proposed text passed the checker as prose.

**The record covers this leaf's two files.**
`skills/design/docs/semantics/model-led-development.md` is new. It states the
rules of `SKILL.md` and `references/keeping-a-log.md`. `model-led-references-k103`
adds the part for the routing table and `instruments.md`.

**The README names the new directory.** The design README's section "Layout"
gains a line for `docs/semantics`.

**A script compared the two versions.** Every citation key, number and link
of the converted text survives in the cleaned-up text. Every code span
survives except `(family, obligation)`, which became words. Both copies of the
checker pass on the two skill files, the record, the proposals and the
README.

**The root check passed.** After the last edit, the root `check` passed every
step with exit 0. That includes the design folder's conformance check and
`check:pack-form`. A digest of every file under `skills/design/`, `target/`
excepted, was the same before and after the run.

**The review is cut.** `leaf-insert` placed `model-led-core-k199`, kind
`review-impl`, on the next sibling entry, `model-led-references-k103`, before
the sitting. Its body gives the original, the cleaned-up text, the record, the
proposals and eight doubts, and no conclusion of this leaf. The session
environment holds no `GROVE_PROVIDER_EVIDENCE`, and this session is not a
legacy dispatch, so the review has no `**Creator:**` line.
