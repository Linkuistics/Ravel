# project-tools-k153

**Reviews:** project-tools-k91

## Goal

Challenge the cleanup of `simplify-project` and `using-codebase-memory`.
`simplify-project` makes an agent simplify a mature repository and keep each
behaviour that a consumer relies on. `using-codebase-memory` makes an agent
query a graph of a codebase through `codebase-memory-mcp`, and detect the
silent failures that make a well-formed answer wrong. A lost rule in the
first can let an agent delete what a consumer still uses. A lost rule in the
second can let an agent report a truncated or empty answer as the whole
truth.

## Context

- **The original text.** The snapshot commit `9d1911bf`, under
  `packs/engineering/plugins/engineering/craft/`. Compare
  `simplify-project/SKILL.md`, `using-codebase-memory/SKILL.md` and
  `using-codebase-memory/references/reading-the-graph.md`.
- **The cleaned-up text.** The same files under
  `skills/engineering/plugins/engineering/craft/`. Three commits of
  `project-tools-k91` convert one file each, and the leaf's last commit holds
  the other edits. Compare each conversion commit with the text before it
  too.
- **The contract.** The records of intended semantics,
  `skills/engineering/docs/semantics/simplify-project.md` and
  `skills/engineering/docs/semantics/using-codebase-memory.md`.
- **The proposals.** `skills/engineering/docs/semantics/proposals.md`, the
  sections "simplify-project" and "using-codebase-memory".
- **Other documents that name the skills.** The design skill
  `decomposition-design` and the specs in `skills/design/docs/specs/`. The
  spec `decomposition-existing-system.md` links an anchor of
  `simplify-project/SKILL.md`.
- **The provenance.** `skills/engineering/plugins/engineering/PROVENANCE.md`
  and the pack's `README.md`.
- **The method.** The running log of `project-tools-k91`, and the cleanup
  protocol in `_corpus-review.md`. Question 9 of `review-method-k29` defines
  a substantive change. Lesson L132 of
  `launcher/docs/documentation-lessons.md` holds the owner's rule on explicit
  words.
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

No skill of this leaf is screened. The review judges the text alone.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of each skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **A changed rule in the conversion.** Many sentences were split, and some
   lists were rebuilt from prose. Look for a rule whose scope, force or
   condition moved. Look hardest at these passages of `simplify-project`:
   - the four groups of surfaces in the ledger,
   - the paragraph on external consumers, the contract owner and **Defer**,
   - the default places for documentation,
   - the typical candidates to delete,
   - the conditions of completion.
2. **One verb for each action.** The conversion uses "delete" where the
   original said "delete" or "remove", and "check" where it said "verify" or
   "re-check". Look for a place where the old verb meant something else.
3. **The new openings and statements.** Each skill now opens with what it
   makes the agent do. `simplify-project` now states the contract, a
   consumer, the preservation ledger, a surface, a canonical owner and a
   stable anchor. Check that each statement neither narrows nor widens the
   original rule.
4. **The renamed concepts.** The cleanup replaced "maintained present",
   "disposition", "exit criterion", "VCS", "the narrative", "the fixture" and
   other words. Check that each new word names the same thing everywhere.
5. **The explanations in `using-codebase-memory`.** The text now explains a
   knowledge graph, MCP, a harness, Cypher, BM25, vector search and degree.
   It says that the counts of the reference file come from one measured
   codebase. Check each statement against the original.
6. **Three reworded passages.** "Two additions fix this"
   replaced "Two lines fix it". "In version 0.8.1" replaced "currently". The
   opening of `using-codebase-memory` lists the cases of use. Judge each one.
7. **The records.** Look for a rule that a record misstates, omits or adds.
   Each record states the rules of the snapshot.
8. **The proposals.** Judge each one, its evidence and its recommendation.
   Look for a change in the cleaned-up text that should be a proposal and is
   not.
9. **References and provenance.** Check the links and anchors inside the
   skills, and each document outside them that names a heading or a phrase.
   Check the provenance statements of the records.

## Decisions (running log)
