# book-k281

## Goal

Copy-edit the Ravel book again after the draft correction `book-k280`.

## Context

This leaf is the second step of the first correction run. Draft
changes teaching, normative sentences and layout in all eleven
chapters. Each change needs the sentence work that `book-k279` did.
Read the whole book, as each stage does. Give most attention to the
places that `book-k280` changed.

Use the same inputs as `book-k279`: `launcher/docs/book/contract.md`,
`launcher/docs/book/ste.md` and `launcher/CONTEXT.md`. The running log
of `book-k279` records two word decisions. "Launch" names the creation
of the managed process, and "start" names another process or step.
"Fixed" is an adjective, not a repair.

## Done when

- Every chapter meets the prose contract within the copy-edit charter.
- The session checker reports no hard finding in the chapters. Each
  departure marker sits on its own line before a paragraph, or inside
  a table row. A marker inside a paragraph splits it.
- The whole-book checks pass.
- The existing `art` leaf `book-k282` stands next. Cut nothing.

## Notes

The node brief lists the figure defects for art and the checks for
proof. Add a defect that you find to that list. A defect that draft
owns is an escalation now, because a second correction run of draft
against this book needs a decision. Stop and say so.

## Decisions (running log)

The baseline on the text of `book-k280` is clean. The session checker
reports no hard finding in the chapters. Strict `docs:ste` and
`docs:breaks` pass on all eleven chapters.

Copy-edit the book with six bounded helpers of the same model. Give
each helper one group of chapters: 1–3, 4, 5, 6, 7–9 and 10–11. No two
helpers edit one file. Each helper reads its whole group and gives most
attention to the hunks of `book-k280`. Each helper reports findings
outside the charter and leaves them unchanged. This session then checks the
helpers' diffs, the terms across the book and every whole-book check.

In chapter 4, "Check the delivery before launch" gave the commands in
a fragment, but no sentence told the reader to run them. The opening
now says this. The steps and the fragment stay unchanged, so this is
copy-edit work and no escalation. Keep the helper's change of the
hook trial dates to the form `2026-12-14`, which the book uses.

Send no second draft run. The helpers placed several findings with
draft. Each one is an error that `proof` repairs, because its charter
covers every class. Wrong facts, lost referents, term clashes, a
missing condition and a late explanation are errors of this type. No
finding needs new teaching, a change of a rule's force or a new
layout. The node brief lists each one for proof or art.

Use “priority” in prose for the order in which one outcome wins, as
most chapters did. Use “type” for the everyday sense of “kind”. The
heading “Three different kinds of information” becomes “Three
different types of information”, and its 14 links follow it. The
evidence record `rhai-book-proof-k136/links.json` is history, so it
keeps the old anchor. `ste.md` records both decisions.

Move the three departure markers that sat in prose to their own lines.
Keep the other markers. A test that removes one marker at a time
cannot prove that a marker is unused, because two markers can cover
one block.

## Final validation

In `launcher`, these checks passed on the final text. The SHA-256
digests of the 90 files under `docs/book` agreed before and after the
run.

- Strict `docs:ste` and `docs:breaks` on all eleven chapters.
- The session checker: no hard finding in the chapters.
- `docs:examples`: 27 complete examples passed, and 91 fragments did
  not run.
- `docs:excerpts`: 24 excerpts matched.
- `docs:figures`: 21 figures matched their sources.
- The chapter 3 version check and `docs:book:build`.
- 1,435 local references in the 11 built chapters resolved, with
  1,056 anchors. A control with the old chapter 2 anchor failed with
  status 1.

The wider `docs:ste` scan still reports “previewing” and “upgrading”
in `launcher/README.md`, outside the book.
