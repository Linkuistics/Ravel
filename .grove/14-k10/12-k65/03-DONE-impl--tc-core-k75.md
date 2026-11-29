# tc-core-k75

## Goal

Clean up the first half of `technical-communication`. Follow the cleanup
protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `SKILL.md`
  - `always-on/instruction.md` and `always-on/reminder.md`
  - `references/practices.md`, `references/safety.md`,
    `references/procedures.md` and `references/descriptions.md`
  - the behaviour of the hook scripts, for the record only, because they are
    code
- The original text is at the snapshot commit `bfe85a9e`, under
  `packs/writing/plugins/writing/craft/technical-communication/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `bfe85a9e` with the cleaned-up
  text, against the record of intended semantics.
- The regression screen compares the original, simplified and no-guidance
  variants of `technical-communication` on its two tasks: Claude Code and
  Codex, three sessions for each variant.

## Done when

- The conversion leaves `tc-core-conversion-k110` to `tc-references-conversion-k111`
  converted `technical-communication` whole. This leaf starts from that text, and it
  converts no file. After its edits, the checker passes, or a marked
  departure accepts each finding.
- The record of intended semantics covers each skill or part that this leaf
  covers.
- The edits that are not substantive are made, and each substantive change is
  a proposal in the folder's `proposals.md`.
- The proposals carry the suggestions of Linkuistics/Ravel#8 for the writing
  rules. They are the reader item in the precedence order and the hard rule
  `coded-reference`. They also include the reference file for a decision
  request and the reader lines of the always-on instruction.
- The proposals carry the four hook suggestions of issue 8. Two are a score
  for every text of a turn and the check of the question dialog. The other two
  are the blocking stop and the check of the text in diagram boxes. The
  proposals also carry the matching change of the record
  `documents-are-gated-replies-are-measured`.
- A proposal changes the instruction never to convert upstream text, so that
  the rules agree with question 13 of `review-method-k29`.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- `tc-references` writes the rest of the skill's record. Start the record with
  a section for each half.
- The test of need for `domain-terms` belongs to `tc-references`, because its
  rule text is in `references/words.md`. The summary in `SKILL.md` follows
  that proposal.
- The always-on instruction is the text that every session holds. A change to
  its rules is substantive.
- A score for every text of a turn, and a gate on replies, both break the
  series of the reply log. Each proposal states that cost.
- The running log of `tc-core-conversion-k110` lists the defects that the
  conversion found and left, because each fix changes a fact or a rule.
  Decide each of them here.

## Decisions (running log)

**The defects that the conversion left, decided.** On 2026-11-30 this leaf
classified the five defects of `tc-core-conversion-k110` by question 9 of
`review-method-k29`.

- The count in `practices.md` is wrong, and the fix is not substantive. The
  file restates three rules and eight recommendations, under seven
  identifiers, because `clear-pronoun` covers two recommendations. The fix
  makes a statement of the file about itself true, and the rules do not change.
- The example of `command-first` in `safety.md` breaks its own rule. The fix
  is not substantive: the example starts its safe action with "Instead", and
  the rule stays as it is.
- "After the step" in `safety.md` is a proposal. A fix must choose the scope
  of the report, either a step that cannot be undone or any destructive step.
  That choice changes when the agent must report, so the record changes.
- The terms in `SKILL.md` without a local explanation get one, and the fix is
  not substantive. The new text describes the hooks and the checker as they
  are. No rule changes.
- The rule never to convert upstream text is a proposal, as the leaf requires.

**The always-on files stay as they are.** A change to their text reaches every
session, and the spec of the skill mirrors the instruction item by item. The
term "gate" there has no local explanation, but the fix belongs with the
reader lines of issue 8, which are a proposal.

**The edits that are not substantive.** Each keeps every rule, and the record
describes the old text and the new text in the same words.

- `SKILL.md` gains a plain statement of ASD-STE100, of the checker and of the
  hooks in its opening. A new section, "The always-on layers", describes the
  four hooks as `tc_hook.py` runs them. The terms "gate", "log" and "`auto`
  mode" now have a local explanation, and level `none` in the core table does
  too. "The checker does not read a reply" became "Nothing checks a reply
  before the human sees it", because the reply log runs the checker on each
  reply. "A grove session" now says what such a session does with commits.
- Each reference file of this half names ASD-STE100 beside "Part 1", and
  each coverage table says what its numbers are.
- In `safety.md`, the heading "In a reply and in a document" became "Where and
  when to write safety text", because the section also covers a prompt and a
  report. "The text of a label" became "How a label looks", because the
  sentence is about bold type and capital letters.
- In `procedures.md`, the paragraph on hidden notes now says that it is a
  test.

**"A second sentence, when the result follows at once" stays.** In
`procedures.md`, the condition of that sentence is unclear. A rewording would
choose one reading, so this leaf leaves it for the review to judge.

**The proposals, written.** `skills/writing/docs/semantics/proposals.md` holds
eleven proposals for this half. Four carry issue 8 for the writing rules: the
reader in the precedence order, `coded-reference`, the reference file for a
decision request and the reader lines. Four carry its hooks, and one more
changes the record `documents-are-gated-replies-are-measured`. One changes the
rule on upstream text, and one is the scope of "After the step". The proposals
use plain headings and no codes, because the owner reads them in the sitting.

**Three recommendations inside the proposals are this leaf's judgement.** The
blocked stop uses a threshold of 3 coded references, from the counts of issue
8. The rule on upstream text keeps the classes that the gate already skips, so
vendored copies still never convert. "After the step" takes the wider scope of
a destructive step. The owner decides each in the sitting.

**The proposed texts pass the checker.** The checker skips code blocks, so
this leaf extracted each proposed text and checked it as prose.

**The record and the README.** The record of intended semantics is
`skills/writing/docs/semantics/technical-communication.md`. Its first half
covers the seven files and the hooks, and its second half waits for
`tc-references-k76`. The pack README lists the record and the proposals in its
table of documents.

**The review is cut.** `leaf-insert` placed `tc-core-k122`, kind
`review-impl`, on the next sibling entry, so it runs before
`tc-references-k76` and before the sitting. Its body gives the original, the
cleaned-up text, the record, the proposals and five doubts, and no conclusion
of this leaf. This session carries no provider evidence, so the review gets no
`**Creator:**` line.

**The checks.** The writing folder's checks passed after the last edit. Three
runs of the root `check` followed.

- The first run stopped in `rhai:absent`, at
  `worker_reap_admission_nofault_unicode`. The Lua worker missed its selection
  bound of 1,000 ms.
- The second run stopped in the launcher's tests, at
  `the_deadline_of_one_run_ends_only_the_run_and_clears_its_group`. Its child
  did not print "started" before the deadline.
- The third run passed every step up to `check:regression-screen`, the
  launcher's 911 tests included. That step refused the working tree, because
  the edits of a screened skill had no commit yet. The screen builds its
  simplified variant from a commit, so the step must run after the commit.

The two launcher failures are timing tests, in a different test each time, and
this leaf changed no launcher file. `tc-core-conversion-k110` saw the same
class of failure.

After the commit, `check:regression-screen` and the two checks of
`universal-grammar` passed. So each step of the root `check` passed in one run
or the other.
