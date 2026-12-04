# block-trials-k133

## Goal

Observe the blocks on the real harnesses. Add the probe of the blocks to the
trial tasks of Claude Code, Codex and Gemini CLI. Run the trials of Claude Code
and Codex with the owner's sign-in.

## Context

- The section "Actual harness trials" of
  `launcher/docs/specs/skill-discovery.md` states the probe. A probe skill
  blocks the first question and the first end of a turn. The trial records
  the `texts` of a turn with a text before a tool call.
- `hook-form-adapters-k81` implemented the event `question`, the blocks,
  `texts` and `afterBlock` in the three adapters. Tests at the command-line
  seam cover them with fake harnesses only.
- The trial scripts in `launcher/scripts/` run Claude Code in `-p` and Codex
  in `codex exec`. Neither mode offers the question tool. The question probe
  therefore needs the interactive mode of Claude Code and Plan mode of Codex.
- The design named three open points for the trials. Does `AfterAgent` fire
  on Gemini CLI? Does the Claude Code transcript hold every text at `Stop`?
  What does each terminal show after a denied question?

## Done when

- Each of the three trial tasks holds the probe of the blocks, and its test
  against a fake harness passes in the launcher's `check`.
- The reports of the Claude Code and Codex trials record each observation of
  the probe, outside the repository, and the evidence document summarises
  them.
- Each observation that contradicts the spec reaches the spec or a gap, or
  becomes new work.

## Notes

- A real trial spends subscription usage. Ask the owner before each run.
- The real Gemini CLI trial stays with `gemini-cli-trial-k33`, after the owner
  signs in to Gemini CLI.
