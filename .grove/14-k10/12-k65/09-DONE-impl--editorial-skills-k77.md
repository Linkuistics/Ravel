# editorial-skills-k77

## Goal

Clean up the editorial family, its four stages and the walkthrough skill.
Follow the cleanup protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `skills/editorial-family/`
  - `skills/grove-draft/`, `skills/grove-copy-edit/`, `skills/grove-art/` and
    `skills/grove-proof/`
  - `craft/writing-code-walkthroughs/`
- The original text is at the snapshot commit `bfe85a9e`, under
  `packs/writing/plugins/writing/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `bfe85a9e` with the cleaned-up
  text, against the record of intended semantics.
- The regression screen compares the original, simplified and no-guidance
  variants of `grove-draft` on its two tasks: Claude Code, three sessions for
  each variant.

## Done when

- Each file that this leaf covers is converted whole, as its own change,
  before any other edit. The checker passes, or a marked departure accepts
  each finding.
- The record of intended semantics covers each skill or part that this leaf
  covers.
- The edits that are not substantive are made, and each substantive change is
  a proposal in the folder's `proposals.md`.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- `writing-code-walkthroughs` stays out of the screen, and its record
  `behavioral-acceptance-is-closed-unmet` stays as it is.
- The family file binds the four stages. Clean it up first, so that the stages
  point to its final text.

## Decisions (running log)

**Each file converted as its own commit.** On 2026-11-30 this leaf
converted the six files in this order: `editorial-family`, `grove-draft`,
`grove-copy-edit`, `grove-art`, `grove-proof` and
`writing-code-walkthroughs`. The text before this leaf was the snapshot text, with
only the move to `skills/`. Each commit holds one file. After each commit, the
checker passed, and the pack's conformance check passed alone and with Grove's
core.

**Every pinned phrase stays word for word.** The conversion rewrote the
sentences around each pinned phrase of `rules.tsv`, and it changed no row. So
the folder needs no list of removed paraphrases.

**A marker that accepts nothing goes.** A script removed each departure
marker in turn and ran the checker. Six markers of the snapshot and two of the
conversion accepted no finding. The conversion of `grove-art` and
`grove-copy-edit` removed three of them. The cleanup removes the other five,
in `editorial-family` and `grove-draft`.

**The descriptions in the front matter.** The question 9 of
`review-method-k29` counts a changed description as substantive. The four
stage descriptions and the family description pass the checker, so they stay
as they are. The checker reads the description of `writing-code-walkthroughs`
as prose, and its second sentence had 31 words. No marker can stand inside
front matter. So the conversion split that sentence into two, with the same
words and the same meaning.

The review can challenge this reading.

**The review section of the family file names spine text that no longer
exists.** The section "Your review allowance is the ordinary producer's" cites
an allowance of one in-session reviewer, a four-step pass and a case for a
producer that already has a review. Grove's spine had them at commit
`f45c5a53` in `references/execute.md`. The spine in `skills/looper` now says
that routine checks have no quota for each leaf, and that an adversarial
review needs a separate `review-<producer>` leaf. The conversion kept the old
meaning, because the fix changes what a stage may do. It is a proposal.

**The cleanup edits keep every rule.** Each edit explains a word or a name
that a person outside Grove cannot decode, or gives a heading a plain
subject.

- The family file says what a leaf, a node and a cut are. It says that a
  review session only reports. It names the `grove` skill as the holder of
  `DOCUMENT-CONTRACT-FORMAT.md` before it cites the file.
- Three headings of the family file state their subject plainly. No file
  links to their anchors, and the text that names them by title follows.
- `grove-draft` names the two folded stages, structure and technical truth,
  as its own section "Two folded charters" does. It says what a node file and
  the bootstrap are.
- `grove-copy-edit` says what a document set is, in the words of
  `DOCUMENT-CONTRACT-FORMAT.md`.
- `grove-art` says "a fenced block of plain text" for "a text fence". A
  sentence under "Two rules, and they are the whole charter" says that the
  other sections say how `art` works.
- `grove-proof` says where the close of a node promotes a surviving entry,
  as Grove's `references/retire.md` states.
- `writing-code-walkthroughs` says what the public seam is.

**"If so, continue" stays as the original word.** The conversion first wrote
"continue to the next test". That reading is likely, but it resolves an
ambiguity. So the cleanup restored "continue", and a proposal states the
reading.

**Six records of intended semantics.** One record for each skill, in
`skills/writing/docs/semantics/`. Each names the snapshot path, the Grove
commit and the absence of upstream prose. Each lists its open points, and
each open point that needs the owner has a proposal.

**Seven proposals.** `proposals.md` gains the section "The editorial skills
and the walkthrough skill":

1. The review section of the family follows the current spine.
2. The stage that finds the defect joins the correction run.
3. A stop says what the session reports and how it ends.
4. The owner's reaction before a migration of figures.
5. Plain descriptions for the four stage skills.
6. One name for a reference that a later slice resolves.
7. "If so, continue" names the next test.

The proposed texts passed the checker as prose.

**The root check, before the commit.** One run of the root `check` passed
every step up to `check:regression-screen`, the launcher's tests included.
That step refused the working tree, because the cleanup of the screened
skill `grove-draft` had no commit yet. The screen builds its simplified
variant from a commit, so that step and the steps after it run after the
commit.

**The review is cut.** `leaf-insert` placed `editorial-skills-k126`, kind
`review-impl`, on the next sibling entry, before the sitting
`writing-decisions-k78`. Its body gives the original, the cleaned-up text,
the six records, the proposals and six doubts, and no conclusion of this
leaf. The session environment holds no `GROVE_PROVIDER_EVIDENCE`, and the
launch is not a legacy dispatch, so the review gets no `**Creator:**` line.

After the commit, `check:regression-screen` and the two checks of
`universal-grammar` passed. So each step of the root `check` passed in one run
or the other.
