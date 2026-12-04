# writing-changes-k79

## Goal

Apply the changes that the owner approved in the writing sitting. Follow the
cleanup protocol in the corpus-review brief.

## Context

- The running log of the writing sitting.
- `skills/writing/docs/semantics/proposals.md` and the records beside it.

## Done when

- Each approved change is applied, in the owner's text where the owner
  changed it.
- No rejected proposal is applied.
- Each record of intended semantics describes the new text.
- Each reworded pinned statement has its new row in the conformance manifest,
  and its retired wording is in the list of removed paraphrases.
- The folder's checks and the root `check` pass.
- The approved hook changes are left to the node `hook-checks`, and the
  running log says which they are.
- The shared instructions of the clarity reviewer agree with the approved
  reader rules. A substantial change of them gets an adversarial review only
  when independent challenge is warranted again.

## Decisions (running log)

**The leaf splits into two flat slices.** This leaf applies every approved
change of the sitting, except one. The recast of the pack's existing
instructions in positive form, from question 10, goes to the sibling
`positive-instructions-k128`. About a hundred lines of the pack hold a
prohibition, and many of them carry pinned statements. That sweep needs its
own session. The two slices share this node's context, so a child node adds
nothing.

**The second review covers the new texts after the recast.** The owner changed
the texts of questions 3, 5 and 10, and the owner did not see the recast. By
the cleanup protocol, those texts need a second review. The sibling cuts it as
its last act, so one review reads all the new texts together.

**The hook changes go to the node `hook-checks`.** The leaf `reply-checks-k82`
builds them. They are these approved changes:

- Question 7: the reply log scores every text of a turn.
- Question 8: the question check, with task names and option labels.
- Question 9: the blocked stop, with its cap.
- Question 12: the check on diagram labels.
- Question 27: the change of the record
  `documents-are-gated-replies-are-measured`.
- Question 10, in part: each finding message of the new checks says what to
  write instead.

The text of `SKILL.md` that describes the hooks changes with them. So this
leaf leaves two parts as they are: the section "The always-on layers", and the
hook sentences of "The checker".

**The symbol pattern is wider than proposed.** The sitting asked the
application to widen the pattern for symbols of `coded-reference`. The pattern
now takes a name with one underscore or more, and with digits in its parts.
So it finds `last_assistant_message` and `utf_8`. A self-test case pins each
pattern, and a scratch mutation of each pattern made the self-test fail.

**The checker reports code spans in a reply only.** Masking keeps the two
backticks of a code span, so a reply counts each pair as a candidate. A
document never counts a code span.

**The instruction's budget rises to 3,000 characters.** With every approved
line, `always-on/instruction.md` holds 2,603 characters. The sitting read the
owner's words on question 10 as a direction: quality decides, and the budget
yields. The spec of the skill now states 3,000 characters and that reason.
Both harness caps stay far above the new size.

**The rule `positive-instruction` lives in `references/practices.md`.** That
file holds the habits of a careful writer, and the rule is a habit of the same
kind. The rule index and the reading guide of `SKILL.md` name it, and the
instruction carries one line for it.

**Three sections of the spec converted first.** The spec's statements of the
precedence order, the skipped classes and the checker's rules sat in sections
that the conversion had not reached. Each section converted as its own change,
before the edit, as `SKILL.md` directs.

**Two synonym findings came with the new descriptions.** The approved
descriptions of `grove-art` and `grove-copy-edit` say "corrects", and each
body said "fix" once. In `grove-art`, "the fix" became "the correction". In
`grove-copy-edit`, "never fixed here" is a pinned phrase, so a departure marker
accepts the finding.

**One row renamed, and no pinned phrase changed.** The row
`stage-review-allowance-is-the-producers` became
`stage-review-is-not-the-next-stage`, after the new heading "Review of a
stage". Its pinned phrase stays. No other row changed. So the folder needs no
list of removed paraphrases.

**Two reference files pass 300 lines.** `words.md` and `practices.md` now
exceed the spec's limit, which allows a table of contents instead. Each file
already opens with a table of its identifiers in the order of its sections.
A sentence now states that the table is the file's contents.

**The clarity reviewer gains the check on positive instructions.** Its other
checks already agreed with the approved reader rules. The check of identifiers
uses the deletion test. The check of project terms asks whether the person
could follow and act. The restatement belongs to an agreement point alone. The
map of sources gains a row for each approved reader rule.

**The root check runs after the commit.** The regression screen's harness test
refuses a working tree that changes a screened skill without a commit. It
compares Git's status with `HEAD`, and under jj `HEAD` is the parent of the
working change. A run before the commit failed on that test alone. So the
session commits first, and then runs the root check over the committed state.
