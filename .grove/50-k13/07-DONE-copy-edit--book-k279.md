# book-k279

## Goal

Copy-edit the whole Ravel book for the reader in the approved contract.
Keep the eleven chapters, the direct entries and the checked examples.

## Context

Use `launcher/docs/book/contract.md`, `launcher/docs/book/ste.md` and
the launcher glossary. The draft spans book-k273 through book-k278.
The last leaf records the inventory checks and the differences between
the specifications and what the current commands show.

## Done when

- Read all eleven chapters. Apply the prose contract to the text,
  headings, lists, tables, captions and alternative text within the
  copy-edit charter. Keep exact literals, normative force and anchors.
- Check the terms for the owner, caller, configuration script, settings,
  worker, harness and result. Keep the distinction between a hook that
  reaches a harness and one that takes effect. In chapters 10–11 keep
  the local build, private candidate and tagged release distinct.
- Check the direct entries in chapter 6 and the transitions between
  tasks. Preserve the limits of the trials, the separate pre-push
  rehearsal and the chapter 3 version line.
- Run the whole book checks and check links. Report the wider prose
  scan separately. Update the document brief and hand the book to art
  under the editorial family rule.

## Notes

The art and proof entries are in the node brief. The release, final
installation switch and owner reads are separate from this edit.

### What the copy-edit changed

Seven helpers copy-edited the chapters, and this session read each
report. It checked a sample of each report's claims against the diff
and the source. The claims held, with three corrections here. A new
chapter 9 explanation now uses the glossary words for skill resolution.
A chapter 11 table cell now opens with a sentence. Three departure
markers from the conversion moved out of their paragraphs.

The helpers explained terms at their first use on each page, named
the actors and split paragraphs with two ideas. They made one name
serve one part, such as "Ravel CLI", and qualified "selection",
"prompt", "context" and "result". They kept the difference between a
hook that reaches a harness and one that takes effect. Chapters 10 and
11 keep the local build, the private candidate and the tagged release
apart. The separate manual upgrade rehearsal, the trial limits and the
chapter 3 version line keep their words.

This session then searched the whole book. It made "the Ravel CLI"
replace a bare "the CLI" in chapters 6 and 10. Two dates now use the
form `2026-12-19`, which the other dated passages use. Chapters 7
and 8 now spell "adviser" in prose, as the other chapters do.

Two headings changed, and no page linked to either old anchor:

- Chapter 7: "The configuration module defines the interface" became
  "The configuration script defines the interface".
- Chapter 8: "Check the selection and find the program" became "Check
  the route and find the program".

### Final validation

In `launcher`, these checks passed on the final text. The SHA-256
digests of the 84 files in `docs/book/src` and its figures agreed
before and after the run.

- `docs:ste` and `docs:breaks` in strict form on all eleven chapters.
- The session checker: no hard finding in the chapters.
- `docs:examples`: 27 complete examples passed, and 91 labelled
  fragments did not run.
- `docs:excerpts`: 24 excerpts matched.
- `docs:figures`: 21 figures matched their sources.
- The chapter 3 version check and `docs:book:build`.
- 1,175 local links and assets in the 11 rendered chapters resolved.
  A control with one broken anchor failed, as it should.

### The wider prose scan

The wider `docs:ste` run reports four findings outside the chapters.
They are "previewing" and "upgrading" in `launcher/README.md`, and
"counting" and "starting" in `launcher/CONTEXT.md`. They predate the
book changes and fall outside the published chapters, so this leaf
left them unchanged. The node brief no longer carries that entry.

### Handed on

The draft correction run starts at `book-k280`. It holds every teaching,
normative and layout defect that the helpers reported. The node brief
holds the new art and proof entries.

## Decisions (running log)

Land the session checker's conversion first as its own commit. It
found 26 hard findings, which is below the limit for a whole
conversion. Reword real verb alternation. Mark a departure where two
words carry different meanings. "Launch" names the creation of the
managed process, "start" names another process or step, and "fixed"
is an adjective for a route, bound or order.

Copy-edit the book in this leaf with seven bounded helpers of the same
model, one for each group of chapters. They share one checklist from
the contract, `ste.md` and the glossary. Each helper reports the
findings outside the charter and does not fix them. This session then
checks terms and headings across the whole book and runs every check.

Send the defects that draft owns back as one correction run, draft,
copy-edit, art and proof. The run replaces the ordinary cut of art.
It is the first correction run of draft against the book.

Keep the four findings in `README.md` and `CONTEXT.md` unchanged and
report them apart, as the node brief asked. Land the conversion of the
node brief as its own change before the brief's new entries.
