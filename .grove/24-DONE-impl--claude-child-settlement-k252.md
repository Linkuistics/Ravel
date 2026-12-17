# claude-child-settlement-k252

## Goal

Check the final parent reply after late and cancelled children in
Claude Code and reconcile the direct trials within the approved
launch budget. Deliver the first repair and replay.

## Context

The [history trial](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-history-trial)
identified two foreground delegates. The summariser produced an
extra stop without a task. The [terminal trial](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-terminal-trial)
covers a visible question, a correction with Read and a settled
second input. Use the root brief's direct trial conditions and the
remaining approval. Count each launch there.

## Done when

Run the approved child trial and its offline controls. Record the
combined result, repair the observed adapter failures and check the
repairs against the saved evidence. The remaining live acceptance
cases below continue in `claude-settlement-verification-k253`.

## Acceptance across the two leaves

- Exercise the [pending child cases](../launcher/docs/specs/skill-discovery.md#cases-of-lua-delivery-and-inspection)
  with a real background child. Check the early stop, the late
  notification and the parent check before completion. Include
  earlier and later parent texts in order. Require one child reply.
  Cancel another child. Check the parent even without new text or
  a wake and exclude an invented child answer.
- Request a block on each reply. Repeat during correction with a
  false native flag. Check the spent allowance, the text boundary
  and the prompt counts. Check isolation alongside ordinary settings
  and permissions and cleanup through interruption. Exclude any
  invented parent reply or late work after cancellation.
- Add failing offline controls. Run the real checks and repair
  failures within approval. Record outcomes beside the other trials.
  Reconcile the full writing rules, all seven events and both blocks
  against the [shared contract](../launcher/docs/specs/skill-discovery.md#lua-harness-trials).
  Include the input timings and correction across compaction.
  Distinguish missing observations and failures. Keep unmet work live.
- Retain two real input checks in that verdict. Show admission before
  the first verdict, then check both texts with the allowance intact.
  Also check the text list when send now restarts a correction
  after a block. Require only the texts of that correction and a spent allowance
  even with a false native flag. Account for any interrupted request
  separately. The child launch remains for children. Obtain approval
  before any additional live launch.

## Notes

Read `harness-contract-k232` for the cancellation requirement.
A notification without a final check cannot establish settlement.

For the combined verdict, use the [input timing evidence](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-input-timing).
The prompt hook can run while Claude Code still holds input in
its queue. Check the transcript and sender before counting admission.
Keep the live result separate from a replay through the repaired adapter.

Enter and send now both reached the model after the first verdict
on 2.1.322. Establish a path to earlier admission before repeating
that case. A prompt callback alone cannot establish it.

## Decisions (running log)

**One private terminal.** Reuse the positional prompt, preview,
subscription checks and sender capture. Delay Read in a native
hook so the parent can stop while a background task is pending.
Compare the parent stops and portable checks against the actual
child answers and notifications. Ask for another background task
in the first correction to test the boundary again.

Use the pinned program's stop-agents shortcut while a separate
child waits. Interrupt a parent Read separately. Compare ordinary
settings and modes while the disposable project is live and
after cleanup. Keep the two input timing cases separate. Neither
has permission for another launch.

**Observed on 2.1.322.** One live launch used the remaining approval.
Each completed background agent sent SubagentStop without text.
The parent transcript holds its answer in a peer handback with
the agent ID. Each handback also caused UserPromptSubmit.
The first parent check lost both texts. The correction kept
both of its own texts with the flag false and allowance spent.

The shortcut cancelled the third child. Claude Code sent a task
notification and woke the parent without SubagentStop. Its next
Stop listed no background task. Ravel still had one pending
and skipped the check. Escape interrupted the final parent Read.
The launch ended normally. No child or parent answer followed it.

**Repair to test.** Classify notifications by the origin of the
matching transcript entry. Its prompt ID and session distinguish
a wake from a human typing the same text. Use the recorded
handback for a child answer. Compare the live task list across
stops for cancellation. A missing final Stop remains a separate
case. Test these claims with changed records and a replay of
the capture. A review of the same code cannot establish the
native timing.

**Child evidence.** The sender ended each successful child
with a SubagentHandback tool call. Its input message matched the
peer report. The agent transcript pairs the call with a successful
tool result. Read that pair at SubagentStop rather than treating
a missing native answer as a cancellation. The cancelled agent
had only an interrupted Read. Match cancellation to the earlier
background task and an explicit stop notice. Test an identical
human message as the opposing control.

**Repair and replay.** The shared hook fixture failed on the
first automatic prompt before the repair. With the change it
passed for all three adapters. A replay used the real callback
sequence through the cancellation stop. It restored the two
handbacks, two human prompts and all three pairs of texts.
It issued the first and cancellation blocks only. That replay
used transcript timestamps. Live flush timing is still open.

**Split at the real repeat.** This leaf delivers the child trial,
the observed failures, the adapter repair, offline verification
and the combined verdict. The root still requires live parity.
The sibling `claude-settlement-verification-k253` owns live
confirmation of the repairs and the remaining cases in the
verdict, including both unresolved input timings. It needs
fresh approval and a way to reach the two missing event orders.
Keep the independent Codex trial in place and verify before
building the package. No release requirement changed.

## Verification

The [live trial](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-child-trial)
failed before repair. The sender index paired 17 requests with
responses. The two late answers went missing in Ravel and the
parent check after cancellation never ran. The trial consumed
the remaining approval. The [combined verdict](../launcher/docs/skill-discovery-design-evidence.md#direct-claude-code-verdict)
separates those observations from the offline results.

Two replays of the private callbacks through the rebuilt launcher
agreed event by event. Each recovered both answers once and two
human prompts up to the cancellation check. The three parent
checks each saw two texts in order. Only the first and third
blocked. Both runs rejected the same 107 altered captures.
SHA-256 digests matched before and after for the private trial
files including transcripts and callbacks, the replay and fault
scripts, the launcher binary and the child, timing and context
graders. The replay cannot establish when entries became readable.

The launcher check passed. Without Rhai, 540 tests passed and
30 were skipped. The workspace passed 944 and skipped 49.
All three shared hook tests passed with the shipped pack.
SHA-256 digests matched across both tasks for 341 files in the
launcher crates, scripts, nextest configuration and communication
plugin, plus the Cargo manifest and lockfile, Rust toolchain
and both sets of mise and Task configuration. Ruff and Pyright
passed on the four changed Python files.
