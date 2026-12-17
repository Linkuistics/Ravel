# codex-context-history-k256

## Goal

Check the outgoing context of the direct Codex parent across
tools and turns in the file trial.

## Context

The four-launch trial uses repeated markers. Its rollout and reply
checks cannot establish the first outgoing request or retention.
Use the root's direct Codex conditions and the file trial's write probe.

## Done when

- Check the preview, intact interactive prompt, next input and one
  prompt event per admitted input. Mark startup, each prompt and
  each successful write separately. Check one copy on the first
  eligible request and after another tool and turn. Require no
  replay or invented prompt.
- Exercise faults offline and record approved live results. Keep
  missing sender or service evidence explicit.

## Decisions (running log)

**Direct parent history.** Add the startup and input checks to the
four-turn write trial. Its sender trace already connects each patch
and read to a turn. Check each human input, the fresh hook results
and the writing rules on the first request and every continuation.
Check the real sender with the local responder before account use.

**Separate trials.** The write grader requires a single thread, four
completed turns and no summary. It cannot exercise new threads, child
histories or a summary between a patch and its result. Keep those
three experiments as flat siblings under the same direct Codex
contract. The root keeps the combined acceptance before packaging.

**Match the input at each boundary.** The portable prompt event has
no text or turn ID. Compare the planned input with the client's send
and the native submission with that turn ID. Use a fresh marker per
portable event. Match the complete joined result with the app-server
notification and every outgoing history. Check the two enabled
writing texts against the pack. The trial disables the checker before
the second prompt. The first results must stay in history.

**Sender controls.** Compare user and developer text in each request
with the reduced history. Require links to the previous response for
incremental requests. Share the decision trial's first-request warmup
check. In the rehearsal the responder also counts the markers in
each received request. That independent observation and the damaged
histories test omission, duplication and timing directly.

**Subscription approval.** On 18 December 2026 the owner replied
"I approve" to the request for a four-turn ChatGPT trial with
private request tracing, gpt-6.3-astra at medium effort, an isolated
home and no API keys. Use one launch and keep the raw evidence
outside the repository.

## Verification

The [parent history rehearsal](../launcher/docs/skill-discovery-design-evidence.md#direct-codex-parent-history)
passed all fifteen checks. The responder matched all ten requests.
The original write probe failed the new event sequence check.
In copies of the local history, swapping native submissions failed
the input check. Swapping two prompt markers or dropping the startup
notification failed the history check. Removing each due startup
or prompt result in turn failed that check on each affected request.

The launcher's `mise exec -- task check` passed. The build without
Rhai passed 540 tests and skipped 30. The workspace passed 944
and skipped 49. Ruff and Pyright passed on the four changed Python
files. SHA-256 matched before and after the rehearsal and the suite
for the launcher scripts, crates, Cargo manifest and lockfile,
Cargo and nextest configuration, toolchain, Taskfile, root and
launcher mise pins and communication plugin files.

The [ChatGPT trial](../launcher/docs/skill-discovery-design-evidence.md#parent-history-on-chatgpt)
passed all fifteen checks on the first launch. No retry ran.
I compared all seven markers in each request and reconstructed
history. The first input matched its warmup and the next nine
requests linked to the preceding response. The account reported
Pro and usage for all ten calls. Upstream request IDs, per-request
billing and service-side settings remain unproved. The app-server
exited on its own. The home, project and delivery record were gone.

The live run had the same input digest as the launcher suite.
The private report, trace and grader kept their SHA-256 digests
through the separate marker and cleanup check. This approval covers
no further trial.
