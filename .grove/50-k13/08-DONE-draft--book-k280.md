# book-k280

## Goal

Repair the teaching, normative and layout defects that copy-edit
`book-k279` found in the Ravel book and could not repair. This leaf starts
the first correction run of draft against the book.

## Context

`book-k279` copy-edited all eleven chapters. Its charter keeps it from
adding teaching, from changing a normative sentence and from changing
layout above the paragraph. It sends those defects here. The run is
draft, copy-edit, art and proof, in that order. No stage lies between
draft and copy-edit, so the run omits none.

The line numbers are from the commit of `book-k279`, and they are
approximate. Find each place by its words. Copy-edit helpers reported
these defects. Check each one against the text and the source before
you change the text. A defect that does not hold needs no change.

Use `launcher/docs/book/contract.md`, `launcher/docs/book/ste.md`,
`launcher/CONTEXT.md` and the specifications that the node brief names.
Chapter structure needs the owner's agreement, as the contract states.

## Done when

- Each normative sentence below states its actor, condition and force
  exactly, and traces to its rule.
- Each term and relationship below has teaching where the reader first
  needs it, or the text no longer needs it.
- This leaf repairs each layout defect below, or it records why the
  current layout stands. Inbound links follow any changed anchor.
- The book decides one rule for "selection" as the name of a stage.
  The glossary and the chapters agree with it.
- The whole-book checks pass. The notes of `book-k279` list them.
- The existing `copy-edit` leaf `book-k281` stands next. Cut nothing.

## Notes

### Normative sentences

- Chapter 2, about line 96: "If both personal scripts exist, default
  discovery refuses." Ravel refuses, with `config_conflict`.
- Chapter 5, about line 1657: "Without that record the field is absent,
  even if supervision never started." The meaning seems to be "also
  when".
- Chapter 5, about line 1924: "A signal consumed before the final
  outcome decision" names no actor.
- Chapter 6, about lines 1477 and 1988: two rules use the passive.
  They are "If a signal is ignored or blocked when Ravel starts" and
  "A relative path in `skills` is normalised".
- Chapter 6, about line 1235: "round the total to the next whole second"
  is an imperative, but it seems to describe the adapter.
- Chapter 7, about line 719: "every owner helper" is not taught.
- Chapter 9, about lines 425 and 1046: "The runner does not settle the
  run in 8 seconds". The contract does not permit unexplained
  "settlement".

### Missing teaching

- Chapter 1, about line 582: the system-context figure has no caption.
  The other figures in the chapter have one.
- Chapter 3: "all old readers finish" (233), "the holder rules of
  chapter 9" (623), "A plain command such as Pi" against a command
  route (184), and "An upgrade alone can report the latest version"
  (248).
- Chapter 4: the hook trials give no harness version or date except
  Mini 2.5.1 (2163–2180). "Neither planned paid model family" names no
  family (1996). "the directory of the event" (2113). "Check the plugin
  policy" does not say whose policy (1958).
- Chapter 5: "An empty list proves nothing" can mean two lists (729).
  "grant diagnostics" (1623). The header "Which process starts it"
  covers two kinds of process (1141).
- Chapter 6:
  - "private session plugin" (686, 1290, 1350).
  - "adapted decisions" (1619, 1800).
  - "The skill cache can persist" (2007).
  - No meaning for `skill_delivery_unavailable` (2506), and a minimal
    meaning for `skill_invalid` (2502).
  - "Its helper works with the tree" (3114) and "Grove policy files
    for imports" (3115).
  - "Trust only trees whose authors can choose a command for your
    account" (1880).
- Chapter 7: no section teaches the Launcher component (249). The text
  does not say why an empty argument list needs `ravel.array()` (96).
- Chapter 9: "the runner reports unresolved ownership" (271).
- Chapter 10: "Mini" (839), whose permission and approval (345, 850),
  "from before the repair" (786) and "the grammar tools" (342).
- Chapter 11: "packs" (152), the absent-tag case (577), which process
  supervises (725), and "The two promotion rows" refers to a table
  about 150 lines earlier (1168).

### Layout

- Chapter 3, about lines 285–301: the section "Check the book version"
  holds two paragraphs on other subjects, the installed keg and the
  platform evidence.
- Chapter 5, about line 506: the heading "Give the agent the owner's
  skill directories" names the Rhai mechanism. The section mostly
  teaches Lua skills. Chapter 6 links to its anchor three times.
- Chapter 6, about lines 667 and 708: two blockquotes labelled
  "Fragment." seem to have no block after them.
- Chapter 11, about line 785: "Recognise a retired configuration
  script" is an H3 under "Promote a versioned release", but it has no
  relation to promotion.
- Chapter 11, about lines 627–632: a manual procedure is in running
  prose.
- Chapters 4 and 5: copy-edit split steps that had two actions. Check
  that each changed list still reads as one procedure.

### Terms across the book

- "Selection" alone is ambiguous in the glossary. Chapters 1, 3, 5, 7,
  8 and 9 use "during selection" as the name of a stage, as the
  diagnostics do, and two headings use it. Decide one rule.
- Chapter 4 calls the example program "the fake adviser". Chapter 6
  now says "deciding model", the glossary term. Say once that the
  fake adviser takes the place of the deciding model.

## Decisions (running log)

Keep “selection” alone for the stage in which the configuration
script chooses what to run or refuses the request. This keeps the
cancellation headings consistent with the diagnostics. Name each
value separately. Use “route” for Lua, “Rhai selection” for the map
and “skill selection” for the skills. Keep literal fields unchanged.

Split the whole read between the parent and three helpers. The
parent checks chapters 1–3 and 6 and the cross-chapter terminology.
The helpers check chapters 4–5, 7–9 and 10–11 against the sources.
The existing copy-edit, art and proof leaves cover the rest of the run.

The session checker found one earlier hard finding in the glossary.
Give the project namespace numbers their own sentence in a preparatory
change. The two uses of “start” and “launch” there refer to different
actions.

Keep both chapter 6 fragments and give each a block. I ran the check
of the fake reviewer from chapter 5 in a private directory. The
inspection report names the fallback refusal. The preview puts the
prompt marker after the separator in argument six. Neither command
used a real harness.

Keep the eleven chapters and the reference headings. Put the keg and
platform guidance with the installation checks. Move the retired
script section out of promotion. Keep the manual upgrade check
between smoke and push. The release task still runs straight through.
The example procedures in chapters 4 and 5 now put setup before the
commands and the status check before the next command.

State the rules that depend on the call site. The worker needs the
array mark for an empty argument list inside a Lua host request.
A command route already gives that field its type. After a request
to stop a harness run, the host waits up to eight seconds for the
reader thread's report. That limit does not promise a reap.

In chapter 6, give both statuses for `skill_delivery_unavailable`.
The skill discovery specification lists 3. The OpenCode adapter uses
3 for a path that it cannot request literally. The executable lookup
in `skills/native.rs` also uses that code with status 5. Keep the
specification and program unchanged.

Describe the checks on paths
in the settings. Ravel rejects bad components instead of cleaning
the paths. The direct adapters round only fractional seconds up.

Clear the five specific questions from copy-edit in the node brief.
The settings in chapter 5 exclude installed sources. The installation
check in chapter 11 refuses any entry at either retired path.

Use the
dates and versions of the recorded hook trials in chapter 4. The
OpenRouter record supports no claim about a live trial. In chapter 8,
two early failures precede the common return path. Give each stage
its own code span in chapter 6. Keep the art and proof work in place.

## Coverage and limits

- Compared the CLI definitions, eight help screens, statuses, streams,
  notices and environment rules with chapter 6. The public commands
  and options have entries. The two extra environment names for the
  main and worker test fixtures apply only to test builds.
- Checked the configuration and skill specifications against the
  settings, engines, adapters and chapters 3–6. The reference separates
  routes, decisions, grants, source paths, hooks and bounds.
  The internal OpenCode `invalid_stream` gives a failed decision.
  It adds no status to an explicit harness call.
- Checked results, cancellation, deadlines, cleanup, exit failures
  and terminal recovery against session execution and result/job
  completion. Chapters 5 and 7–9 cover the failure paths and the
  ten component obligations. The private runner serves the CLI.
  It has no supported interface for reuse.
- Compared the public launcher tasks with chapter 10. All 87 names
  appear there. Checked the order of the cut, checks, promotion and
  recovery in chapter 11 against the release tasks and scripts.

I found no further omission in these inventories. The earlier
differences that `book-k278` records still apply. The hook trials
establish behaviour only for the versions, dates and routes shown.
I used local records and fake programs. I ran no live model trial,
upgrade, publication or platform campaign.

Native x86-64 Linux remains unqualified. The project built it and
checked it with Rust 1.85.0, but ran it only under emulation. The
private package cannot establish the contents of a future release.
The GitHub and Pages views of this draft remain unchecked. The first
book went to Pages with 1.1.0.

Coverage cannot establish whether a
new developer can use the book. The owner checkpoints remain open.

## Final validation

- In `launcher`, strict `docs:ste` and `docs:breaks` passed on the
  eleven chapters. The session checker found no hard violation.
  The wider `docs:ste` scan still flags “previewing” and “upgrading”
  in `launcher/README.md`, outside the book.
- `docs:examples` passed all 27 complete examples and skipped 91
  fragments. I compared both new chapter 6 blocks with the actual
  inspection and preview of the chapter 5 fake reviewer.
- `docs:excerpts` matched 24 excerpts. `docs:figures` matched 21
  figures to their sources. Art still owns the content changes.
- The chapter 3 version check and `docs:book:build` passed.
  All 1,435 local references in the eleven HTML chapters resolved,
  including 1,056 links to HTML anchors. The check rejected a
  missing anchor and a missing SVG in a control.

The SHA-256 lists agreed before and after the checks. The 433 files
cover `docs/book` (including all 84 files under `src`), `docs/specs`,
`scripts` and `crates`, except Python bytecode caches. They include
the Cargo manifest and lock file, Taskfile, glossary, README, skill
trial record, upgrade record and `target/debug/ravel`. The separate
lists for the rendered book and the private reviewer fixture also
agreed across the link and output checks.
