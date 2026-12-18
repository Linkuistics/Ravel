# codex-pending-write-k261

## Goal

Check a real Codex compaction between a successful patch and the
next request that needs the result.

## Context

Use the direct Codex conditions in the root brief and the file
trial's probe. A manual summary between completed turns cannot
test a pending result. See the direct Claude Code pending write
control for the distinction.

## Done when

- Compare an ordinary write with one that crosses compaction.
  Match distinct input and write markers, native completion,
  portable events, summary and sender order. Check the original
  tool result and the joined context once on the first eligible
  request, after another tool and on a later turn.
- Require fresh session context and selection, no replay of
  retired events and no invented prompt. Verify that the summary
  actually fell inside the required interval.
- Exercise offline faults and record approved live results. Keep
  missing sender or service evidence explicit.

## Decisions (running log)

**Compare like inputs.** Reuse the file trial's writable project,
observer, writing checker, native probes and private sender trace.
Run the same patch, separate read and later input in two fresh
sessions. Add filler to the enclosing JavaScript result in both.
Lower the automatic threshold only for the second. Require the
summary between the completed patch call and the first ordinary
continuation. A result in the summary input alone cannot establish
delivery on that continuation. Compare the local trace with the
requests received over loopback before using any account.

**Local observation.** The pinned Codex with a loopback responder
sent the complete patch output and joined writing feedback to its
summary. Both were absent from the following ordinary request.
The new session marker arrived. Keep the live checks strict and
require this pair of failures only in the local reproduction.
The responder must check the summary itself because that request
does not appear in the local inference list.

## Verification

The [local evidence](../launcher/docs/skill-discovery-design-evidence.md#direct-codex-pending-write)
compares four ordinary requests per run. All 18 checks passed
for the control. Only the history of the write context and the
history of the tool result failed across automatic compaction.
The responder received both in the intervening summary request.

The launcher's `mise exec -- task check` passed. The build without
Rhai passed 549 tests and skipped 30. The workspace passed 953
and skipped 49. ShellCheck passed with the full set of scripts.

A damaged trace with an extra prompt exposed an unhelpful
incomplete-evidence report. I made the grader check the event
sequence before reading the event fields and added a check for a
summary before the write feedback. The final Codex fault suite,
local file and pending write tasks, Ruff and Pyright passed.
In scratch copies of the local trace, a wrong turn, wrong source,
extra prompt, swapped destinations, repeated marker and premature
summary each failed the corresponding check.

SHA-256 matched before and after each run set for the launcher
crates, scripts, settings, Cargo files, toolchain, Taskfile, both
mise files, communication plugin and two edited launcher documents.
The scratch faults used copies outside the repository.

These offline checks used no account. The remote path required separate
approval for the two ChatGPT launches and private tracing.

**Subscription approval, 18 December.** The owner replied "approved"
to two ChatGPT launches with private tracing on Codex 0.172.0,
using gpt-6.3-astra at medium effort, plus one targeted retry if
needed. Use isolated homes, no API keys and private reports outside
the repository.

**Control on ChatGPT.** The first launch preserved each of the three
output parts in the reducer and on the wire. The wire item also
carried internal_chat_message_metadata_passthrough. Exclude that
transport annotation alongside the item ID when comparing the
original response item. Keep the type, call ID and entire output
unchanged. Recheck the recorded requests without another launch.

**Isolate the first summary.** The first automatic launch sent
both results to its first summary. Neither appeared in the next
ordinary request. Codex then read the delivery record as required.
Printing its 24,609 characters triggered another summary. Use
the approved targeted retry to read the record and enabled.md
together after compaction. Print only the end with the obligations
and the fixture. Require the complete command output in the native
event and exactly one intervening summary.

**ChatGPT verdict.** The targeted retry isolated one summary. The
patch ended at sequence 25, its enclosing call at 28, the summary
ran at 30–31 and the next ordinary request began at 36. The summary
contained both pending results. Requests 36, 49 and 59 lacked both.
All other checks passed. The mandatory record and fixture read
succeeded. Keep both gaps in the combined verdict. All three approved
launches are spent.

I checked all 14 ordinary requests in the saved traces against
their response links, reconstructed history, full output parts
and event markers. SHA-256 matched for the three private run
directories, the replay script and both graders before and after
the read. The launcher and plugin inputs also matched before and
after each live launch and the final checks. The final Codex fault
suite, local pending write reproduction, Ruff and Pyright passed.
The [subscription evidence](../launcher/docs/skill-discovery-design-evidence.md#pending-writes-on-chatgpt)
records the two failures and limits of the account observations.
