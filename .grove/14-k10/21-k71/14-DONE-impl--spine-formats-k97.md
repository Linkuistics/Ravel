# spine-formats-k97

## Goal

Clean up the format part of the skill `grove`. Follow the cleanup protocol in
the corpus-review brief.

## Context

- The files that this leaf covers:
  - `TASK-FORMAT.md`, `BRIEF-FORMAT.md` and `CONTEXT-FORMAT.md`
  - `ADR-FORMAT.md` and `SPEC-FORMAT.md`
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
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Notes

- The design of `core-rules-move` moves `ADR-FORMAT.md`, `SPEC-FORMAT.md` and
  `CONTEXT-FORMAT.md` to the process folder. `TASK-FORMAT.md` and
  `BRIEF-FORMAT.md` stay, and they take lower-case names. Mark in the record
  what moves. `docs/adr/skills-are-layered-by-subject.md` and
  `docs/adr/project-data-has-one-naming-grammar.md` state the design.
- Several rules of the moving formats hold a Grove operation too. The section
  "The rule move, row by row" of the node brief names each split and the Grove
  owner of the part that stays. Mark both parts in the record.
- The review of the loop part, commit `7b93c0ff`, gives observations for this
  cleanup under "spine-formats-k97". They cover "On the horizon", a session at
  the cap, the scope of `TASK-FORMAT.md` and `CONTEXT-FORMAT.md`, and the
  pointers to a "Retire" heading. Assess each one in this cleanup.
  `spine-loop-k167` did not repair them.
- The review of the growth part, commit `0d3d4e39`, gives observations for
  this cleanup under "spine-formats-k97". They cover "On the horizon" against
  the rule for a precise leaf, and file paths in a brief's pointers. They
  also cover a session at the cap, the claim of two independent corpora and
  "grilling" in `SPEC-FORMAT.md`. The fresh reader also marked the fog and ticket metaphor,
  which `BRIEF-FORMAT.md` cites by name. Assess each one in this cleanup.
  `spine-growth-k169` did not repair them.

## Decisions (running log)

**The five files held the converted text.** On 2026-12-09 each file held the
text of `spine-formats-conversion-k114`, and the checker reported no hard
finding in them. This leaf converts no file.

**The observations of `7b93c0ff` and `0d3d4e39` are assessed.** Each is a
reading of the snapshot text, so none needs a proposal. The record lists each
one, so the review can challenge it.

- **"On the horizon".** The template's middle clause stated the fog-or-ticket
  test backwards. Its own first and last clauses and `decompose.md` agree that
  a horizon note holds a question that cannot yet be stated precisely. The
  template now says so.
- **The session at the cap.** "Stop" is the stop of the series. The text now
  says that the session finishes its own step, as `decompose.md` says.
- **File paths in a brief.** The upstream rule concerns code that moves. The
  ban now names paths of code files and line numbers. A pointer to a record,
  a spec or the glossary stays.
- **Two independent corpora.** The tree records two separate survey kinds.
  The text now leaves the corpora to the owner's policy.
- **The scope of `TASK-FORMAT.md` and `CONTEXT-FORMAT.md`.** The opening of
  `TASK-FORMAT.md` now names the programs' part and the conventions apart.
  The glossary's test is now domain against general programming, as its own
  examples show.
- **The "Retire" pointers.** Both now point to `references/retire.md`,
  "Closing a node: the four steps".
- **"grilling" in `SPEC-FORMAT.md`.** It is now "the full interview", as in
  the growth cleanup.
- **The fog and ticket metaphor.** The name stays, because a row pins
  "fog-or-ticket". `BRIEF-FORMAT.md` now explains fog and a ticket beside its
  template.

**One dead reference went.** The pointer "see flat-lazy-review" named no
document. That name occurs only in Grove's code comments.

**The edits that are not substantive.** Each file now opens with what it
covers, and it explains the Grove names that it uses first. Coined names gave
way to explicit words, by lesson L132.

The record's table "Names that changed" lists each pair. Two passages of design history went. Each cited
constraint now carries its name. `leaf-decompose` was checked against its
`--help`, and the seam explanation now matches `references/grove.md`.

**No proposal.** `proposals.md` gains the section "The format part of
`grove`", which states that this cleanup adds none, and why.

**No pinned phrase is lost.** A scan took every quoted literal from the
repository's code, scripts and data before the first edit. It found 84 that
occur in the five files. After the edits it reported none lost. A control
removed two pinned phrases from a copy, and the scan reported both.

**The checks before the root check.** The looper folder's `task check`
passed: the ShellCheck lint, the conformance run and its 163 controls. The
Rust tests `composition_guidance`, `session_kind_guidance` and
`plugin_fallback` passed. The prose checker reports no hard finding in the
five files, the record or `proposals.md`.

**The root check passed.** The root `task check` exited 0, with no failed
test. The digest of each changed file before the run matched the file after
it. This entry and the next are the only later edits.

**The review is cut.** `leaf-insert` placed `spine-formats-k170`, kind
`review-impl`, on the next sibling entry, ahead of `spine-documents-k98` and
the sitting. Its body gives the original, the cleaned-up text, the record, the
proposals section and eight doubts, and no conclusion of this leaf. This
session carries no provider evidence, so the review gets no `**Creator:**`
line.
