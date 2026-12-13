# harness-tools-k219

## Goal

Remove Gemini CLI from the owner's machine setup. Make the three new
programs available at known versions for the delivery checks.

## Context

- Follow the owner's machine configuration manual and `machine-environment`.
  The global mise bootstrap declared `brew:gemini-cli` and
  `brew-cask:antigravity-cli` when the owner confirmed the switch.
- The launcher pins its own programs. The local mise registry names `agy`
  and `opencode`. For `kimi`, check Moonshot's
  [current distribution](https://www.kimi.com/code/docs/en/kimi-code-cli/guides/getting-started.html)
  (`@moonshot-ai/kimi-code`) and its
  [migration guide](https://github.com/MoonshotAI/kimi-code/blob/main/docs/en/guides/migration.md).
  The old Python package has a different contract.

## Done when

- The owner's bootstrap plan no longer installs Gemini CLI. Remove only
  its machine package. Check resolution of `gemini` outside the launcher
  environment and identify any other copy before acting on it. Keep
  Antigravity CLI and verify `agy`. Leave shared `~/.gemini` content,
  credentials and the owner's other settings intact. Update the machine
  notes and report the result of `mac-check`.
- Pin and verify Antigravity CLI, Kimi Code CLI and OpenCode through
  mise in the launcher. Show which executables and versions its tasks
  resolve. Check help without sending a prompt. Record what needs a sign-in.
  Leave the old project pin to the removal of its last consumer.

## Notes

Preview the targeted change. Never run a bulk package prune. The project
pins must suffice without global installs of OpenCode or Kimi Code CLI.
Do not change the owner's active routes or sign in on their behalf.
