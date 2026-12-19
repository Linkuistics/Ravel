# book-owner-read-k284

## Goal

Run Read 1 of the book's contract with the owner. It covers Parts I
and II of the 2.1 book, chapters 1 to 6.

## Context

The contract, `launcher/docs/book/contract.md`, part 4, declares this
reader checkpoint. The proof `book-k283` established coherence and
delivery, not reader understanding. This read tests the reader outcome
of Parts I and II for the 2.1 revision.

The reader is the owner, as a labelled stand-in for the intended
reader. The read opens at chapter 1 in the locally built book
(`task docs:book` in `launcher/`). Figures must load there first.

## Done when

- The owner writes a Lua configuration script for a fake agent and
  runs a session. The owner interprets a refusal and a cancellation.
- The owner uses one direct entry, such as an exit code or an error
  message, without the preceding text.
- The record keeps the owner's words, progress, reported locations and
  the places the owner did not reach.
- The report keeps the owner's results, task performance, mechanical
  checks and model-proxy results apart. No result stands in for
  another.
- An early comprehension failure stops the read. The stage that owns
  the correction fixes it. A correction run of draft is a second draft
  run against this book, so it needs the owner's decision first.
