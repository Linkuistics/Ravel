# codex-trial-k52

## Goal

Run the real trial of Ravel's Codex adapter. `codex-adapter-k26` built the
adapter and proved it at the command-line seam with a fake Codex. This leaf
writes the opt-in Taskfile task and runs it on the real Codex, in a sandbox
home, with the owner's sign-in.

## Context

- The spec `launcher/docs/specs/skill-discovery.md`, sections "Codex",
  "Hooks on each harness", "`ravel skills hook`" and "Actual harness trials".
- The task file of `codex-adapter-k26`. Its running log states what the
  adapter does and which facts of Codex 0.172.0 it checked against the
  source and against `hooks/list`.
- The trial of Claude Code: `launcher/scripts/claude-code-trial.sh`, its fake
  test `claude-code-trial.test.sh`, and the running log of
  `claude-code-trial-k51`. Reuse their shape and the shared sandbox file.
- The existing task `harness:smoke:codex` and `launcher/scripts/harness-smoke.sh`.
  They show how a sandbox `CODEX_HOME` links the owner's `auth.json`.
- The combined survey `launcher/docs/research/harness-delivery.md`, section
  `codex-adapter`, on sign-in for a sandbox home.

## Done when

- An opt-in Taskfile task runs the trial set on the real Codex in a sandbox
  home with the owner's sign-in. Its report stays separate from the simulated
  tests. A test of the task's script against a fake Codex runs in
  `task check`, as the Claude Code trial's test does.
- The trial proves the trust hash of the pinned Codex. Codex runs a hook of
  the adapter only when it trusts the hash, so a hook that runs proves it.
- This session ran that task. The running log records the Codex version, the
  result and each failure.
- The trial observes that a native hook runs `ravel skills hook` and that its
  context reaches the model.
- The trial records the native sources of `session-start` that Codex reports.
  `clear` reaches `session-start`, and a native `fork` gives `resume`.
- The trial observes that the agent follows an applied skill after a
  compaction and in a delegate. It includes a delegate with a configured
  role, which receives the delegate preamble through Ravel's own
  `SubagentStart` hook.
- The agent reads an available skill file and a supporting resource outside
  the working directory.

## Notes

- If the real trial cannot run, record the blocker and keep this leaf live.
  Fake-seam results are not evidence of a real trial.
- Re-check each flag against the installed Codex version. The pinned version
  is in `launcher/mise.toml`.
- Codex runs a hook command through the owner's `$SHELL -lc`. A login profile
  that writes to standard output would corrupt the hook output. The trial's
  sandbox sets its own `SHELL` and says which one.
- A real run spends subscription usage, so no default task runs it. The
  request `hooks/list` of `codex app-server` reports the hash and the trust
  status of each hook without a model call. The adapter leaf used it in a
  scratch probe, and the trial can use it too.
