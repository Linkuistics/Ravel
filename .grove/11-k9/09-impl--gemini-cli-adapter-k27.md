# gemini-cli-adapter-k27

## Goal

Build Ravel's adapter for Gemini CLI. It delivers the selected skills natively
and applies their launch-time hooks, as the spec `skill-discovery` states.

## Context

- The reworked spec `launcher/docs/specs/skill-discovery.md`.
- The combined survey `launcher/docs/research/harness-delivery.md`, section on the
  adapter implementations.
- The adapters of `claude-code-adapter-k25` and `codex-adapter-k26` show the
  shared shape.

## Done when

- A Gemini CLI launch receives the applied and available skills natively,
  scoped to that launch. The user's home configuration is not changed.
- Hooks that a skill declares run on Gemini CLI, or the preview names the gap
  with its explicit alternative or actionable refusal.
- `GEMINI_CLI_HOME` names the session home, and its `.gemini` directory is the
  overlay of `~/.gemini`. A fake that reads
  `$GEMINI_CLI_HOME/.gemini/settings.json` finds the fixture settings.
- A session that applies the converted writing rules refuses as
  `skill_hook_unsupported`, and the remedy names Claude Code or Codex.
- The preview names the gaps of an agent without extension context, of
  hooks that the owner turned off and of `~/.agents`.
- A fake Gemini CLI at the command-line seam records the arguments, the
  environment, the input and the readable files. Tests show the delivery and
  the hooks through the launch boundary in an isolated home.
- An opt-in Taskfile task can run the trial set on the real Gemini CLI in a
  sandbox home with the owner's sign-in. Its report stays separate from the
  simulated tests. A test against the fake shows that the task runs the trial
  set.

## Notes

- Gemini CLI is not installed on the owner's machine. This leaf does not need
  it.
- The root leaf `gemini-cli-trial-k33` runs the real trial. Do not run it here,
  and do not claim a real trial result.
