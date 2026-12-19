# book-k283

## Goal

Proof the whole Ravel book after the first correction run.

## Context

This leaf ends the run that `book-k279` cut. The node brief's
`## Handed forward` list holds the proof entries. They include the
inventories, the direct entries, the links, the figure explanations
and several facts that copy-edit reworded and could not check.

## Done when

- This leaf closes each proof entry of the node brief and clears it.
- The whole-book checks pass. This leaf inspects the rendered book in
  each environment that it can reach.
- The report keeps mechanical checks, model readings and the owner's
  reads apart.
- Cut nothing in the ordinary case, as the editorial family states.

## Decisions (running log)

- The baseline on the text of `book-k282` passes strict `docs:ste`
  and `docs:breaks`, `docs:excerpts`, `docs:figures`, the build and the
  chapter 3 version check. `docs:examples` gives 27 passes and 91
  fragments. The session checker found two new hard findings. Art's
  longer alternative text for `source-components` made a paragraph of
  seven sentences in chapters 6 and 7. The two texts also disagreed
  about who decides the final outcome. One six-sentence text from the
  figure's labels now serves both chapters.
- The routing notice sentences say "provider, model and effort". The
  text notice in `run.rs` names no harness. The JSON notice adds
  `harness` and `adapter` only for a harness route, as chapter 6 states.
- The JSON notice is written after the supervision attempt and before
  the final cleanup (`run.rs`, after the supervision closure and
  before the channel close). Chapters 1, 5 and 6 now give both halves.
- The hook timeout is the timeout of the one native hook per event
  (`skills/native.rs`, `HOOK_SLACK_MS`). The grant report is the
  `configEnvironment` field of the JSON routing notice, its only
  report (`run.rs`). The `operationReports` rule is in the present
  tense, and the case without supervision is an example of it.
- Keep the 18 command lines that end in `|| exit "$?"`. The example
  check runs each block with `sh -c`, so a failed setup line stops the
  block. After the run steps in chapters 4 and 5, one paragraph tells
  the reader to omit that part in an interactive shell.
- "Ravel supports no use of its runner outside the Ravel CLI" replaces
  "Ravel supports no separate component" in chapters 1, 6, 7, 9
  and 10. The contract keeps its own words, because the owner agreed them.
- The `config_conflict` rule names the missing `--config` in chapter 3
  and in the column header of the chapter 6 entry table.
- `--confine` and `--runtime-read` are command-line errors of category
  `cli`, so chapters 2, 5 and 6 say Ravel "does not accept" them.
- Another foreground group: Ravel leaves it in the foreground and does
  not restore the terminal's saved modes (`keyed-launch/src/run.rs`,
  `reclaim`). Chapters 3 and 9 now say so.
- Chapter 11 explains the release lock before the steps. The fragment
  label names what the task omits: the manual upgrade check and the
  link preparation. The task runs preparation itself.
- Chapter 10 says what OpenRouter is. It says that the `SIGCHLD`
  repair sets the default action in Ravel's own process, while the
  managed process keeps the inherited ignore (`keyed-launch` `run.rs`).
- Write both component names in lower case, "the launcher" and "the
  looper", as the book writes every glossary term. `ste.md` records it.
- Proof the whole book with nine bounded helpers of the same model. Six
  helpers each proof one group of chapters, 1–3, 4, 5, 6, 7–9 and
  10–11, and edit only that group. Three helpers derive the five
  inventories from the source and only report. This session reads
  every report, checks a sample against the source, applies the
  inventory findings and checks the whole book across chapters.
- This session read each helper report and checked a sample of its
  claims against the source. The claims held: the `notices` script
  differs from chapter 1's script, and `release-install.sh` checks no
  release assets. The helpers made 50 changes. Most explain a
  term at its first use or replace a caption that only repeated its
  role sentence. Other changes concern wrong facts. These are Mini's
  agent name and the old keg at the 2.1.0 switch. They are also a
  caption that put every check before the first push, the tools for
  the font archive and one alt text.
- The `release-delivery` figure said that the install step checks
  three assets. The install script checks the keg, the installation
  record, the revision and the skill links. `release-evidence.sh`
  compares the public assets. Both steps of the figure now say so.
- Apply the inventory findings in chapters 5, 6 and 10. They name the
  parse condition of the withdrawn flags and the text-only lines
  without `--json`. They add the result channel to
  `skill_access_unavailable`, the job directories to `TMPDIR`, Ravel's
  block line, malformed `trustedProjectRoots`, the hook environment,
  Mini and the two root screen tasks. Four chapter 6 asides stated
  behaviour, so they are now plain paragraphs. The chapter 6 link for
  outcome priority goes to `#interpret-the-exit-status`.
- Cut the two owner reads of contract part 4 as `requirements` leaves,
  `book-owner-read-k284` and `book-owner-read-k285`. The contract cuts
  a declared reader checkpoint after the document's proof, and no
  earlier session cut them. They keep the book node open until the
  owner has read the book. This proof sent nothing back.
- Clear the node brief's handed-forward list. Every entry is closed.
  Defects outside the book's text go to a new "Outside the book"
  section, for the owner of each file.

## Report

### Mechanical checks

In `launcher`, on the final text:

- Strict `docs:ste` and `docs:breaks` on all eleven chapters.
- The session checker: no hard finding in the chapters or `ste.md`.
- `docs:examples`: 27 complete examples passed, and 91 fragments did
  not run. `docs:excerpts`: 24 excerpts matched. `docs:figures`: 21
  figures matched their sources.
- `docs:book:build` and the chapter 3 version check.
- 1,439 local references in the 11 built chapters resolved. A control
  with one wrong anchor failed on each of the 11 pages.
- A search for "harness, model and effort" across line breaks found
  nothing. Its control found "provider, model and effort" nine times.

### Rendered views

- The locally built book, in Chromium through Playwright at a
  1,100-pixel window: all 31 figure uses loaded at the 737-pixel
  column. This session looked at `source-components`,
  `session-code-path` and `release-delivery` at chapter width. They
  showed no overlap or clipping. The other changed figures were
  checked only for load and width. No other browser was available.
- GitHub's view and Pages: not reachable. The branch is not pushed, and
  `main` on GitHub holds the state of 2026-11-29. The rehearsal record
  `launcher/docs/package-upgrade.md` is absent there. The book names it
  as a path in code font, not as a link.
- The raw Markdown in the checkout: read by the helpers and this
  session.

### Model readings

Nine helpers of the same model read the chapters and derived the five
inventories from the source. No inventory item is missing from the
book. The book disagrees with the source nowhere in the inventories.
These are model readings, not reader understanding.

### Owner reads

None ran in this leaf. A clean proof establishes coherence and
delivery, not reader understanding. Read 1 and Read 2 of contract
part 4 test it, in `book-owner-read-k284` and `book-owner-read-k285`.
Whether a developer new to Ravel can use the book stays unknown.
