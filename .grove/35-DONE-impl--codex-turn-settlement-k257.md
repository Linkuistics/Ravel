# codex-turn-settlement-k257

## Goal

Check direct Codex question and reply blocks when input arrives
before a turn ends.

## Context

The existing Plan probe observes a denied question and a second
question at the client. Its correction uses no tool. Its client waits
for completion before sending new input. Apply the direct Codex
conditions and the [turn rule](../launcher/docs/specs/skill-discovery.md#one-correction-per-turn).

## Done when

- Reuse valid block evidence. Show denial before a visible question,
  receipt of the reason, an allowed revision and its answer. Check
  the writing rules and a probe requesting a block at each reply.
- Check ordered texts, one correction through a tool and compaction,
  and a new allowance only on the next turn. Exercise steering during
  correction and queued input separately. Check prompt counts, the
  spent allowance and the text boundary. Admit work before a verdict
  and after it takes effect. Check actual admission order.
- Exercise faults offline and record the approved live observations.
  The child trial owns the pending child cases.

## Decisions (running log)

**Separate timing from summary pressure.** Reuse the Plan control
from 5 December and the canary repeat. Extend the traced writing
trial with a coded question that only the shipped checker can deny.
Use a distinct block reason at each reply. Exercise steering and a
client queue during correction, then steer while the handler waits.
Compare the acknowledgement with the order in the outgoing history.
Use a separate launch for automatic compaction so the small context
limit cannot affect the timing cases. Subscription use and private
tracing need fresh approval.

**Hidden summary.** The first account-free run put Silver, Summary.
and Gold in the correction. Only Silver and Gold were visible.
Codex 0.172.0 labels the hidden assistant message with
`metadata.compaction_output`. Exclude that envelope even when the
phase is final. The new regression test failed with all three texts.

**Ordering evidence.** Record the steering response and the
rollout's acceptance order separately from the prompt hook and
sender order. The first local run reserved input order 24 for the
steer while the handler waited. Codex recorded the block at 25,
then delivered the input in the same request after that feedback.
An acknowledgement alone cannot establish that the model took
work before the block. Keep the pending-verdict case open.

**Rehearsal.** A steer can yield a running JavaScript cell.
Wait for that cell before the next text so the command completes
inside its turn. Exercise steering before the first check separately.
The repeated loopback run matched 19 ordinary timing requests and
four ordinary compaction requests, plus the local summary seen only
at the responder. Night joined before the verdict, Cedar after it.
Cherry opened its own turn. The withheld verdict case still showed
acceptance before the block and model input afterwards. The
[account-free evidence](../launcher/docs/skill-discovery-design-evidence.md#direct-codex-turn-trial)
records the source and the limits. Approval for the two subscription
launches and private tracing remains outstanding.

**Offline verification.** The launcher check passed. The workspace
passed 954 tests and skipped 49. The build without Rhai passed 550
and skipped 30. The fake trials, ShellCheck, Ruff, Pyright and the
root regression screen passed. In scratch copies of the timing
and summary runs, the grader rejected all twelve changes to the
allowance, block, prompt, steering target, dialog, acknowledgement,
queue, texts and record read. These controls and the independent
responder check the timing claims directly.

SHA-256 matched before and after the suite and local rehearsal for
the launcher crates, scripts, Cargo files and settings, toolchain,
Taskfile, both mise files and communication plugin. The regression
screen also covered its own files, root Taskfile and skills pins.
The replay covered both original private reports, the replay script,
the turn and file graders, writing instructions and two edited
launcher documents. No account was used.

**Subscription approval.** The owner replied “approved” to two
direct Codex 0.172.0 launches with gpt-6.3-astra at medium effort
on the ChatGPT subscription and at most one targeted retry.
Keep private traces outside the repository. Use isolated homes
without API keys.

**First live launch.** Codex read its selected instructions and
announced that read before the questions. The timing run made 20
ordinary requests in one thread. The grader assumed that the first
request asked the question and that the first text gave the answer.
Use the two tool identifiers, their completion sequence and the
blocked reply to check the saved evidence. Do not repeat the launch
for this grading issue. The last steer reserved order 34 before
the feedback at 35, but both first reached request 176 together,
feedback first. Keep pending admission open.

**Second live launch and replay.** All eleven compaction checks
passed. Excluding the hidden summary preserved Silver and Gold across
the tool and automatic compaction. Regrading both saved traces after
the extra-read regression test left only pending admission open.
The first request after each question contained the expected result.
The first blocked reply contained Blue. Both temporary projects and
delivery records were gone. Use no retry. Keep the external gap in
the combined verdict owned by codex-child-settlement-k258.

**Correction instructions.** A fault that removed the first block
revealed a direct dictionary lookup in the revised grader. Keep
the specific failed checks. Reject a sender history that carries
only the marker or loses part of the command. Check retention
through compaction separately. The live sender kept the entire
instruction. The loopback responder supplied a fixed summary
without it, and the local Codex history omitted the hook prompt.
Preserve that difference in the local expectation and evidence.

**Final checks.** The stronger instruction check passed on all
three live correction requests across the summary. The saved
timing run still failed only pending admission. The separate
summary reported its model but no effort or usage. See the
[redacted live results](../launcher/docs/skill-discovery-design-evidence.md#turn-settlement-on-chatgpt).

After the full launcher check, the revised Python grader passed
Ruff and Pyright. The Codex fake suite passed again. The loopback
task matched all 19 and four ordinary requests and detected both
expected limitations. All twelve altered reports failed the
intended checks. SHA-256 matched before and after the tasks on
the same launcher and plugin inputs as the rehearsal. For the
replay it matched on the two live directories, both local reports,
the observation, marker and fault scripts, the turn scripts, file
grader and always-on writing instructions. After restoring the
indentation of an unrelated shell line, shfmt, Bash syntax and
ShellCheck passed. The child trial retains both gaps for the owner.
