# book-k282

## Goal

Bring every figure of the Ravel book up to date with the chapters
after the draft correction and its copy-edit.

## Context

This leaf is the third step of the first correction run. The node
brief's `## Handed forward` list holds every figure defect that draft
and copy-edit found. Most concern the Lua worker, the combined release
and the words "Ravel CLI" and "launch". Copy-edit `book-k279` changed
the alternative text and the captions in the chapters. The figure
text must now agree with them.

## Done when

- This leaf closes each art entry of the node brief and clears it.
- The figures keep one visual vocabulary and one style across the book.
- `task docs:figures` passes, and the book builds.
- The existing `proof` leaf `book-k283` stands next. Cut nothing.

## Decisions (running log)

- The figures of chapters 1, 2 and 6 name the worker “configuration
  worker”, as their alternative text does. A figure of a Lua example
  adds “(Lua)”. The figures of chapters 3, 5, 7, 8 and 9 follow a Lua
  example and say “Lua worker”. `source-components` shows the Lua
  worker and the Rhai worker as alternatives.
- The figure text writes “Ravel CLI” in each place where a bare “CLI”
  named the program. This also covers the chapter 9 figures, which the
  handed entry did not list. Alternative text that art owns follows.
- `evaluation-harness` follows the chapter 4 menu with the fake
  adviser. A key line states where the skill-review example puts the
  recovery rule, the database guide and the hook. Chapter 6 keeps the
  shared figure, and its alternative text follows the new labels.
- `outcome-precedence` keeps its file name, so the links stay stable.
  Its text and the chapter 8 link text use “priority”. The order of
  the activity follows `run` and `settle` in `crates/ravel/src/run.rs`.
- `release-delivery` shows the manual upgrade check of the 2.1.0
  switch in its own partition, because the task does not run it. The
  chapter 11 role statement says so.
- Every embedded figure gets one caption form: an italic line
  `*Figure: …*` after the image, before the full-size link. Chapter 3
  drops its numbers, because no text refers to them.
- The figures keep their file names, so every link stays stable. Three
  link texts follow the new titles. Chapters 1 and 6 open the command
  route and routing notice. Chapter 8 opens the final-outcome activity.
- The release activity escapes `--book-only` and `--tap-only`. Typst
  drew each double hyphen as an en dash.

## Final validation

In `launcher`, these checks passed on the final text.

- `task docs:figures`: 21 figures matched their sources.
- Strict `docs:ste` and `docs:breaks` on all eleven chapters.
- `docs:excerpts`: 24 excerpts matched. No code block changed, so
  `docs:examples` did not run again.
- `docs:book:build` and the chapter 3 version check.

PNG exports of each changed SVG showed no overlap or clipping. No
browser showed the changed figures. The node brief hands that check
to proof.
