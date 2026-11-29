# tc-references-k76

## Goal

Clean up the second half of `technical-communication`. Follow the cleanup
protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `references/words.md`, `references/verbs.md` and `references/sentences.md`
  - `references/punctuation.md` and `references/noun-clusters.md`
- The original text is at the snapshot commit `bfe85a9e`, under
  `packs/writing/plugins/writing/craft/technical-communication/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `bfe85a9e` with the cleaned-up
  text, against the record of intended semantics.
- The regression screen compares the original, simplified and no-guidance
  variants of `technical-communication`, as `tc-core` states.

## Done when

- The conversion leaves `tc-core-conversion-k110` to `tc-references-conversion-k111`
  converted `technical-communication` whole. This leaf starts from that text, and it
  converts no file. After its edits, the checker passes, or a marked
  departure accepts each finding.
- The record of intended semantics covers each skill or part that this leaf
  covers.
- The edits that are not substantive are made, and each substantive change is
  a proposal in the folder's `proposals.md`.
- The record of `technical-communication` is complete.
- The proposals carry the test of need for `domain-terms` from
  Linkuistics/Ravel#8. In text to the human, a project term stays only when
  the decision needs it. A physical description comes first.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- The review of this leaf reads the whole skill, because the two halves share
  one record.
- The running log of `tc-references-conversion-k111` lists the defects that
  the conversion found and left, because each fix changes a fact or adds
  teaching. Decide each of them here.
- The review of the first half, `tc-core-k122`, marked six passages in this
  leaf's files. Its commit message gives each one as C13 to C18, and
  `tc-core-k123` passed them here without judging them. Coordinates refer to
  commit `79acd6fd`.
  - C13: the openings and coverage tables of the five files say "Part 1" and
    give rule numbers with no name of the standard. The first half now names
    ASD-STE100 beside "Part 1".
  - C14: `words.md`, `domain-verbs`, uses Grove examples, "retire a leaf" and
    "decompose a node". Judge them with the test of need for project terms.
  - C15: some headings give only a rule identifier, such as `keep-that`. A
    plain subject beside it is optional, and the identifiers stay.
  - C16: `punctuation.md:99-100` says that a code span counts no word, but
    its example counts 3 words where 2 remain. Check how the checker masks a
    code span before you change the example. Do not change the counting.
  - C17: `punctuation.md:119-123` says that the hard count for each 100
    words divides the hard findings by the words. `score_reply` in
    `scripts/ste-lint.py` computes `round(hard * 100 / words, 1)`, and it
    gives no score for a reply with no prose words.
  - C18: `sentences.md:110-115` shortens "build the wheel that the index
    accepts" to "Build the wheel", and the example loses a property of the
    wheel. `procedures.md` had the same fault, and `tc-core-k123` fixed it
    there.

## Decisions (running log)

**The six passages of the first review, decided.** On 2026-11-30 this leaf
checked C13 to C18 against the text at `2e7dc232`, the snapshot `bfe85a9e`
and the checker. None of them changes a rule, so each fix is not substantive.

- C13: each opening names ASD-STE100 beside "Part 1", in the words of the
  first half. Each coverage table says that its numbers are rules of the
  standard.
- C14: the Grove verbs "retire a leaf" and "decompose a node" leave
  `domain-verbs`. A person outside Grove cannot decode them, and the test of
  need gives them no place in an example. A neutral example with a plain
  description replaces them. The three conditions for a project verb stay.
- C15: the headings keep their identifiers alone. The first half kept the
  same form, and the table at the top of each file gives the plain idea of
  each identifier. A change in one half only would give the skill two forms.
- C16: the checker counts "Run `jj split` now." as 2 words, and the rule
  says that a code span counts nothing. The example is wrong, so it now says
  2 words. The counting stays.
- C17: `score_reply` computes `round(hard * 100 / words, 1)` and returns no
  score for a reply with no prose words. The text now gives that formula and
  that exception, with a plain statement of the reply log.
- C18: the long-sentence example in `sentences.md` keeps "that the index
  accepts" in its second step.

**The three defects of the conversion, decided.**

- "This repository's prose" in `domain-verbs` named the Grove repository,
  which no longer holds the skill. The sentence goes with the Grove verbs of
  C14. The rule for a project verb does not change.
- The reply log and its two fields get a local explanation, under C17.
- The row of `passive-voice` in `verbs.md` says "only", and the core table of
  `SKILL.md` does not. Both rows open with "Name the actor", and the detailed
  rule rewrites every passive whose actor the text can name. So "only" is the
  exact restriction, and `SKILL.md` gains it. The two rows then agree word for
  word. The snapshot had the same difference.

**Four more edits keep every rule.** Each makes a passage say its rule in
plain words, or one name stay with one thing.

- `words.md`, `domain-terms`: "a context file" now says what the file is, a
  file that defines the project's terms.
- `verbs.md`, `ing-forms`: "An '-ing' word keeps two jobs" could mean that
  the word must do both. It now says "can still do two jobs".
- `sentences.md`, `vertical-list`: "period" became "full stop", the name that
  `punctuation.md` uses for the same mark.
- `punctuation.md`, `hyphen-compound`: "A prefix before a vowel that repeats
  a vowel or could be misread" now states its condition in a second
  sentence. "Before a word that starts with a vowel" scopes both cases, as
  the original grammar does.

**`sentences.md` keeps no coverage table.** The snapshot had none either. A
table needs the numbers of the standard for each identifier, and the skill
carries no text of the standard to take them from. So this leaf adds none.

**One proposal for this half: the test of need.** `proposals.md` gains a
section for this half with one proposal. It adds a test of need to
`domain-terms` and a fourth condition for a project verb. It carries the three
parts of the suggestion of issue 8: need, a physical description first, and an
everyday example for each kept term. The proposed text passed the checker as
prose.

**The wider test is this leaf's judgement.** The issue tests need against
"the decision". The proposal also keeps a term that the reader needs to
follow a text that asks for no decision. It states the words of the issue as
the other option. The owner decides in the sitting.

**The review is cut.** `leaf-insert` placed `tc-references-k124`, kind
`review-impl`, on the next sibling entry, before `editorial-skills-k77` and
the sitting. Its body gives the original, the cleaned-up text, the record,
the proposal and five doubts, and no conclusion of this leaf. This session
carries no provider evidence, so the review gets no `**Creator:**` line.

**No other change of a rule surfaced.** The explanatory sentence after a step
in `sentences.md` already belongs to the proposal of the first half on
`procedures.md`. The new section points to it.

**The record is complete.** Its second half gives each file of this half a
section of rules, then what the agent is free to do and the open points. Its
introduction now says that it describes the skill after both cleanups.

**The checks.** The writing folder's checks passed after the last edit. One
run of the root `check` passed every step up to `check:regression-screen`,
the launcher's 1,367 tests included. That step refused the working tree,
because the edits of a screened skill had no commit yet. The screen builds
its simplified variant from a commit, so the step runs after the commit.

After the commit, `check:regression-screen` and the two checks of
`universal-grammar` passed. So each step of the root `check` passed in one run
or the other.
