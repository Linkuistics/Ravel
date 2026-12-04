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
