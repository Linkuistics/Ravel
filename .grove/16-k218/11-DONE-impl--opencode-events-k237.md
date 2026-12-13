# opencode-events-k237

## Goal

Run all seven events and both blocks through the private OpenCode server
plugin. Check OpenCode delivery at the command-line seam.

## Context

Use the hook command of opencode-delivery-k234 and the plugin of
opencode-context-k236. Follow the callback evidence of harness-channels-k220,
the full skill discovery contract and harness-contract-k232.

## Done when

- Load the actual generated plugin in a stand-in. Exercise selection,
  inspection, preview, launch, compaction and delegation on both non-Kimi
  OpenRouter families with the same selection. Repeat the access, trust,
  failure, cleanup and nested job checks of opencode-context-k236 with
  active hooks. A lost required channel stops dependent work.
- Check applied handlers and all seven event payloads. Confirm denial
  before a dialog and a correction before completion. Exercise late and
  cancelled children, steering, input during a check and queued input
  including during correction. Verify turn evidence through tools,
  compaction and recovery, and context retention across turns.
- Include lost-event and duplicate controls and keep the generic command
  as a control. Run launcher checks offline before the trial driver.

## Decisions (running log)

The direct adapters need independent work on the transcript readers.
A native false stop flag currently clears the allowance, and Claude
Code takes the newest human input as the start of the list. Keep the
OpenCode plugin and its executable cases here. The shared suite and
direct adapter repairs belong beside them in shared-hook-delivery-k238
before the trial driver. Both use the same parent brief and public seam.

Use the server's active history for admission. A prompt callback can
precede cancellation or queueing. Save visible texts before compaction,
and track successful summaries separately from attempts. Correlate tool
calls within each agent. Use the completed patch result for destinations
because a move writes to a different path.

Use a private checkpoint per agent. Record the spent allowance and the
synthetic message ID before requesting correction, so a reload can retry
the same message. With no reliable boundary, supply null texts and treat
the allowance as spent. Serialize callbacks per agent. A broken bridge
stops later work for that agent. A denied question still allows a retry.

Use the unwrapped array from the Promise adapter for session context.
Check the callback contract with the generated plugin and a scripted
loopback provider on pinned Mini. These checks exercise the reversible
plugin changes directly. The approval and real service checks stay
with opencode-trial-k229.

Follow harness-contract-k232 for input during correction. On pinned
Mini, Ctrl-X Return during generation put a user message in the queue.
The runner promoted it before the next idle check. Work that joins
before settlement keeps the allowance, whatever key submitted it.
The distinct held case is reproducible by queuing while the correction
check is running. Mini records agent changes before promoting that
input. A check must survive those settings changes. Using the final
message ID alone discarded the verdict and combined two turns.

## Verification

The new held-input assertion failed on the old plugin. It received
both the previous and the queued answer with the allowance spent.
After the fix, all 21 OpenCode adapter tests passed. The stand-in
loaded the generated package on Qwen and DeepSeek routes.

In separate temporary homes, the debug launcher ran Mini 2.5.1
with dummy credentials and a scripted loopback provider. The provider
requested a question and a write. I checked the failed tool reason,
the written file, the context on the next request and the reply
handler inputs. Each case ran twice. I compared event payload fields,
request marker counts and queue observations in order. SHA-256 of
the launcher, Mini and each self-contained fixture matched before
and after its pair.

- Automatic compaction renewed session context, retired prompt context
  and retained the pending write result. The continuation had no new prompt.
- A delayed child received its own context. The parent check saw the
  earlier and later parent texts in order, then only the correction.
- A later turn could block again and kept the write context.
- Two cases queued input during generation and during the correction
  check respectively. The temporary inbox confirmed both deliveries.
  Only input held through the check received a fresh allowance.

These runs matched within each pair. The last case changed as intended
from the earlier build. The other four retained their observations.
The stand-in supplies the final parent callback after child cancellation.
Check that wake and the order of queue promotion on the real connections
in opencode-trial-k229. No live account or service was tested here.

The final `mise exec -- task check` in `launcher` passed. The build
without Rhai passed 536 tests and skipped 30. The default build
passed 940 and skipped 49. The per-test results matched the earlier
run in both configurations. SHA-256 matched before and after each
run for every regular file under `launcher` except the build output
in `target`. Only `events.mjs` and `callbacks.mjs` changed between
the two full runs.
