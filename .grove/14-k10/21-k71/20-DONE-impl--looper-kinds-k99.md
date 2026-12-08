# looper-kinds-k99

## Goal

Clean up `configure-grove`, `grove-finish` and the three planning kinds.
Follow the cleanup protocol in the corpus-review brief.

## Context

- The files that this leaf covers:
  - `configure-grove/`, with its references
  - `grove-finish/`
  - `grove-planning/`, `grove-review-planning/` and
    `grove-integrate-review-planning/`
- The original text is at the snapshot commit `d6f362ff`, under
  `looper/plugins/grove/skills/`.
- The shared instructions of the clarity reviewer, from
  `clarity-reviewer-k62`.

## Comparisons

- The review compares the original text at `d6f362ff` with the cleaned-up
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

**The seven files matched the snapshot.** On 2026-12-09 each file matched its
text at `d6f362ff`, under `looper/plugins/grove/skills/`. Each had at least
one hard finding of the checker, so each converts whole, as its own change.
The repository's copy of the checker and the copy that this session's skill
directory holds differ in their code, and both gave the same counts.

**Pins before the first edit.** A scan took every quoted literal from the
code, script and data files of the repository, `.grove/` excepted. It listed
the literals that each of the seven files holds. The pins that bind these
files are these:

- `grove-finish`: "waits for explicit human confirmation before any
  teardown", "Record the teardown before sending the exit signal",
  "`grove-llm record-teardown`", "`harness-dispatch exit`" and "no signal"
  in the Rust tests. The manifest pins two bold sentences. The file cites no
  craft skill.
- `grove-planning` keeps these phrases:
  - "smallest independently useful working increments"
  - "order them by dependency"
  - "separate grove"
  - "cannot independently leave the product working"
  - the binding sentence "the search binds whether or not that skill is
    installed"
  - the manifest's phrase "When that bar is met and required work is settled,
    stop expanding the grove"
- The four kind skills keep the bare-name text, from "grove is the bare skill
  name" to "a missing kind skill", that `plugin_fallback.rs` reads.
- `configure-grove/SKILL.md` keeps the token `ravel:review`.

**`configure-grove` no longer matches the launcher in this repository.** The
skill describes Ravel 2.0.0 with Rhai alone, and it says that Ravel has no
command that inspects routing. The launcher's source now embeds Lua 5.5
through `mlua` and has `inspect-config` and `preview-session`, unreleased. It
also says that a Rhai selection "launches no process", but Rhai 2.0.0 has
`ravel::run_harness` within the budget `budgets.harnessRuns`. A correction
changes what an agent does, so it is a proposal.

**Seven files converted, each as its own change**, with `jj commit` and the
file as its fileset. The order was `grove-review-planning`,
`grove-integrate-review-planning`, `grove-planning`, `grove-finish`, then
`configure-grove`'s `references/model-selection.md`, `references/policy.md`
and `SKILL.md`. Both copies of the checker passed after each change.

- `policy.md` and `configure-grove/SKILL.md` had one finding each. Grove had
  converted the rest before the snapshot. The conversion split one paragraph
  and one sentence.
- `grove-finish` had 39 hard findings, `model-selection.md` 24 and
  `grove-planning` 13. Their conversion split sentences and paragraphs, made
  four runs into lists, and wrote British spelling. "Fix" gave way to
  "repair" and "check", "confirm" to "agree", and "start" to "first
  estimate", by `synonym-rotation`. "And/or" became "or both", and
  "green" became "leaves the checks passing".
- The scan of pins reported only single common words lost, such as
  "behavior" and "retain". No test reads them from these files. Every phrase
  that the list above names is still present.
- The looper folder's `task check` passed after the conversions, with its 163
  controls.

**The edits that are not substantive.** Each kind skill now opens with what
its session does, and it explains Grove's names before it uses them. The two
family skills take the wording that the engineering and requirements folders
gave their own family skills. "The shared spine" became "the common skill",
by the owner's word. Coined names gave way to explicit words, by lesson L132:
"sentinel", "HITL", "AFK", "externalise", "banks no confirmation", "rootless
tree", "seam" and "tree verbs". Each record's table "Names that changed"
lists each pair. `configure-grove` gained an opening in each file.

**Readings that the cleanup settled.** Each record lists them, so the review
can challenge them. Three matter most:

- `grove-planning` lost the sentence "the only kind with methodological force
  — the sole branch in the loop's Execute step". The common skill has no
  Execute step with branches today, so the sentence names nothing that the
  agent acts on. "Grows the tree generatively" became "grows the tree from a
  design".
- `grove-finish` lost the pointer "(user-owned-worktrees)". No record of that
  name exists in the repository.
- `configure-grove` had four links that climbed to Grove's old repository
  root. After the move they reached nothing. They now enter `looper/`, and
  each target and the anchor exist.

**Three proposals.** `proposals.md` gains the section "The kind skills and
`configure-grove`":

- Plain descriptions for the four kind skills, in the form that the sittings
  of the engineering, requirements and research folders approved.
- A correction now: a Rhai selection can launch a harness through
  `ravel::run_harness`, within a budget that is 0 by default.
- The rewrite of `configure-grove` for Lua and the inspection commands goes
  to the release work, because the installed Ravel 2.0.0 has neither.

**The records are written.** `docs/semantics/` gains one record for each of
the five skills. The design of `core-rules-move-k164` moves no text of them.

**Checks after the cleanup.** Both copies of the checker report no hard
finding in the seven files, the five records or `proposals.md`. The scan of
pins reports only common words lost, and the old opening "It is the shared
spine and holds everything". That phrase is in an evidence record of a past
dry run and in a fixture that the conformance test writes for itself. No
assertion reads it from these files.

The looper folder's `task check` passed
with its 163 controls. The Rust tests `plugin_fallback`, `retire_guidance`,
`composition_guidance` and `prompt` passed. `native_skill_delivery` needs
`GROVE_TEST_RAVEL`, which the root `check` supplies.

**The root check passed.** The root `task check` exited 0. The launcher ran
518 tests and the looper ran 922, and all passed, with `native_skill_delivery`
among them. A digest of each of the 13 changed files outside `.grove/`, taken
before the run began, matched each file after it. No edit outside `.grove/`
came after the run.

**The review is cut.** `leaf-insert` placed the review of this cleanup,
`looper-kinds-k174` of kind `review-impl`, on the next sibling entry, ahead of
the sitting `looper-decisions-k100`. Its body gives the original, the
cleaned-up text, the five records, the three proposals and eight doubts, and
no conclusion of this leaf. This session carries no provider evidence, so the
review gets no `**Creator:**` line. The node `looper-review-k71` still holds
live leaves, so no node closes.
