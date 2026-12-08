# looper-kinds-k174

**Reviews:** looper-kinds-k99

## Goal

Challenge the cleanup of five of Grove's core skills: `configure-grove`,
`grove-finish`, `grove-planning`, `grove-review-planning` and
`grove-integrate-review-planning`. `configure-grove` guides an agent that sets
up or changes the owner's launch policy. `grove-finish` ends a grove: it
proposes the teardown, waits for the human, deletes the task tree and ends
with the right command. `grove-planning` turns a design into a task tree, and
the two family skills point the review and integration sessions of a plan to
their shared procedures. A lost or changed rule here changes how a grove ends,
how its tree grows or which model a session gets.

## Context

- **The original text.** The snapshot commit `d6f362ff`, under
  `looper/plugins/grove/skills/`. Compare these files:
  - `configure-grove/SKILL.md`, `configure-grove/references/policy.md` and
    `configure-grove/references/model-selection.md`
  - `grove-finish/SKILL.md`
  - `grove-planning/SKILL.md`, `grove-review-planning/SKILL.md` and
    `grove-integrate-review-planning/SKILL.md`
- **The cleaned-up text.** The same files under
  `skills/looper/plugins/looper/skills/`, in the commit of
  `looper-kinds-k99`. Commit `f8ca3a1d` moved the files without a change. The
  seven commits before the leaf's commit each convert one file by the writing
  rules.
- **The contract.** The records of intended semantics, one for each skill, in
  `skills/looper/docs/semantics/`: `configure-grove.md`, `grove-finish.md`,
  `grove-planning.md`, `grove-review-planning.md` and
  `grove-integrate-review-planning.md`.
- **The proposals.** `skills/looper/docs/semantics/proposals.md`, its section
  "The kind skills and `configure-grove`".
- **The pins.** The folder's manifest
  `skills/looper/plugins/looper/conformance/rules.tsv`, and the Rust tests
  `looper/crates/grove/tests/plugin_fallback.rs`,
  `looper/crates/grove/tests/retire_guidance.rs`,
  `looper/crates/grove-llm/tests/composition_guidance.rs` and
  `looper/crates/grove-loop/tests/prompt.rs`.
- **The kind skills of other folders, for the wording of the family skills.**
  `skills/engineering/plugins/engineering/skills/grove-review-impl/SKILL.md`
  and `grove-integrate-review-impl/SKILL.md`, with their records in
  `skills/engineering/docs/semantics/`.
- **The launcher's contract, for `configure-grove`.** `launcher/CHANGELOG.md`
  at v2.0.0, `launcher/docs/specs/rhai-configuration.md`,
  `launcher/docs/specs/lua-configuration.md` and
  `launcher/docs/specs/skill-discovery.md`.
- **The common skill that the readings cite.** `references/decompose.md`,
  `references/execute.md`, `references/driver.md` and `references/retire.md`
  of `skills/looper/plugins/looper/skills/grove/`.
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of each skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts.

1. **Did a rule, an exception or a threshold change?** Compare each file of
   the original with its cleaned-up form, sentence by sentence. Look for a
   rule that is weaker, stronger or gone. Look also for a changed condition or
   scope, and for a new instruction that the agent would act on. Weigh the
   ending table and the resume procedure of `grove-finish`, and the order of
   the steps of the bounded outcome in `grove-planning`.
2. **Do the settled readings hold?** Each record has a section "Readings that
   the cleanup settled". Judge whether the cited sources support each one.
   Otherwise the owner must decide it. Weigh three with care. `grove-planning`
   lost a sentence about "methodological force" and the loop's Execute step,
   and "generatively" became "from a design". `grove-finish` lost the pointer
   "(user-owned-worktrees)". `configure-grove` had four links repaired to
   targets under `looper/`.
3. **Do the new explanations state their subjects correctly?** The cleanup
   added an opening to each file, and it explained Grove's names. Each
   record lists them under "Names that changed". Check each explanation
   against the common skill and the other folders' kind skills. Look for an
   explanation that adds a fact, narrows a name or contradicts another file.
   Check the new opening of `grove-finish` in particular. It says that the
   driver launches the session only when no other work is left.
4. **Do the renamed concepts keep their meaning?** Each record's table "Names
   that changed" lists each pair. Judge whether each new name says the same
   thing. Look also for a file of the folder that still uses the old name.
5. **Does each record state its original?** Look for a rule of these files
   that a record leaves out or misstates. `configure-grove` is long, and its
   record summarises `references/policy.md` and
   `references/model-selection.md`. Check that each prohibition of those
   files is in the record's list.
6. **Is a change unflagged?** The cleanup adds three proposals. They are
   plain descriptions for the four kind skills and a correction about
   `ravel::run_harness`. The third is the rewrite of `configure-grove` for
   the next launcher release. A substantive change that it made without a proposal
   joins the proposals, for the owner. Judge also the facts of the two
   `configure-grove` proposals against the launcher's changelog and specs.
7. **Did a pin break?** Check each phrase that `rules.tsv` pins in
   `grove-finish` and `grove-planning`. Check the phrases that the four Rust
   tests read, with their case and their markup. Check that `grove-finish`
   still cites no craft skill, that `configure-grove/SKILL.md` still holds the
   token `ravel:review`, and that no file writes another `<word>:<word>`
   token. Check that each file still names, in code font, every file that it
   named before. Those names build the loaded path of each kind.
8. **Do the provenance comment and the licence hold?** `grove-planning`
   adapts `mattpocock/skills` under the MIT licence. Check its comment and
   `LICENSES/mattpocock-skills.LICENSE` in the `grove` skill.

For axis 1, give a fresh subagent only two things for each skill, as the
cleanup protocol in `_corpus-review.md` states. They are the cleaned-up skill
directory and the shared instructions of the clarity reviewer. Compare the
explanation of the subagent with the record. The two family skills are short,
so one subagent can read both, each as its own skill.

The sitting `looper-decisions-k100` decides the proposals after every review
of this folder.
