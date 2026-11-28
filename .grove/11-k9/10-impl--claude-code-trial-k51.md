# claude-code-trial-k51

## Goal

Run the real trial of Ravel's Claude Code adapter. `claude-code-adapter-k25`
built the adapter and proved it at the command-line seam with a fake Claude
Code. This leaf writes the opt-in Taskfile task and runs it on the real
Claude Code, in a sandbox home, with the owner's sign-in.

## Context

- The spec `launcher/docs/specs/skill-discovery.md`, sections "Claude Code",
  "Hooks on each harness", "`ravel skills hook`" and "Actual harness trials".
- The task file of `claude-code-adapter-k25`, whose running log states what
  the adapter does and which facts of Claude Code 2.1.322 it checked.
- The existing task `harness:smoke:claude` and its script
  `launcher/scripts/harness-smoke.sh`. They show how a sandbox home links the
  owner's sign-in store, and how the script refuses an inherited value that
  can expose a real configuration.
- The combined survey `launcher/docs/research/harness-delivery.md`, section
  `claude-code-adapter`, on sign-in for a sandbox home.

## Done when

- An opt-in Taskfile task runs the trial set on the real Claude Code in a
  sandbox home with the owner's sign-in. Its report stays separate from the
  simulated tests. A test of the task's script against a fake Claude Code
  runs in `task check`, as `harness:smoke:test` does.
- This session ran that task. The running log records the Claude Code
  version, the result and each failure.
- The trial observes that a native hook runs `ravel skills hook` and that its
  context reaches the model.
- The trial records the native sources of `session-start` that Claude Code
  reports, and when the settings hooks first run.
- The trial observes that the agent follows an applied skill after a
  compaction and in a delegate. The delegate receives the short preamble
  through Ravel's own `SubagentStart` hook.
- The trial records whether the session plugins appear in the skill listing.
  A selection over the documented listing budget shows which descriptions the
  listing keeps.
- The agent reads an available skill file and a supporting resource outside
  the working directory.

## Notes

- If the real trial cannot run, record the blocker and keep this leaf live.
  Fake-seam results are not evidence of a real trial.
- Re-check each flag against the installed Claude Code version. The pinned
  version is in `launcher/mise.toml`.
- The interactive mode holds back settings hooks until the owner accepts the
  workspace trust dialog. A `-p` session treats the folder as trusted. The
  trial says which mode it ran and why.
- A real run spends subscription usage, so no default task runs it.
