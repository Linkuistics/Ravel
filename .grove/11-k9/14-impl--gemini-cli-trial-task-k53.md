# gemini-cli-trial-task-k53

## Goal

Write the opt-in Taskfile task that runs the trial set on the real Gemini CLI.
`gemini-cli-adapter-k27` built the adapter and proved it at the command-line
seam with a fake Gemini CLI. The root leaf `gemini-cli-trial-k33` runs this
task later, after the owner signs in.

## Context

- The spec `launcher/docs/specs/skill-discovery.md`, sections "Gemini CLI",
  "Hooks on each harness", "`ravel skills hook`" and "Actual harness trials".
- The task file of `gemini-cli-adapter-k27`. Its running log states what the
  adapter does and which facts of Gemini CLI 0.71.1 it checked against the
  installed bundle.
- The trials of Claude Code and Codex: `launcher/scripts/claude-code-trial.sh`,
  `launcher/scripts/codex-trial.sh`, their fake tests and the shared
  `launcher/scripts/harness-sandbox.sh`. Reuse their shape.
- The combined survey `launcher/docs/research/harness-delivery.md`, section
  `gemini-cli-adapter`, on sign-in for a sandbox home.

## Done when

- An opt-in Taskfile task can run the trial set on the real Gemini CLI in a
  sandbox home with the owner's sign-in. Its report stays separate from the
  simulated tests.
- A test of the task's script against a fake Gemini CLI runs in `task check`,
  as the trial tests of Claude Code and Codex do. It shows that the task runs
  the trial set.
- The trial set covers the questions that the spec leaves to the trial. They
  are the payload names of the adapter and whether `AfterAgent` fires. They
  are also the context file after a compaction and in a delegate, and the
  hooks of the Ravel extension in an untrusted folder.

## Notes

- `gemini-cli-adapter-k27` cut this leaf, because the adapter alone fills one
  session, as it did for Codex in `codex-adapter-k26`.
- Do not run the real trial here, and do not claim a real trial result. The
  root leaf `gemini-cli-trial-k33` runs it.
- A real run spends subscription usage, so no default task runs it.
