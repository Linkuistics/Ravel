# spine-formats-k170

**Reviews:** spine-formats-k97

## Goal

Challenge the cleanup of the format part of `grove`, Grove's common skill.
These files state the shape of a leaf, a node and its brief, the glossary, a
decision record and a spec. Grove's programs and tests read some of these
shapes, and every session writes them. A lost or changed rule here changes
what every grove writes.

## Context

- **The original text.** The snapshot commit `d6f362ff`, under
  `looper/plugins/grove/skills/grove/`. Compare these files:
  - `TASK-FORMAT.md`, `BRIEF-FORMAT.md` and `CONTEXT-FORMAT.md`
  - `ADR-FORMAT.md` and `SPEC-FORMAT.md`
- **The cleaned-up text.** The same files under
  `skills/looper/plugins/looper/skills/grove/`, in the commit of
  `spine-formats-k97`. Commit `f8ca3a1d` moved the files without a change. Then
  `spine-formats-conversion-k114` converted them by the writing rules, before
  the cleanup.
- **The contract.** The record of intended semantics,
  `skills/looper/docs/semantics/grove.md`, its part "The formats".
- **The proposals.** `skills/looper/docs/semantics/proposals.md`, its section
  "The format part of `grove`".
- **The design of the rule move.** `docs/adr/skills-are-layered-by-subject.md`,
  `docs/adr/project-data-has-one-naming-grammar.md` and the section "The rule
  move, row by row" of the node brief, `_looper-review.md`.
- **The pins.** The folder's manifest
  `skills/looper/plugins/looper/conformance/rules.tsv`, and the tests of
  `looper/crates` and `looper/testing/support.rs`.
- **Files that the settled readings cite.** `references/decompose.md`,
  `references/retire.md` and `references/grove.md` of the same skill, and the
  help of `grove-llm leaf-decompose`.
- **The observations of the earlier reviews.** Commits `7b93c0ff` and
  `0d3d4e39`, each under "spine-formats-k97".
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of the skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **Did a rule, an exception or a threshold change?** Compare each file of
   the original with its cleaned-up form, sentence by sentence. Look for a
   rule that is weaker, stronger or gone. Look also for a changed example,
   condition or scope, and for a new instruction that the agent would act on.
2. **Do the settled readings hold?** The record names eight, in "Readings
   that the cleanup settled". Each changed the text of a file. Judge whether
   the cited sources support each reading. Otherwise the owner must decide
   it. Weigh two readings with care: the glossary's test of a domain term,
   and the ban on paths in a brief. Each changes the scope of a rule's words.
3. **Do the new explanations state Grove correctly?** Each file now opens
   with what it covers, and it explains the names that it uses first. Check
   each explanation against the rest of the skill, `looper/CONTEXT.md` and
   the programs' help. Look for an explanation that adds a fact, narrows a
   name or contradicts another file.
4. **Do the renamed concepts keep their meaning?** The record's table "Names
   that changed" lists each pair. Judge whether each new name says the same
   thing, and whether another file still uses the old name.
5. **Was each removal safe?** The cleanup removed two passages of design
   history and one pointer to a name with no document. Judge whether any of
   them carried a rule or a reason that the agent acts on.
6. **Does the record state the original?** Look for a rule of these files
   that the record leaves out or misstates. Check the boundary of the rule
   move against the node brief's map and the two decision records.
7. **Is a change unflagged?** The cleanup adds no proposal. A substantive
   change that it made without a proposal joins the proposals, for the owner.
8. **Did a pin break?** Check each phrase that `rules.tsv` or a test pins in
   these five files, with its case and its markup. Check that the kind table
   under "The kinds" keeps its heading and its four columns.

For axis 1, give a fresh subagent only two things, as the cleanup protocol in
`_corpus-review.md` states. They are the cleaned-up skill directory and the
shared instructions of the clarity reviewer. Compare the explanation of the
subagent with the record.

The subagent reads the whole skill directory. The later cleanup
`spine-documents-k98` owns the files of the documents part. Report a finding
about those files under its own heading, so that the later cleanup can use
it.

The sitting `looper-decisions-k100` decides the proposals after every review
of this folder.
