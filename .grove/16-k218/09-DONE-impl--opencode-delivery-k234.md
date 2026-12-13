# opencode-delivery-k234

## Goal

Run all seven OpenCode events through the launcher's hook command.
Give the server plugin ordered context and the two kinds of block.

## Context

Use opencode-launch-k233 and the callback evidence of harness-channels-k220.
Apply the full skill discovery contract and harness-contract-k232.

## Done when

- Send the server's event objects through the real command with a published
  selection. Check the fields received by handlers, including the identities
  of the root and child, written destinations, structured questions, reply
  texts in order and uncertainty about a previous block.
- Check applied order, delegate instructions, handler failure, malformed
  input and suppression of a second reply block. Keep the direct adapters
  and command refusal as controls. Run launcher checks offline.

## Decisions (running log)

The hook command ignores OpenCode input. Launch also refuses every
nonempty selection. Test the command independently with the same immutable
record that a direct route publishes. Keep launch refusal until the
server can carry the selection. The private plugin's setup and access
checks belong to opencode-context-k236. The live callbacks, turn state
and shared delivery cases belong to opencode-events-k237. These are
siblings because each has an independent command check and all share
the harness contract. Both precede the trial driver.

The plugin sends the portable field names directly. It supplies sessionId,
delegateId, cwd and model, plus the fields of the event. Only the server
knows the written destinations and the reply boundary before compaction.
The command takes skill identity and directory from the record, the
event and harness from its arguments and ignores unrelated fields.
An unknown prior block suppresses another block independently of whether
ordered texts are available.

A handler that printed two block members stopped a question on both
OpenCode and Claude Code in the regression test. Parsing into a map kept
only the last value. Use the existing strict reader before counting
members so ambiguous output cannot deny a question or hold a turn.
The executable checks of the command and recorded handler input exercise
these decisions directly. No separate review of the same cases is needed.

## Verification

The offline launcher check (`mise exec -- task check`) passed. The
default build passed 934 tests and skipped 49. The build without
Rhai passed 530 and skipped 30. Each of those 530 passed by name
in the default build. Both included the seven hook command tests.
SHA-256 matched before and after for all 3,913 regular files under
`launcher/` outside `target/`, including manifests, scripts and fixtures.

The command tests used published records from sandboxed direct launches
and supplied the server event objects on standard input. They establish
what handlers receive and how the command answers. They cannot show a
dialog was suppressed or a correction reached a model. OpenCode launches
still refuse a nonempty selection. No real account ran.
