# spine-documents-k98

## Goal

Clean up the document part of the skill `grove`. Follow the cleanup protocol
in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `DOCUMENT-CONTRACT-FORMAT.md` and `FIGURE-FORMAT.md`
  - `references/house-style.md`, `references/documentation-toolchain.md` and
    `references/grove.md`
  - `references/review.md` and `references/integrate-review.md`
- The original text is at the snapshot commit `d6f362ff`, under
  `looper/plugins/grove/skills/grove/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `d6f362ff` with the cleaned-up
  text, against the record of intended semantics.
- No skill of this leaf is screened. Its review judges the text alone.

## Done when

- The conversion leaves `spine-loop-conversion-k112` to `spine-documents-conversion-k115`
  converted `grove` whole. This leaf starts from that text, and it
  converts no file. After its edits, the checker passes, or a marked
  departure accepts each finding.
- The record of intended semantics covers each skill or part that this leaf
  covers.
- The edits that are not substantive are made, and each substantive change is
  a proposal in the folder's `proposals.md`.
- The record of `grove` is complete.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- The design of `core-rules-move` moves `FIGURE-FORMAT.md`,
  `DOCUMENT-CONTRACT-FORMAT.md`, `references/house-style.md` and
  `references/documentation-toolchain.md` to the communication folder. It
  moves the table of record locations in `references/grove.md` to the process
  folder. Mark in the record what moves.
  `docs/adr/skills-are-layered-by-subject.md` states the design.
- In `references/grove.md`, the rule on durable artifacts stays, without the
  record locations. The entries for `technical-communication`,
  `codebase-design` and `decision-records` leave the list of cited craft
  skills with their rules.
- `DOCUMENT-CONTRACT-FORMAT.md` holds two Grove operations: where a contract
  is declared, and the cut of a reader checkpoint. They stay in
  `references/decompose.md`. The section "The rule move, row by row" of the
  node brief names each split. Mark both parts in the record.
- The review of the loop part, commit `7b93c0ff`, gives observations for this
  cleanup under "spine-documents-k98". They cover the inventory of artifacts,
  the status of `references/documentation-toolchain.md`, and three marks of
  clarity. Assess each one in this cleanup. `spine-loop-k167` did not repair
  them.
- The review of the growth part, commit `0d3d4e39`, gives observations for
  this cleanup under "spine-documents-k98". They cover the inventory of
  records in `references/grove.md`, the precedence paragraph of
  `DOCUMENT-CONTRACT-FORMAT.md` and the unexplained C4 views in
  `FIGURE-FORMAT.md`. Assess each one in this cleanup. `spine-growth-k169`
  did not repair them.
- The review of the format part, commit `76cd55e1`, gives observations for
  this cleanup under "Observations for spine-documents-k98". They add the
  timing of a reader checkpoint "after proof" and the defaults for an absent
  structure brief and a first format. They also add the SVG of an inline
  diagram and the "reflexive list of three" in `references/house-style.md`.
  Assess each one in this cleanup. `spine-formats-k171` did not repair them.

## Decisions (running log)

**The seven files held the converted text.** On 2026-12-09 four files matched
the snapshot `d6f362ff`, and three held the text of
`spine-documents-conversion-k115`. The checker reported no hard finding in
them. This leaf converts no file.

**The observations of `7b93c0ff`, `0d3d4e39` and `76cd55e1` are
assessed.** They raise ten distinct points. Nine are readings of the snapshot text, which a file of the skill,
the design `looper/docs/specs/documentation-guidance.md` or its decision
records support. The record lists each one, so the review can challenge it.

- **The four artifacts.** The inventory of `references/grove.md` now covers
  what a grove learns and decides, beside the work that it delivers.
- **The VS Code item.** The design places PR-25's instruction beside the
  viewer facts. The rule that binds is in the reader checkpoint's procedure.
  The item is now a recipe that follows from the facts, and the opening names
  the recipes.
- **The precedence walk.** The rule stays. A labelled example follows it, with
  each outcome taken from "Beneath Google's guide".
- **C4 and "below it".** The text now explains the four levels. Evidence X-03
  puts the other views below C4.
- **The three textual forms.** Evidence AR-06 says that the prose carries
  every fact. The text now says so, and it names the text alternative and the
  textual form where one exists.
- **"After proof".** The record `a-reader-checkpoint-is-a-requirements-leaf`
  says that the checkpoint leaf is cut with the document's leaves and placed
  after `proof`. The text now says both.
- **An absent structure brief.** `draft` requires the reader, the section plan
  and the emphasis, and the design makes the other fields optional. The
  promise of a default now covers the parts and fields that the table lists.
- **An inline diagram.** The record `a-rendered-figure-ships-with-its-source`
  names Mermaid as tool-rendered, and it lists the page's own bytes. The text
  now states those categories.
- **"Reflexive list of three".** The text now explains the difference from a
  list whose items each add a fact.
- **A first format.** The default "the set's existing format" gives a first
  set nothing to apply. A repair chooses a new default, so it is a proposal.

**The defects that the conversion left are settled.** The design history in
`references/grove.md` went, and its rule stays. "Ubiquitous Language",
"bounded context", "grain test", "AFK", "slices vertical" and "seams at the
right height" now have plain words or explanations. "Edits what was asked for"
names the requirements and the human. The class name "noise raised for want of
context" stays, because records in other folders use it, and it gains a plain
explanation.

**The edits that are not substantive.** Each file explains its Grove names at
first use, and `references/grove.md` gains a title and an opening. Coined names
gave way to explicit words, by lesson L132. The record's table "Names that
changed" lists each pair. The provenance comment of `references/house-style.md`
now says "adapted".

**One proposal.** `proposals.md` gains the section "The document part of
`grove`", with the proposal for the default format of a first set.

**The record of `grove` is complete.** The part "The documents" is written. The
opening table now names the seven files of this part. The sources now say that
each pinned phrase still matches, as the format integration found, and they
name the one-line fragments of `skills/scripts/conformance.test.sh`.

**No pin is lost.** A scan took every quoted literal from the repository's
code, scripts and data before the first edit. It found 101 in the seven files.
After the edits it reported none lost. Its control, a copy with one pinned
phrase changed, reported that phrase.

Each fragment that the conformance test
drops by line is still on one line. A control that split one fragment across
two lines came back dirty. Each file keeps every file name in code font that it
named before, so no loaded path changed.

**The folder's checks pass.** The looper folder's `task check` exited 0: the
conformance run and its 163 controls. The Rust test `plugin_fallback` passed.
The prose checker reports no hard finding in the seven files, the record or
`proposals.md`.

**The root check passed.** The root `task check` exited 0, and no test result
reports a failure. A digest of each of the nine changed files, taken while the
run began, matched each file after it. The first attempt at the digest failed,
because the shell did not split the file list. No edit outside `.grove/` came
after the run.

**The review is cut.** `leaf-insert` placed the review of this cleanup, kind
`review-impl`, on the next sibling entry, ahead of `looper-kinds-k99` and the
sitting. Its body gives the original, the cleaned-up text, the record, the
proposal and nine doubts, and no conclusion of this leaf. This session carries
no provider evidence, so the review gets no `**Creator:**` line.
