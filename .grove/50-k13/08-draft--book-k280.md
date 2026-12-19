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
