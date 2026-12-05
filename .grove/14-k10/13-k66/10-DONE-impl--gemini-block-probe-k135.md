# gemini-block-probe-k135

## Goal

Add the probe of the blocks to the Gemini CLI trial task, and test it against
a fake Gemini CLI. The real run stays with `gemini-cli-trial-k33`.

## Context

- `block-trials-k133` split this work off by harness. It added the probe to
  the Claude Code trial, and `codex-block-trial-k134` adds it to the Codex
  trial. Their changes show the shape of the probe skill and of its checks.
- The section "Actual harness trials" of
  `launcher/docs/specs/skill-discovery.md` states the probe. On Gemini CLI,
  the question runs in the interactive mode. The probe also blocks the end of
  a correction that calls a tool, and the trial observes that Ravel ignores
  that block.
- Gemini CLI 0.71.1 offers `ask_user` only in the interactive mode, never in
  `-p` or ACP. Today the trial runs the headless mode and the ACP mode only.
  The interactive mode needs a terminal, so the trial needs a driver with a
  pseudo-terminal. Ravel already ends the command line with
  `--prompt-interactive=PROMPT`.
- The design named an open point for this trial: does `AfterAgent` fire on
  Gemini CLI? The trial already checks it.

## Done when

- The Gemini CLI trial task holds the probe of the blocks, and its test
  against a fake Gemini CLI passes in the launcher's `check`.
- The context of `gemini-cli-trial-k33` names the probe, so that its real
  run records each observation of the probe.

## Notes

- This leaf spends no subscription usage. It runs no real Gemini CLI.

## Decisions (running log)

**A fourth launch runs the probe in the interactive mode, through a
pseudo-terminal driver.** Gemini CLI 0.71.1 offers `ask_user` only in the
interactive mode, and that mode needs a terminal. In an `interactive` run, the
wrapper keeps Ravel's command line whole, with `--prompt-interactive=PROMPT`.
It runs `scripts/gemini-cli-trial-terminal.py`, which runs Gemini CLI on a
pseudo-terminal and records each byte of its output.

**The driver answers each question dialog by its footer, and each answer
stands for a dialog.** The source of the pinned bundle settles three facts:

- `packages/core/src/scheduler/scheduler.ts`, `_processToolCall`, runs the
  `BeforeTool` hook before the policy and the confirmation. A denied call
  ends as `Tool execution blocked: REASON`, so a denied `ask_user` never
  opens its dialog.
- `packages/cli/src/ui/components/AskUserDialog.tsx` shows the footer `Enter
  to select` under a choice question. A choice of one question submits the
  answer at once.
- `packages/cli/src/ui/hooks/useSelectionList.ts` selects the highlighted
  option on Enter.

The driver sends Enter for each footer that it sees, and it records the
screen text around that footer.

**The driver ends the session with two Ctrl-C presses.** It waits until the
probe records the last `reply` event of the turn and the terminal is quiet.
`AppContainer.tsx` runs `/quit` on a second Ctrl-C within its warning window.
The first press also cancels a running request, so the driver never presses
Ctrl-C during the turn.

**The checks read the chat record.** Gemini CLI writes each tool call on its
model record, with `name`, `status` and the response parts as `result`
(`packages/core/src/services/chatRecordingService.ts`, `recordToolCalls`). A
denied call has the status `error`. The trial copies the chat record that the
`AfterAgent` payload names into the run directory.

**A fifth check isolates the claim of the spec about the transcript.** The
check `block-from-transcript` passes when the correction called a tool, the
native `AfterAgent` of the correction reported `stop_hook_active` `false`, and
Ravel still set `afterBlock`. A real run that reports `true` there then shows
that the spec rests on a wrong fact, and the other checks stay readable.

**A quiet terminal also ends the turn.** Several faults end the turn without
the last `reply` event, and so can a real model. While Gemini CLI works, its
spinner writes to the terminal, so only the idle prompt stays quiet. After a
quiet terminal of `idleLimit` seconds, 120 by default, the driver records
`idle` and quits. The check `reply-held-then-ends` needs the record `end`, so
an idle end fails it. The test seam `GEMINI_TRIAL_IDLE_LIMIT` shortens the
limit in the test.

**The test passes in the launcher's `check`.** The obedient fake passes all
18 checks. Each new check fails under its own fault of the fake, and the
faults `stop-active` and `transcript-lag` fail no other check. The real Ravel
read the fake chat record, found the block record and set `afterBlock` while
`stop_hook_active` stayed `false`. On 2026-12-05 the whole `task check`
passed, with 922 tests.

**No adversarial review of this leaf.** The change is opt-in trial tooling.
Its test sees each new check fail under a fault of the fake.
`gemini-cli-trial-k33` gives the driver its first reading against the real
Gemini CLI. `block-trials-k133` and `codex-block-trial-k134` set the same
precedent.

**The node `hook-checks-k66` closes with this leaf.** Each condition of its
`Done when` traces to a finished leaf. The design traces to `hook-form-k80`
and its review chain, and the adapters to `hook-form-adapters-k81`. The two
checks and the record trace to `reply-checks-k82` and its review chain. The root brief and the
writing sitting already hold its two notes, so nothing needs promotion.
