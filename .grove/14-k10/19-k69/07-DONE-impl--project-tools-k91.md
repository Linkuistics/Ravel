# project-tools-k91

## Goal

Clean up `simplify-project` and `using-codebase-memory`. Follow the cleanup
protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `craft/simplify-project/`
  - `craft/using-codebase-memory/`
- The original text is at the snapshot commit `9d1911bf`, under
  `packs/engineering/plugins/engineering/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `9d1911bf` with the cleaned-up
  text, against the record of intended semantics.
- No skill of this leaf is screened. Its review judges the text alone.

## Done when

- Each file that this leaf covers is converted whole, as its own change,
  before any other edit. The checker passes, or a marked departure accepts
  each finding.
- The record of intended semantics covers each skill or part that this leaf
  covers.
- The edits that are not substantive are made, and each substantive change is
  a proposal in the folder's `proposals.md`.
- The folder's checks and the root `check` pass.
- As the last act of the work, the review is cut with `leaf-insert` on the
  next sibling entry.

## Decisions (running log)

**The three files are the snapshot text.** On 6 December 2026, each file
was byte for byte the file at `9d1911bf`. The move from `packs/` to `skills/`
changed no byte of them.

**Each file converts whole in this session.** `simplify-project/SKILL.md`
had 39 hard findings, `using-codebase-memory/SKILL.md` had 12 and
`references/reading-the-graph.md` had 14. Each file has fewer than 1,200
prose words, so no part needs a `pending` region.

**No manifest row pins either skill.** The folder's conformance manifest has
no row for these skills, and no check of the folder reads them. So no
conformance row changes.

**Two names stay for other documents.** The design spec
`decomposition-existing-system.md` links the anchor
`#map-ownership-and-reachability`, so that heading stays. The design skill
`decomposition-design` and its specs name the "preservation ledger" of
`simplify-project`, so that name stays too.

**Each file converted as its own commit.** This leaf converted
`simplify-project/SKILL.md`, then `using-codebase-memory/SKILL.md`, then
`references/reading-the-graph.md`. The checker passed on each file after its
commit. The checker is the copy in `skills/writing/`, run through the mise
environment of `skills/`.

**The conversion settles one pronoun.** The original said "Ask them when
their answer would change a removal's disposition". The sentence before it
names the requester and an authorised contract owner. The conversion reads
"them" as the contract owner, because the requester may lack the authority.

**One verb for each action.** The conversion of `simplify-project` uses
"delete" where the original mixed "delete" and "remove". Both files use
"check" where the original said "verify" or "re-check".

**The installed release is newer than the notes.** On 6 December 2026, the
installed `codebase-memory-mcp` was 0.10.6. The skill states the behaviour of
0.8.1, and this session's tool list shows a fifteenth tool,
`check_index_coverage`. A check of each rule against 0.10.6 is new work, not
a cleanup. So it is a proposal, and the record names it as an open point.

**The cleanup edits keep every rule.** They come after the three conversion
commits, in the leaf's own commit.

- Each skill gains an opening that says what it makes the agent do, and when
  it applies.
- `simplify-project` states the contract, a consumer, the preservation
  ledger, a surface, a canonical owner and a stable anchor. Its example row
  has a label.
- In `simplify-project`, "maintained present", "disposition", "exit
  criterion", "VCS" and "the narrative" became explicit words. The record's
  table "Names that changed" lists each pair.
- `using-codebase-memory` states a knowledge graph, MCP, a harness, a CLI,
  Cypher, BM25, vector search and degree. "The fixture" became "the measured
  codebase", and the reference file says where its counts come from.
- "Two lines fix it" now names the two additions, because the code block has
  ten lines. "Currently" now names the release, 0.8.1.
- The reference file loses its metaphors: "lied to", "the workhorse", "the
  silent-failure trap", "earns its place" and "fanning".
- The opening of `using-codebase-memory` first listed fewer cases than the
  description. The cleanup added the missing cases, so that the list does not
  read as complete when it is not.

**A control backs the search for old names.** The search for "VCS",
"disposition" and "maintained present" found 7 lines in the snapshot of
`simplify-project` and none in the cleaned-up text. The search for "fixture",
"workhorse" and "lied" found 6 lines in the snapshot of the reference file
and none now.

**Five proposals.** `skills/engineering/docs/semantics/proposals.md` holds
them, in the sections "simplify-project" and "using-codebase-memory":

1. The contract owner approves each change of the contract.
2. A plain description for `simplify-project`.
3. A plain description for `using-codebase-memory`. It keeps the four tool
   names.
4. A later session checks the behaviour notes against the installed release.
5. A loop always calls through the wrapper `cm`, so that both files agree.

Each proposed description sets each old phrase beside its replacement, by
lesson L135. Each proposed text passed the checker as prose.

**The README lists the two records.** Its table "Documents" gains a row for
each.

**The checks passed.** The folder's `task check` passed, with the doubt
check and both conformance runs. The root `check` passed on its first run,
with exit status 0. A digest of the 43 files under `skills/engineering/` was
the same before and after the root run.

**The review is cut.** `leaf-insert` placed `project-tools-k153`, kind
`review-impl`, on the next sibling entry, `engineering-decisions-k92`, before
the sitting. Its body gives the original, the cleaned-up text, the two
records, the proposals and nine doubts, and no conclusion of this leaf. The
session environment holds no `GROVE_PROVIDER_EVIDENCE`, and this session is
not a legacy dispatch, so the review has no `**Creator:**` line.
