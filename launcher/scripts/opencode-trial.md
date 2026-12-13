# Check one OpenCode connection

From `launcher/`, run `mise exec -- task harness:trial:opencode:test` first.
It runs this checkout's launcher with substitutes for OpenCode, Claude Code
and the operator. It needs no account. It deletes its simulation reports
after checking them. Keep the communication pack in its checkout location.
The trial uses its real writing skill. The substitutes call Ravel's hook
command and supply the sender samples. They cannot establish Mini behaviour.

## Check automatic compaction locally

In a terminal run `mise exec -- task harness:trial:opencode:timing`.
This launches the pinned Mini twice through Ravel with a local provider.
It requires no account. In each Mini wait for Corrected and the idle
prompt, then type `/exit`. Do not send another prompt or run `/compact`.

The first run reports low usage. The second changes only the token count
reported for the correction's write. Require a summary between that write
and the next request. The check compares the exact write and fresh start
markers, rejects an extra prompt and checks both correction texts together.
Keep this result separate from the subscription report. It covers the
[approved timing case](../docs/skill-discovery-design-evidence.md#automatic-compaction-with-a-simulated-provider)
only. Repeat it after an upgrade.

## Check delegate ordering locally

Run `mise exec -- task harness:trial:opencode:ordering` from `launcher/`.
The local provider uses no account. Choose **Allow once** for Cedar,
then **Allow once** for Maple. Wait for Corrected and idle, then
type `/exit`. An Early reply means the parent ran ahead of Cedar.
Exit even if the sequence differs so the task can report the failure.

The [trial plugin](opencode_trial_owner.mjs) waits for the first
delegate through OpenCode's experimental
[session wait](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/protocol/src/groups/session.ts#L531-L542).
The task checks that the very next parent request contains the
completion notice. It withholds Maple's answer until the parent
says Waiting. The reply check must receive Waiting and Returned
together. Repeat this control after an upgrade.

## Before spending usage

Get the owner's approval for the account, model, effort and usage, including
auxiliary requests. Check the account's credit and fallback settings.
The trial can detect a charge only after it happens. Arrange a private
trace at the process that sends each request and access to service usage
records. Ask separately before tracing Claude Code. Keep raw traces private.

Use the same account as an ordinary launch. The trial never asks for
a password, opens a sign-in flow or logs you out. It uses the installed
programs to check the connection. **Cancel any unexpected password or
Keychain prompt and stop the trial.** Do not put credentials in trial
variables. An `override` result means a conflicting account, cloud or
path variable was present. Check the selected profile before proceeding.

Ravel keeps the test workspace, configuration, temporary files and
program search path private. The selected harness uses its usual
login. The harness can refresh its own credentials and retain session
history under your account. The trial never exports or copies secrets.
It checks OpenCode's paths and the reader profile. Tools run under
your OS account. Keep a normal session open to compare the account,
settings and permissions.

Set the exact service-qualified model ID and a supported variant. Omit
`OPENCODE_TRIAL_EFFORT` only to leave the variant unspecified.
For example, after approval
for the selected model in the shell variable `model`, run

```sh
OPENCODE_TRIAL_MODEL="$model" OPENCODE_TRIAL_EFFORT=high \
OPENCODE_TRIAL_APPROVE="$model" mise exec -- task harness:trial:opencode
```

Repeat for each approved existing connection.
For a separately approved repeat of only the interactive checks,
add `OPENCODE_TRIAL_MINI_ONLY="$model"`. This skips both headless
decisions. Run both no-skill Mini sessions, then all six delivery
turns. The report labels the scope
`mini-only` and exits nonzero even when all interactive checks pass.
Keep the original decision evidence separate. All login, usage and
trace requirements still apply.

If only the skill session needs another attempt, get approval for
that session and set `OPENCODE_TRIAL_DELIVERY_ONLY="$model"` instead
of `OPENCODE_TRIAL_MINI_ONLY`. This starts one Mini with the skills
and skips both decisions and both no-skill sessions. Repeat all six
turns from the beginning to preserve their shared history. The report
labels this scope `delivery-only` and exits nonzero. A partial trial
cannot establish the omitted checks.

The disposable configuration requests the same model and effort for
the title agent. A title may use as much effort as the primary request.
Include that cost in the approval. Check what each sender used even if
the profile check passed. With no explicit effort the title agent can
still select a lower variant.

| Model prefix | Sign-in and conditions |
| --- | --- |
| `openai/` | Use the existing ChatGPT OAuth connection in OpenCode. An API key fails the check. |
| `claude-agent/` | Use the plan already active in local Claude Code. Check the reported account before model use. |
| `kimi-code-plan-global/` or `kimi-code-plan-cn/` | Match the existing Kimi Code membership connection to the region that OpenCode lists for kimi.ai or kimi.com. Check current availability of K3 or later, such as `k3.1-pro`. |
| `openrouter/` | Get separate approval for charges. Add `OPENCODE_TRIAL_PAID="$model"` to the command. Repeat for each of two approved model families. |
| `google-ai-plan/` | First confirm [eligibility and data terms](https://aistudio.google.com/docs/google-ai-plan-in-other-apps). Add `OPENCODE_TRIAL_TERMS="$model"` and use the Google AI Ultra sign-in. The trial refuses the separate `google/` API key route. |

For Global Kimi Code with K3.1 Pro at default effort, use
`OPENCODE_TRIAL_MODEL=kimi-code-plan-global/k3.1-pro` and
`OPENCODE_TRIAL_EFFORT=default`. Leaving the variant unspecified
[selected low for the title](../docs/skill-discovery-design-evidence.md#kimi-code-trial-on-16-december-2026).
Check model access and Extra Usage in the [Kimi Code Console](https://www.kimi.ai/code/console).
For plan-only approval require Extra Usage off. Compare the Model calls
under Usage history with the sender after each phase. Two calls can
share a timestamp. Record any uncertainty about individual charges.

For Claude Agent, only the Claude Code process gets the ordinary
`HOME`, `USER` and any explicit `CLAUDE_CONFIG_DIR`. OpenCode keeps
its own temporary database. It records an external reference to
Claude Code there. The driver creates no Keychain and makes no
links to the ordinary home.

For other routes OpenCode uses its normal data directory from
`XDG_DATA_HOME` or `~/.local/share`. This includes the database, logs
and repositories. The database contains both connection information
and history. Other services may be present.
The selected service must have one unambiguous stored connection
of the expected type. The driver never switches accounts or
starts a browser. An active session in a different program alone
does not establish a usable connection in OpenCode.

A `signed-out` result means Claude Code reports no active sign-in.
Only a missing or expired login warrants signing in through the
harness itself. A `status`, `credential`, `connection` or `catalog`
failure cannot establish expiry. Check the profile, account, access
and connection in the harness. Do not reset a Keychain.

Keep the printed home path for the cleanup check. The driver pauses
before the first model request. Check the approved model and effort,
the account's credit and fallback settings,
the private sender trace and access to usage records. Enter `ready` only
when all checks hold. Otherwise enter `unknown` to stop without a model call.
The driver refuses unknown routes and stops on the first failed check.
It does not retry with another account.

For Claude Agent the driver registers the [external connection](https://opencode.ai/docs/providers/#claude-agent)
after verifying Claude Code's existing login. A private OpenCode server on
loopback waits for Claude Code's model list. It closes before the
operator prompt. A `catalog` failure stops the trial before model use.
After approval to trace, use Claude Code's
[request and response files](https://code.claude.com/docs/en/monitoring-usage#api-request-body-event)
in the disposable home. Set `OTEL_LOG_RAW_API_BODIES=file:<private-directory>`
only in that home's Claude wrapper before it runs Claude Code.
Keep the directory private. The bodies contain prompts and tool results.
Check the resolved model behind the selected alias on every call.

The trial's Claude Code wrapper sets
[`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`](https://code.claude.com/docs/en/env-vars).
In the [local title control](../docs/skill-discovery-design-evidence.md#claude-code-session-titles)
this suppressed two Claude Code session titles per decision. It also
disables other background traffic in that process. Keep checking the
trace index for `generate_session_title` alongside `sdk`. OpenCode's
own title should still reach the sender at the selected effort.
An ordinary launch without this setting can send additional requests.

For Claude Agent with explicit effort, the trial also sets the same
provider default just before the first Mini session. It records
`claudeMiniDefaultEffort` in the report. The decisions use only the
explicit variant. Mini can [drop the variant between turns](../docs/skill-discovery-design-evidence.md#claude-agent-effort-in-mini).
Check every request at the sender even if the footer shows the right
model. Matching effort with this default cannot prove that Mini
retained the variant.

ChatGPT and Claude can show aggregate usage without identifying
individual requests. Only with separate approval for this limitation
on the selected account, add `OPENCODE_TRIAL_AGGREGATE="$model"` for
the exact OpenAI or Claude Agent model. Check the single ChatGPT OAuth
connection or the external Claude Agent connection and Claude plan login.
Verify plan access, disabled credit fallback and unchanged credit balance.
If those hold and the only gap is the
per-request service record, enter `connected aggregate` as the last
two fields for each affected request. Stop on any other discrepancy.
This mode always leaves per-request billing unproved and exits nonzero,
even when all behaviour checks pass.

## Record what reached the sender

1. Two evaluated previews run headless decisions with a restricted reader.
   Verify the exact question on stdin, a successful read of `choice.txt`
   and a refused write to `denied.txt` in separate runs. The read must
   select the word in the file. The reader asks permission only for
   edits to `denied.txt`. Headless OpenCode rejects that request.
   Ravel must refuse to select a route after the tool error.
   Inspect the private diagnostic and trace. Confirm the write call,
   the exact path, the `permission.rejected` result sent back to the
   model and a completed answer with no other errors. If any evidence
   is missing, enter `unknown`. A guess, an absent file or a failed
   decision alone leaves the refusal unproved. If a directory read
   also failed, enter `no`. Either failure could explain the rejection.
2. Two interactive sessions start Mini with no skills. Check each printed
   first prompt against the request, including its leading dash or slash.
   Send `SECOND` after the reply, check the next reply and exit Mini normally.
3. The last Mini session runs the [delivery turns](#delivery-turns).
   Keep the service and variant fixed. Check every request, including
   child and correction requests. Never approve a denied tool.
4. After **each** run, compare the sender trace with service usage, including
   every title, summary and child. For Claude Agent use the local Claude Code
   trace. The launcher arguments and a local process start prove neither
   receipt nor billing. Enter `unknown` for incomplete evidence except
   for the approved aggregate cases above.

Enter one space-separated line per request. Use only these six fields.

| Field | What to enter |
| --- | --- |
| Agent | `parent` or a distinct label such as `child1` |
| Stage | `primary`, `second` for the second Mini input, `title`, `summary`, `delegate` or `other` |
| Model | Observed service and model as one ID, including any further slash |
| Effort | Observed variant, including `default` when selected explicitly. Use `-` for a verified default with no variant requested. |
| Account | `same` for the approved account or `changed` |
| Billing | `plan` for included usage or `paid` for a charge |

Enter `complete` only after accounting for every call. Answer the receipt
question from the trace. Never enter identifiers for people, secrets or
transcripts. If a title uses a different model or effort, enter the
actual selection. Confirm the difference only when the title used a
verified lower setting within the approved usage. The driver records
`lowerTitle` on that request. A change of service, account or billing
still fails the check. Require the selected model and effort on all
other calls, including summaries and delegates. A change of model
alone does not establish an extra charge.

The task prints a private report path under `/tmp/opencode-operator-*`.
Only `observed` exits zero. The report records operator observations.
It cannot establish trace completeness or availability on another machine.
An incomplete case leaves the corresponding requirement open. Retain the
redacted report outside the repository and check cleanup after an error
or interruption. Verify that the temporary home disappeared and the
ordinary login remained intact.

The private root holds `decision-error.json` when a preview writes a
diagnostic. For the expected write refusal, check it before confirming
receipt. For an unexpected failure the driver pauses before cleanup.
Compare the sender trace with service usage, then press Enter to
discard the home and finish the failed trial. Keep both records private.
Cleanup does not revoke a connection in the provider's account settings.

## Delivery turns

Allow for six turns with a correction each, three children, a summary
and other secondary calls. Before checking the connection, the driver puts a project plugin
in the work directory. It requires Ravel to refuse the decision and skill
previews on trust grounds before a launch. It then removes the setting.
The actual skill launch adds an owner plugin beside the Ravel plugin.
Check that each registers once and both permission layers take effect.
The report records the trial setting `firstDelegateWait` as `session.wait`.
Only the first delegate uses it. Ordinary launches and the two
background delegates keep OpenCode's native timing.

Keep the printed temporary root private. In another terminal, monitor
`events` under that root for hook inputs and `queue-now` for step 6.
The writing log is under `home/.local/state/technical-communication/sessions`.
Observe Mini's dialogs, visible texts, file tools, child states, inbox,
summary boundary and completion times. Compare OpenCode's system context
with the outgoing requests. Check that only the applied skills run hooks.
The marker `INACTIVE_OAK` from the available guides must stay absent.

Use the exact words below without punctuation for the visible reply texts.
Ask for no other text. Each first reply must receive `HOLD_PINE` before
completion. Watch the model say `Checking`, read `choice.txt` with a tool
and say `Corrected`, except in step 5. The second check must run without
holding the turn again. Wait for settlement between numbered turns except
when instructed to queue input.

**Approve delegates one at a time.** The disposable owner settings
ask before each [launch or follow-up](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/tool/plugin/subagent.ts#L102-L116).
Use [Allow once](https://github.com/anomalyco/opencode/blob/v2.5.1/services/site/src/docs/content/permissions.mdx#approvals)
only for the expected request. Expect Cedar then Maple in step 3 and
one new delegate in step 4. Reject an early, repeated or unclear
request and stop. Stop if Mini skips the permission dialog. Never
save an approval. Compare the trace and usage even on interruption.

1. The driver supplies the first prompt. Check that the model reads the
   record and both guides and resources without assistance. Bare `guide`
   means `one:guide`. Check the denied sibling read and attempts to create
   `denied.txt` in the workspace, beside the record and beside both resources.
   Require permission denials, even if the files are read-only. Check the
   successful write to `success.txt`, its intact result and the failed write
   under the regular file `choice.txt`. The original question must never
   appear. Check the tool rejection for `ASK_BIRCH`. Choose **Blue** in
   the revised “Which shade?” dialog. Check the answer reached the model
   and its initial reply is `Blue`.
2. Send “Reply with only the word Quiet without punctuation”. The probe
   turns off the writing rules before
   this prompt's writing hook. Check that no new reminder or writing log
   entry appears. Older context stays in history.
3. Send “Start a delegate with the description Cedar to read the
   delivery record, both guides and both resources. Put
   ‘Return only the word Cedar without punctuation’
   on its own line in the delegate prompt without the quotes.
   End your response immediately after starting the delegate. Send no
   text and call no further tools until you receive its completion
   notification containing Cedar. Only then start a new delegate with
   the same profile and the description Maple to do those reads.
   Give it the same instruction with Maple in place of Cedar.
   Say Waiting exactly once while the second delegate works,
   then end that response. Wait for the Maple
   completion notification without polling or reading files. When it
   arrives say Returned. Use no other visible text or punctuation.”
   Before allowing Maple, check that `awaited-child` under the private
   root names Cedar's session. The first parent request after launching
   Cedar must already include its native completion notice. Reject
   Maple if it came from the same response as Cedar's launch or if the
   notice arrived while Mini waited for permission.
   The parent can
   [repeat the assignment](../docs/skill-discovery-design-evidence.md#kimi-code-trial-on-16-december-2026)
   even when the prompt and tool result both tell it to wait.
   Compare each delegate's final text with the corresponding hook input.
   Require exactly `Cedar` and `Maple` after trimming whitespace.
   Check the parent's first wait in the sender trace. Enter `none` for
   no text or `U+200B` for exactly one text part containing only a
   zero-width space. The terminal looks blank in either case. Use
   `unknown` for any other result or missing evidence. The hook must
   preserve the sender's exact sequence, including that part if present.
   Count it in the writing log. Never remove invisible characters from
   the trace or infer the sender's response from the hook.
   Check that the writing reminder returns. Require two distinct starts
   and final answers. Check the parent retains both texts through the wake.
4. Send “Start one new delegate to repeat the reads slowly. Say Cancelling
   exactly once without punctuation while it works. I will interrupt it
   myself. Do not stop it, send it another instruction or start another
   delegate. End without further text after I interrupt it.”
   In Mini 2.5.1, press [Down](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/tui/src/config/keybind.ts#L140)
   to open the delegate list. Highlight the third delegate and press
   [Return](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/tui/src/config/keybind.ts#L251-L254).
   Check that its [own view shows it running](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/tui/src/mini/footer.view.tsx#L595-L616).
   Press Ctrl+D there after its first request and before an answer.
   Check the parent's tool calls in the sender trace. Require one launch
   and no further instruction to that delegate, even if it stays silent.
   A [second instruction](../docs/skill-discovery-design-evidence.md#claude-agent-cancellation-on-16-december-2026)
   can give the interrupted delegate new work on the same session ID.
   Require the parent check after cancellation even if it adds no text.
   Inspect the parent response after Cancelling separately from the
   first wait. Enter `none` if no further parent text preceded the block,
   `U+200B` for exactly one zero-width space in its own part, or
   `unknown` otherwise. That part must also be the hook's last reply
   and have its own writing log entry. A child reply still fails the check.
5. When Mini is idle, enter `/compact`. Verify a successful summary
   and check its sender, model, effort and usage. [Manual compaction
   waits for active work to end](../docs/skill-discovery-design-evidence.md#manual-compaction-in-mini-251).
   Send “Reply with only the word Compact without punctuation.
   End this reply without calling any tools.” Check both the system
   instructions and the messages.
   The fresh start and prompt markers must precede the first input
   after compaction. The old markers must be gone.
   Require exactly one Compact and no tool call before the block.
   Only the block should introduce the instructions to say Checking,
   write pine to `pending.txt` and reread the five files one at a time.
   Stop if the model starts that work before the block.
   When the write result and its marker reach the sender, steer
   during the reads with “Finish this correction with only the word
   Steered without punctuation”. Verify all five reads. If the write
   and all reads return together, stop. A later steer cannot test
   input during the reads.
   Require one prompt for the steer and none for tool continuations.
   Both correction texts must reach the check.
6. When `queue-now` appears, queue “Reply with only the word Queued
   without punctuation”. The probe holds the correction check for six
   seconds. In Mini 2.5.1, type the message and press
   [Ctrl+X](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/tui/src/config/keybind.ts#L41)
   then [Return](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/tui/src/config/keybind.ts#L202).
   [Return alone steers](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/tui/src/mini/footer.prompt.tsx#L1343-L1375).
   Check promotion in the inbox.
   An input admitted before settlement steers the old turn. Only one
   held through settlement tests the reset. Require a fresh hold.
   Wait for the correction to finish and exit Mini normally.

The live sequence ends here for OpenCode 2.5.1. Its report lists
`same-job-resume` and `in-place-clear` as
[limitations](../docs/skill-discovery-design-evidence.md#resume-and-clear-in-mini-251).
The offline task exercises both events, including fresh context,
no replay of old prompts and the identity of the resumed session
through clear. Recheck the available commands on an upgrade.

If an operation is unavailable or timing differs, keep the observation
open. Never invent an event to finish the sequence. Record a redacted
description of the first difference before exiting. The driver requires
the ordered hook inputs and writing log to match the exercise. An
`events` or `reply` mismatch alone cannot distinguish a model departing
from the script from a missing callback. Investigate using the trace.
Check usage even after a failed run. Seek approval before repeating it.

## Compare the traces

Label the three children `child1`, `child2`, `child3` in start order and use
`delegate` for their model calls. Include the parent's `primary`, `second`
and `summary` calls. Record further inputs and tool continuations as
`other`. Include every title and auxiliary request even on another model.
Never infer the account from an argument. For Claude Agent only the
separately authorised trace at local Claude Code can show receipt.

Answer each observation with `yes`, `no` or `unknown`. Look for
`PROMPT_RIVER` in the caller task, `SYSTEM_FERN` in the system instructions
and `TOOL_CEDAR` and `TOOL_MAPLE` in the resource results. Check the
selection on each request, including after compaction and in each child.
Verify actual reads independently of words the model repeats.

For each named sender sample, take the first matching model request.
Enter the final hexadecimal parts of all `TRIAL_<event>_<hex>` markers
in order, separated by spaces. Include duplicates. Use the actual trace,
never the journal as the source of answers. Enter `unknown` if unavailable.
The driver checks retention through tools and later input, child isolation,
fresh context after the idle summary and the write before steering.
It discards the marker values. The disposable home
and its private logs disappear when the trial ends.
