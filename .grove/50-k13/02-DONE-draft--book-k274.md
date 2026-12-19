# book-k274

## Goal

Teach the reader to recognise, write and test a Lua route from the
opening review example through chapter 4.

## Context

Use the checked Lua example in chapter 3 as the first runnable session.
Chapters 1 and 2 introduce a review example in Rhai. Chapter 4 still
assumes a Rhai function, imports and legacy configuration throughout.
Use the Lua and shared evaluation specs, the current launcher, shipped
scripts and `launcher/docs/book/examples.md`.

## Done when

- Chapters 1–2 introduce Lua, explain the review route, result authority
  and subscription limits, and lead directly to chapter 3. Check all
  references to the first session.
- Chapter 4 teaches Lua through a working configuration, a refusal and
  fake programs. Cover file discovery and project trust, modules, context,
  host operations, grants, bounds, command arguments and model decisions.
  Give a practical transition from Rhai with its 2.x limits.
- Preserve the reader's tasks and working links when replacing Rhai
  sections. Run the book checks and update the art handoff.

## Notes

The next slice owns the skill and adapter examples and real service
choices in chapter 4. Coordinate the example paths and settings with
those sections. This is part of the same draft stage.

The local build passed with 25 complete examples, 22 source excerpts
and 21 figure comparisons. The checker skipped 78 labelled fragments.
All 11 chapters passed the strict prose and break checks, and the
release version line passed. All 800 local anchor references in the
built chapters resolved. The book sources, launcher crate sources,
manifests, check scripts and debug executable in the digest comparison
were unchanged through the run.

Private runs reproduced the review notice and joined argument, the
nearest trusted script and the refusal above a trusted root. The
model menu returned the same fallback after an invalid answer and
with zero budget. The notice distinguished them. These checks used
no live model and did not measure charges or reader comprehension.

## Decisions (running log)

Keep the review prompt and its two outcomes in chapters 1 and 2. Use
a Lua command route with a prompt marker for the fake. Chapter 3 keeps
the first runnable session, with the kind `demo`. Chapter 4 tests a
review route in a separate workspace. Keep the real-agent recipes
together for book-k275 and label the Rhai examples as transition cases.

Make the fake adviser exercise the adapter without an account. Check
both the result and the decision outcome in the JSON notice. A result
of `full` alone also passes when the adviser fails to start. Use
`home/.config/ravel/settings.json` with skill schema 2 in each Lua
example. Keep the three Rhai transition recipes on their own settings.
