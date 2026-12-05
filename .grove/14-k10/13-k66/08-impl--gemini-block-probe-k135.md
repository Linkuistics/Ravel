# gemini-block-probe-k135

## Goal

Add the probe of the blocks to the Gemini CLI trial task, and test it against
a fake Gemini CLI. The real run stays with `gemini-cli-trial-k33`.

## Context

- `block-trials-k133` split this work off by harness. It added the probe to
  the Claude Code trial, and `codex-block-trial-k134` adds it to the Codex
  trial. Their changes show the shape of the probe skill and of its checks.
- The section "Actual harness trials" of
  `launcher/docs/specs/skill-discovery.md` states the probe. On Gemini CLI,
  the question runs in the interactive mode. The probe also blocks the end of
  a correction that calls a tool, and the trial observes that Ravel ignores
  that block.
- Gemini CLI 0.71.1 offers `ask_user` only in the interactive mode, never in
  `-p` or ACP. Today the trial runs the headless mode and the ACP mode only.
  The interactive mode needs a terminal, so the trial needs a driver with a
  pseudo-terminal. Ravel already ends the command line with
  `--prompt-interactive=PROMPT`.
- The design named an open point for this trial: does `AfterAgent` fire on
  Gemini CLI? The trial already checks it.

## Done when

- The Gemini CLI trial task holds the probe of the blocks, and its test
  against a fake Gemini CLI passes in the launcher's `check`.
- The context of `gemini-cli-trial-k33` names the probe, so that its real
  run records each observation of the probe.

## Notes

- This leaf spends no subscription usage. It runs no real Gemini CLI.
