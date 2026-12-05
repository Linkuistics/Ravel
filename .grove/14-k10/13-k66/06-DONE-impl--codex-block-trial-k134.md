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

## Decisions (running log)

**Plan mode keeps Ravel's developer message.** Codex `rust-v0.172.0` adds
the instructions of a collaboration mode as their own `<collaboration_mode>`
section (`codex-rs/core/src/session/world_state.rs` and
`codex-rs/core/src/context/world_state/collaboration_mode.rs`). The
`developer_instructions` of the configuration stay a separate developer
message (`codex-rs/core/src/session/mod.rs`). So the probe launch keeps the
delivery of the skills, and a `turn` step selects Plan mode for its turn
alone.

**The client opts in to the experimental API only for the probe.**
`turn/start.collaborationMode` is experimental, and the app-server refuses
it without the capability `experimentalApi`
(`codex-rs/app-server-protocol/src/protocol/v2/turn.rs`). The plan of the
probe launch sets the opt-in, so the other runs keep their protocol. The
settings take the model and the effort that `thread/start` reports, and
`developer_instructions` `null` selects the built-in Plan instructions.

**The client answers each question request, and the stream records it.**
The server request is `item/tool/requestUserInput`. Its answer maps each
question `id` to `{"answers": [LABEL]}`
(`codex-rs/app-server/tests/suite/v2/request_user_input.rs`). The client
answers with the label of the plan. Each request of the server already
reaches `stream.jsonl`, so a request stands for a question dialog, and a
blocked question shows no request.

**The trial reads the denied result from the rollout.** Codex returns a
denied call to the model as `Tool call blocked by PreToolUse hook: REASON.
Tool: request_user_input` (`codex-rs/core/src/hook_runtime.rs`). The
app-server sends no item for an ordinary tool result. So the trial reads the
`function_call_output` of the call from the rollout that the payload of
`Stop` names, and it keeps a copy in the run directory.

**The owner allowed one real run at medium effort.** On 2026-12-05 the owner
answered a question that named the cost. The cost was four Codex sessions on
the ChatGPT subscription, on the default model that Codex reports, at medium
effort. The owner chose "Run it (Recommended)". The run followed a whole pass
of the launcher's `check`.

**The real run passed the probe, and two older checks failed.** Codex 0.172.0
ran the model `gpt-6.2-sol` at the effort `medium`. 16 of 18 checks passed,
with all four checks of the probe. The report is outside the repository, and
the "Codex block trial record" of
`launcher/docs/skill-discovery-design-evidence.md` summarises it. One
observation reached the spec: the form of the denied result on Codex. No
observation contradicts the spec.

**The two failures are a refusal of the model, so they become new work.**
`hook-context-reaches-model` and `delegate-preamble` failed. Each canary
reached a developer message in the rollouts, and the model declined to quote
it. `codex-trial-k52` passed both checks with the same model on 2026-11-28.
The checks therefore measure the delivery through a quotation that the model
can now withhold. A change of a check after its failed reading needs its own
design and another real run, so this leaf does not change them.

`codex-trial-canaries-k136` owns that repair, as a flat leaf at the grove
root before `gemini-cli-trial-k33`. The node `skill-delivery-k9` owned the
Codex trial, but it is closed, and a leaf there would reopen it. The root
keeps the trial leaves that serve several increments flat.

**No adversarial review of this leaf.** The change is trial tooling. Its test
sees each new check fail under a fault of the fake, and each check of the
probe passed in the real run. `block-trials-k133` set the same precedent.
