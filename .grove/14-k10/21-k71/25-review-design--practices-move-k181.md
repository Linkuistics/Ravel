# practices-move-k181

**Reviews:** practices-move-k176

## Goal

Read the design of `practices-move-k176` adversarially, and report findings.
The design moves Grove's general working rules to four new general skills in
the engineering folder. A wrong split, a lost load or a broken pin changes
what binds a session. It can also fail the conformance check after
`looper-changes-k101` applies the design.

## Context

The artifact is the commit that names `practices-move-k176`. Read these files
of that commit against their parent:

- `docs/adr/skills-are-layered-by-subject.md`, with its new layer, its new
  rows of the split table and its new considered options.
- `.grove/14-k10/21-k71/_looper-review.md`, the sections "Engineering: 10 rows
  and one new row" and "Engineering text that no row pins".
- The notes that the design added to `.grove/14-k10/22-k72/_design-review.md`
  and `.grove/14-k10/25-requirements--skill-renames-k178.md`.

The contract that the design must meet:

- The goal and the done criteria of `practices-move-k176`, of the node brief
  `_looper-review.md` and of the root brief `.grove/_BRIEF.md`.
- The running log of `practices-move-k176`. It holds the owner's choice, the
  names, the owner's restatement and the evidence of the bounded check.
- The running log of `looper-decisions-k100`, question 8 and the follow-ups on
  names. Question 10 holds the approved sentence on `machine-environment`.

The current text that the design splits:

- `skills/looper/plugins/looper/skills/grove/references/execute.md`, with the
  register of `SKILL.md` and the craft-skill list of `references/grove.md`.
- The manifests `skills/looper/plugins/looper/conformance/rules.tsv` and
  `skills/engineering/plugins/engineering/conformance/rules.tsv`.
- `looper/crates/grove/tests/plugin_fallback.rs` and
  `skills/scripts/conformance.sh`.

## Done when

- The review reports findings, each against the contract above, with its
  evidence and its weight against the acceptance threshold of the
  integration.
- It cuts an integration only when a finding is worth acting on.

## Notes

The producer has these specific doubts. Test each one, and look for defects
beyond them.

1. **Reach.** Eight rows take a moved trigger at the receiving skill. Does
   each kind that reaches a rule today still reach it through the new loads?
   Weigh the four rows that load at `references/execute.md` on a repo-wide
   claim, and `check-the-rescued-clause`, whose trigger is deleting prose.
2. **The layer test.** After the split, does each general part name no Grove
   task, kind, file or command? Weigh the example of `.grove/`, the example of
   `grove-old` and `grove-llm`, and the pointer "the section above". Weigh
   the general part of visible delegated work most. It holds the control of
   the terminal, the multiplexer connection and the completion authority. Is each
   a general practice, or Grove's or Ravel's machinery?
3. **Every session's load.** The common skill loads `maintaining-a-taskfile`
   in every session. The record also says that no moved rule becomes
   always-on. Do the two statements agree? Does the judgement on the
   regression screen still hold?
4. **The citation of `machine-environment`.** Both of its entries leave the
   registry of `plugin_fallback.rs`, and one new row pins its binding
   sentence. Does the rule of
   `looper/docs/adr/a-skill-states-what-binds-without-its-dependencies.md`
   still hold for the general skill? Does `plugin-prerequisite` stay true?
5. **The seams.** Are four skills the right count and height? The measurement
   rules pointed to "the section above" of the claim rules. Can a session use
   either skill without the other?
6. **The placement evidence.** The check of SWEBOK, ISO/IEC/IEEE 12207 and
   Essence read secondary sources and one preview. Does that evidence support
   the placement as the record states it? Does the record state each limit?
7. **The set of decision records.** Is the edited record still coherent with
   `docs/adr/project-data-has-one-naming-grammar.md`,
   `docs/adr/the-product-components-are-peers.md` and
   `looper/docs/adr/corpus-rules-have-one-owner.md`? The communication parts of
   the record wait for `looper-changes-k101`.
8. **The check.** The map counts 10 moving rows and one new row. The runner
   must read the engineering folder's general skills, and the run of core
   supplies three folders. Is each count and each change to the runner
   complete? `model-led-development` repeats one pinned phrase. Is the note
   in the design folder's brief enough to keep a run green?
