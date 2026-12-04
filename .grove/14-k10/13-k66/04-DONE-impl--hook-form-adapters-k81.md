# hook-form-adapters-k81

## Goal

Implement the agreed change of the skill form in the launcher and its
adapters.

## Context

- The agreed design of `hook-form-k80`, after its review chain. The spec
  sections "Blocks", "The question event", "The texts of a turn" and "Hooks on
  each harness" of `launcher/docs/specs/skill-discovery.md` state it.
- The adapters for Claude Code, Codex and Gemini CLI. All three carry the
  event `question` and both blocks.
- The sources of each harness fact are in the "Hook form record" of
  `launcher/docs/skill-discovery-design-evidence.md`.

## Done when

- A skill can declare a hook on the new tool event, with the blocking outcome.
- `ravel skills hook` gives the reply hook `texts` and `afterBlock`, and it
  lets one block of `reply` act in each turn.
- Each supported harness route that can carry it does, and every other route
  refuses an applied skill with such a hook, with the remedy.
- Tests at the command-line seam cover each route, with the fake harnesses.
- The specs, the book and the migration notes describe the change.
- The root `check` passes.

## Decisions (running log)

**The book and the migration notes stay with their own leaves.** The book
teaches only the Rhai contract of Ravel 2.0.0. It holds no text on the skill
form or its hooks, and `book-k13` revises it for the whole Lua contract. No
Ravel release holds the skill form yet, so no installed user moves from an
earlier hook form. The changelog's Unreleased section holds no entry of the
Lua contract either, and `release-k14` writes its migration notes.

A lone entry for the event `question` would misstate what the release holds.
This leaf therefore adds the change to the context of `book-k13` and
`release-k14`, and the spec states the contract.

**The real trials of the blocks become their own leaf.** The spec has each
real trial observe the blocks, but the trial scripts hold no probe. They run
Claude Code in `-p` and Codex in `codex exec`, where neither harness offers
its question tool. That is new trial work outside this leaf's conditions, so
`block-trials-k133` now sits before `reply-checks`. The checks then build on
observed blocks.

**No adversarial review of this implementation.** The design had its review
chain, and this leaf implements the reviewed spec. Tests at the command-line
seam check each adapter, and the remaining risk is harness behaviour that only
`block-trials-k133` and `gemini-cli-trial-k33` can settle. The earlier adapter
leaves set the same precedent.

**The root `check` passes.** Its first run failed in two Rhai tests of a
deadline, which this change does not touch. One asserts that a control launch
returns within a short deadline. It failed on the first run after a rebuild
and passed on each later run. The second root run passed whole.
