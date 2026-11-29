# hook-form-adapters-k81

## Goal

Implement the agreed change of the skill form in the launcher and its
adapters.

## Context

- The agreed design of `hook-form-k80`, after its review chain.
- The adapters for Claude Code and Codex.

## Done when

- A skill can declare a hook on the new tool event, with the blocking outcome.
- Each supported harness route that can carry it does, and every other route
  refuses an applied skill with such a hook, with the remedy.
- Tests at the command-line seam cover each route, with the fake harnesses.
- The specs, the book and the migration notes describe the change.
- The root `check` passes.
