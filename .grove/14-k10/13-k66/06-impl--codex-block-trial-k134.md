# codex-block-trial-k134

## Goal

Observe the blocks on the real Codex. Add the probe of the blocks to the
Codex trial task, and run that trial with the owner's sign-in.

## Context

- `block-trials-k133` split this work off by harness. It added the probe to
  the Claude Code trial. Its running log and its changes to
  `launcher/scripts/claude-code-trial.sh` show the shape of the probe skill
  and of its checks.
- The section "Actual harness trials" of
  `launcher/docs/specs/skill-discovery.md` states the probe. A probe skill
  blocks the first question and the first end of a turn. The trial records
  the `texts` of a turn with a text before a tool call. The question of the
  Codex trial runs in Plan mode.
- The Codex trial drives `codex app-server` through
  `launcher/scripts/codex-trial-client.py`. Codex offers
  `request_user_input` only in Plan mode, which a turn selects through its
  collaboration mode. The app-server schema of the pinned Codex 0.172.0
  names the field of `turn/start` and the server request that asks the
  question. Today the client answers that request with an error.
- A blocked question sends no request to the client. The client therefore
  shows whether a question reached the human.

## Done when

- The Codex trial task holds the probe of the blocks, and its test against a
  fake Codex passes in the launcher's `check`.
- The report of the real Codex trial records each observation of the probe,
  outside the repository. The evidence document summarises it.
- Each observation that contradicts the spec reaches the spec or a gap, or
  becomes new work.

## Notes

- A real trial spends subscription usage. Ask the owner before the run.
