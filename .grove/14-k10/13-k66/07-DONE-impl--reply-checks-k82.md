# reply-checks-k82

## Goal

Build the two blocking checks of Linkuistics/Ravel#8 in the writing pack.
Build the other hook changes that the writing sitting approved too.

## Context

- The running log of `writing-decisions` and of `writing-changes`.
- The new hook form from `hook-form-adapters-k81`.
- The hook scripts of `technical-communication`.

## Done when

- The check of the question dialog runs the reader checks on the question,
  the header, the labels, the descriptions and the previews. It denies the
  call with its findings, so that the model rewrites before the human sees it.
- Above its threshold, the check at the stop blocks the stop with its findings.
- Each other approved hook change works.
- The record `documents-are-gated-replies-are-measured` matches the owner's
  decision.
- The record of intended semantics of `technical-communication` describes the
  hooks as they now behave.
- Tests cover each check, and the writing folder's checks and the root `check`
  pass.

## Notes

- Where you can, replay the evidence of issue 8 as a test. The check must deny
  the dialog with 16 option codes, and the plain rewrite must pass.

## Decisions (running log)

**The checker holds the logic, and the hook core stays glue.** The checker
already owns the patterns, the scoring and the log. Four parts therefore join
`ste-lint.py`: the question check, the count at the stop, the reader of
diagram labels and the log of each text. Its self-test covers them.

The hook core maps
each event to them and writes the output. The root task `check:pack-form`
tests that glue through Ravel, with payloads of a fake Claude Code and of
Codex. The spec allowed only the self-test, but this leaf's acceptance asks for
tests of each check, and `check:pack-form` already exists.

**The question check uses the masking of the checker.** A task handle or an
option code does not count in a code span, a link target or a quotation. The
same holds for `coded-reference` everywhere else. The owner's answer to question 8
names code spans as a pattern that does not count.

**The count at the stop.** A code span counts from its second appearance with
the same text, over all the texts of the turn. A text with an `exempt` marker
does not count, because the human asked for that text in another form. The
hook writes its block also when `afterBlock` is true. Ravel ignores that
block, so the hook needs no guard, as the design of `hook-form-k80` states.

**The replay of issue 8 is a reconstruction.** The issue leaves out the
project, and the repository is public. The test therefore builds a question
dialog of the same shape, with 16 option codes, and a plain rewrite. It quotes
no text of the original session.

**The diagram check covers files and fenced blocks.** The gate reads the files
whose names end in `.d2`, `.mmd` or `.mermaid`. It also reads a fenced `d2` or
`mermaid` block in a prose document, because a page renders that block as a
diagram for the human. The text of a box is its label, or its key when it has
no label.

**The diagram check reports codes across the repository.** A survey on
5 December 2026 read 140 diagram sources: 13 in D2, 121 in Mermaid and 6
fenced blocks. Every report was a code that a reader of the diagram sees. The
design views of the launcher and of the looper hold such codes, and so does
one view of its documentation guidance. The gate acts on a write only, so those
files get findings when a session next writes them. The design views of the
writing pack hold none, and the self-test keeps it so.

**"D2" is a false alarm of the option code.** The name of the diagram language
matches the pattern. The question check refuses a question that names it, and
the owner accepted that cost of a false alarm in question 8. The spec names the
case.

**The design views follow the hooks.** The views of the events, of the log and
of the harnesses showed a reply hook that prints nothing. They now show the
question check, the blocked stop and the log of version 2. The pack's own task
rendered the three SVG files.

**One citation stays.** `looper/CONTEXT-MAP.md` links the record by its old
name in the archived WritingSkills repository, where that file still exists.
The move records and the proposals keep the old name as history. Each live
citation in this repository names the new file.

**The survey converted in part.** `harness-hooks-a.md` had never converted,
and it holds about 7,900 prose words. Its two sections that cite the record
converted as their own change, and the rest is in `pending` regions.

**The skill file holds 314 lines.** The spec allows 300 lines and never more
than 500. The new layers need the room, and "The checker" now points to them
instead of repeating them.

**The leaf cuts a review.** These hooks can refuse a question and hold a turn
in each session of the owner, so the artifact is load-bearing. The owner also
narrowed the proposals of questions 7 and 8, so the skill's new sentences are
not the approved text. The cleanup protocol asks for a second review in that
case. The review reads the hooks, the skill text and the record together.
