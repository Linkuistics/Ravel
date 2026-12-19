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

## Read 1

The owner stands in for a 16-year-old software engineer who knows the
shell, Git, JSON, Rust and basic operating system concepts. The book
assumes no prior knowledge of Ravel or Lua. This read can establish
what the owner could do. A new reader's experience remains unknown.

### Reading tasks

Start at [chapter 1](../../launcher/docs/book/src/01-what-ravel-is-for.md)
in the local book. Use chapters 1 to 6 to write a Lua configuration
script for a fake agent, run a session and explain a refusal and a
cancellation. For a separate lookup, go straight to
[Exit statuses](../../launcher/docs/book/src/06-reference.md#exit-statuses)
without reading the text above it. Explain what to check if
`start-session` gives status 127 and the selected script exists.
These are the proposed entries. Only the reader can report the route taken.

### Mechanical checks

The checks used `launcher/` at the proof revision `ea1d63fefb3c`.

- `mise exec -- task docs:book` built and served the book on loopback
  port 8775. Headless Chromium 159.0.8154.6 decoded the 18 inline
  figures in chapters 1 to 6 at a 1,100-pixel viewport. All had
  positive dimensions. Each full-size link served the corresponding
  source SVG. The 18 uses share 13 files.
- `mise exec -- task docs:examples` on those six chapter files built
  the checkout's launcher and passed all 20 complete examples. The
  checker skipped 57 fragments and reported no page errors. The
  examples terminal used that build and a temporary home. The build
  still reported `2.0.0` before the release version change.
- SHA-256 checks before and after matched for the book sources,
  contract, build configuration, mdBook, example checker and extractor,
  launcher sources and manifests, lockfile and tool pins. The six
  generated pages, SVGs, scripts and styles also matched across the
  browser check.

After the restart on 20 December, the launcher and book still matched
the proof revision. A fresh build served the same six chapters. Chromium
159.0.8154.6 displayed each figure inline and at zoom, and each full-size
link returned the source SVG. The direct link opened at “Exit statuses”.
The same 20 complete examples passed. The input checksums matched before
and after the run. The generated files and launcher binary also stayed
unchanged during the browser check.

For the next read, serve the book again and verify the figures. Give
the reader a fresh temporary home outside any project. Put the matching
checkout's `launcher/target/debug` first on `PATH` after the build.
The installed Ravel 2.0.0 lacked the Lua changes.

### Model readers

No model acted as a reader in this checkpoint.

### Owner's response

> I have to restart the computer to do an OS update

The owner paused for the update and gave no verdict on the book.

### Task performance

The owner has not yet reported a reading location, a route or a task
result. Coverage remains unknown. No comprehension problem was reported.

## Decisions (running log)

**Publish the functional work first.** On 1 January 2027 the owner wrote

> I would like to put all the work required to improve the documentation into another grove session, because I want to publish all the functional work from this session to use in other groves

The release can use the proofed book. Both reader checkpoints and
the corrections they uncover move out of the path to publication.
Neither read has a result. The release still needs working launch
instructions, tested migration and recovery steps and the checks on
the package and the book.

**Move both reads to a separate grove.** Asked for permission to open
one public Ravel issue and remove both reader tasks from this grove,
the owner replied “yes”. [Issue 39](https://github.com/Linkuistics/Ravel/issues/39)
takes both reads, the corrections they uncover and the other documentation
findings from the editorial stages. The owner gave no separate restatement.
