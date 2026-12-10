# design-crafts-k203

**Reviews:** design-crafts-k104

## Goal

Challenge the cleanup of three craft skills of the design folder.
`cli-tool-design` guides an agent that designs or audits a command-line tool
that other agents will run. `codebase-design` guides the design and review of
module interfaces, coupled code and test seams. `decision-records` states how
a project keeps its decision records. A lost rule here changes what a tool
offers its users, which findings a design review records, or which decision
records a project keeps.

## Context

- **The original text.** The snapshot commit `0a294100`, under
  `skills/design/plugins/design/craft/`. Compare these five files:
  `cli-tool-design/SKILL.md`,
  `cli-tool-design/references/auditing-and-refactoring.md`,
  `codebase-design/SKILL.md`, `codebase-design/references/design-examples.md`
  and `decision-records/SKILL.md`. Five commits of `design-crafts-k104`
  converted them first, one file each. Compare each conversion commit with
  the text before it too.
- **The cleaned-up text.** The same five files at the task commit of
  `design-crafts-k104`.
- **The contract.** The records of intended semantics in
  `skills/design/docs/semantics/`: `cli-tool-design.md`,
  `codebase-design.md` and `decision-records.md`.
- **The proposals.** `skills/design/docs/semantics/proposals.md`, the
  sections "cli-tool-design", "codebase-design" and "decision-records".
- **The skill that the merge proposal names.**
  `skills/process/plugins/process/craft/recording-decisions/`, its record
  `skills/process/docs/semantics/recording-decisions.md` and the process
  folder's conformance manifest. The record
  `docs/adr/skills-are-layered-by-subject.md` states the move.
- **The provenance.** `skills/design/plugins/design/PROVENANCE.md`, the
  licence file of `decision-records` and the design folder's `README.md`.
- **The method.** The running log of `design-crafts-k104`, and the cleanup
  protocol in `_corpus-review.md`. Question 9 of `review-method-k29` defines
  a substantive change. Lesson L132 of `launcher/docs/documentation-lessons.md`
  holds the owner's rule on explicit words.
- **The shared instructions of the clarity reviewer.**
  `skills/communication/docs/clarity-reviewer.md`. Give that file and one
  cleaned-up skill directory to a fresh subagent, and nothing else. Run one
  subagent for each of the three skills.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes for each skill: clear for a person,
  effective for the model and good for the purpose of the skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **The two roles of `cli-tool-design`.** The new opening says that "you"
   design the tool and that "an agent" is the program that later runs it.
   Check each use of "agent" and "you" in both files against that split.
   Look hardest at the audit reference, which the opening does not reach.
2. **Two statements made explicit.** The schema rule now says "patch and minor
   versions". The rule on a guideline that does not apply now says where to
   name the excuse. Decide whether either changes what the agent does.
3. **A reading of an ambiguous phrase.** Item 2 of `cli-tool-design` asked for
   a description "(when the tool does, when it doesn't, key caveats)". The
   text now reads it as when the tool applies and when it does not. Check that
   reading.
4. **The audit checklist against `SKILL.md`.** A proposal aligns the audit
   line on identifiers with item 10. Look for other lines of the audit
   checklist and the anti-patterns that disagree with the detailed rules.
5. **The new introductions in `codebase-design`.** The skill now introduces
   the three authors, Linkuistics, Grove and the source keys. The examples
   reference explains four terms of the glossary. Check each against the
   glossary and `PROVENANCE.md`, and check whether any adds a fact.
6. **One word for one act.** Both files of `codebase-design` now use "verify"
   where they used "check", "confirm" and "verify". In the example of a job
   that callers cancel, each caller now "asks" whether the job is active. Two markers accept a breach of
   the rule. Check that no change of word changed a meaning.
7. **The metaphors of `decision-records`.** "Tombstone" and "gate with a key"
   became explicit words, and "status framing is changelog machinery" became
   "a status line belongs to a changelog". Check that each rewrite keeps the
   rule.
8. **The merge proposal.** It lists the overlap of `decision-records` and the
   format of `recording-decisions`, and one conflict on the rejected
   alternative. Look for a conflict or a pinned phrase that it misses.
9. **The records.** Each record must state what its skill says, and no more.
10. **What the clarity reviewer finds.** Report where a person still stops,
    guesses or rereads in each of the three skills.
