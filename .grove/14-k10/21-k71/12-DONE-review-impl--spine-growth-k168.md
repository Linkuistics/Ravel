# spine-growth-k168

**Reviews:** spine-growth-k96

## Goal

Challenge the cleanup of the growth part of `grove`, Grove's common skill.
These files tell every session how to grow the task tree, retire its work and
commit it. A lost rule here can corrupt the tree of every grove.

## Context

- **The original text.** The snapshot commit `d6f362ff`, under
  `looper/plugins/grove/skills/grove/`. Compare these files:
  - `references/decompose.md`
  - `references/retire.md`
  - `references/commit.md`
- **The cleaned-up text.** The same files under
  `skills/looper/plugins/looper/skills/grove/`, in the commit of
  `spine-growth-k96`. Commit `f8ca3a1d` moved the files without a change. Then
  `spine-growth-conversion-k113` converted them by the writing rules, before
  the cleanup.
- **The contract.** The record of intended semantics,
  `skills/looper/docs/semantics/grove.md`, its part "The growth of the tree".
- **The proposals.** `skills/looper/docs/semantics/proposals.md`, its section
  "The growth part of `grove`".
- **The design of the rule move.** `docs/adr/skills-are-layered-by-subject.md`
  and the section "The rule move, row by row" of the node brief,
  `_looper-review.md`.
- **The pins.** The folder's manifest
  `skills/looper/plugins/looper/conformance/rules.tsv`, and the tests of
  `looper/crates`.
- **Sources for the settled readings.** `looper/docs/specs/pass-series.md` and
  `looper/docs/grove-provider-evidence.md`.
- **The observations of the loop review.** Commit `7b93c0ff`, under
  "spine-growth-k96", gives four observations about these files.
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
2. **Do the new explanations state Grove correctly?** Each file now opens
   with plain explanations of Grove's names. Check each against the rest of
   the skill and against `looper/CONTEXT.md`. Look for an explanation that
   adds a fact, narrows a name or contradicts another file.
3. **Do the renamed concepts keep their meaning?** The record's table "Names
   that changed" lists each pair. Judge whether each new name says the same
   thing, and whether another file still uses the old name.
4. **Do the four settled readings hold?** The record names them, in
   "Readings that the cleanup settled". The first two concern the first
   pass of a series and a prune after a filed issue. The other two concern
   the scope of retirement in `commit.md` and the list of kinds. Judge whether the sources support each
   reading, or whether the owner must decide it.
5. **Does the record state the original?** Look for a rule of these files
   that the record leaves out or misstates. Check the boundary of the rule
   move against the node brief's map.
6. **Does the proposal hold?** Check that it gives the original text, the
   proposed text, the reason and the axis. Challenge its recommendation, its
   cost and its alternative.
7. **Is a change unflagged?** A substantive change that the cleanup made
   without a proposal joins the proposals, for the owner.
8. **Did a pin break?** Check each phrase that `rules.tsv` or a Rust test
   pins in these three files.

For axis 1, give a fresh subagent only two things, as the cleanup protocol in
`_corpus-review.md` states. They are the cleaned-up skill directory and the
shared instructions of the clarity reviewer. Compare the explanation of the
subagent with the record.

The subagent reads the whole skill directory. Two later cleanups own other
files: `spine-formats-k97` and `spine-documents-k98`. Report a finding about
those files under its own heading, so that the later cleanups can use it.

The sitting `looper-decisions-k100` decides the proposals after every review
of this folder.
