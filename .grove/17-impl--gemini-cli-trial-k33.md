# gemini-cli-trial-k33

## Goal

Run the real trial set on Gemini CLI through the adapter that
`gemini-cli-adapter-k27` built. Record the result apart from the simulated
tests.

## Context

- The opt-in Taskfile task and the adapter of `gemini-cli-adapter-k27`, with
  its running log.
- The trial reports of `claude-code-adapter-k25` and `codex-adapter-k26` show
  the expected shape of a report.
- The reworked spec `launcher/docs/specs/skill-discovery.md`, for the documented gaps.
- The probe of the blocks, which `gemini-block-probe-k135` added as the
  fourth launch, `blocks`. It runs the interactive mode through the driver
  `launcher/scripts/gemini-cli-trial-terminal.py`, on a pseudo-terminal. Its
  five checks are `question-no-dialog`, `question-asked-again`,
  `reply-held-then-ends`, `block-from-transcript` and `texts-of-turn`. The
  section "Actual harness trials" of the spec states the probe.
- Record each observation of the probe in the running log, beside the checks.
  The run directory `runs/blocks` keeps the screen in `terminal.txt`, each
  answered dialog in `dialogs.jsonl` and the chat record in
  `transcript.jsonl`. Three open points need a real reading. Does
  `AfterAgent` fire? Does the correction that calls a tool report
  `stop_hook_active` `false`? Does each dialog show the footer `Enter to
  select`, and no other screen show it? The driver ends a turn after a quiet
  terminal of 120 seconds when the probe shows no end. `driver.jsonl` then
  records `idle`.

## Done when

- The owner installed Gemini CLI and signed in.
- The opt-in Taskfile task ran the trial set on the real Gemini CLI in a
  sandbox home with the owner's sign-in.
- The running log records the version, the result and each failure. The
  report stays separate from the simulated tests.
- This session repairs each failure in the adapter. Otherwise the spec and the
  preview name it as a gap, with its explicit alternative or actionable refusal.

## Notes

- Gemini CLI is installed, but nobody is signed in to it. The machine
  bootstrap installs the Homebrew formula `gemini-cli`, and
  `launcher/mise.toml` pins the copy that the tasks call. First, ask the
  owner to sign in. If the answer is pending, keep this leaf live.
- Do not mark the trial done before it ran. Fake-seam results are not evidence
  of a real trial.
- This leaf sits after the work that does not use its result. The book and the
  release use the result, so they follow it.
