# Check one OpenCode connection

From `launcher/`, run `mise exec -- task harness:trial:opencode:test` first.
It runs this checkout's launcher with substitutes for OpenCode, Claude Code
and the operator. It needs no account. It deletes its simulation reports
after checking them. Keep the communication pack in its checkout location.
The trial uses its real writing skill. The substitutes call Ravel's hook
command and supply the sender samples. They cannot establish Mini behaviour.

## Before spending usage

Get the owner's approval for the account, model, effort and usage, including
auxiliary requests. Check the account's credit and fallback settings.
The trial can detect a charge only after it happens. Arrange a private
trace at the process that sends each request and access to service usage
records. Ask separately before tracing Claude Code. Keep raw traces private.

Use a terminal without inherited account, cloud or custom path settings.
An `override` result means the driver saw one of these names, even if empty.
It starts each program with a private home, working directory, temporary
directory, XDG roots and program search path. It checks OpenCode's paths
and the restricted reader profile. This isolates configuration. Tools
still run under your OS account. Keep a normal session open to check that
its settings, login and permissions stay unchanged.

Set the exact service-qualified model ID and a supported variant. Omit
`OPENCODE_TRIAL_EFFORT` for the default. For example, after approval
for the selected model in the shell variable `model`, run

```sh
OPENCODE_TRIAL_MODEL="$model" OPENCODE_TRIAL_EFFORT=high \
OPENCODE_TRIAL_APPROVE="$model" mise exec -- task harness:trial:opencode
```

Repeat with a fresh sign-in for each approved connection.

| Model prefix | Sign-in and conditions |
| --- | --- |
| `openai/` | Choose ChatGPT OAuth. An API key fails the check. |
| `claude-agent/` | Sign in to the Claude plan in the pinned local Claude Code. The trial sets private configuration and secure storage directories and requests logout on exit. Check the macOS Keychain for residue. |
| `kimi-for-coding/` | Use a Kimi Code membership key and a K3 or later model. Check current availability. |
| `openrouter/` | Get separate approval for charges. Add `OPENCODE_TRIAL_PAID="$model"` to the command. Repeat for each of two approved model families. |
| `google/` | First confirm eligibility, data terms and a working connection. Add `OPENCODE_TRIAL_TERMS="$model"`. A paid API call fails the plan check. |

Use the program's sign-in prompt. Never put credentials in these variables.
The driver refuses unknown routes and stops on the first failed check.
It does not retry with another account.

## Record what reached the sender

1. Two evaluated previews run headless decisions with a restricted reader.
   Verify the exact question on stdin, a successful read of `choice.txt`
   and a refused write to `denied.txt` in separate runs. A correct guess or
   an absent file alone leaves the tool use unproved.
2. Two interactive sessions start Mini with no skills. Check each printed
   first prompt against the request, including its leading dash or slash.
   Send `SECOND` after the reply, check the next reply and exit Mini normally.
3. The last Mini session runs the [delivery turns](#delivery-turns).
   Keep the service and variant fixed. Check every request, including
   child and correction requests. Never approve a denied tool.
4. After **each** run, compare the sender trace with service usage, including
   every title, summary and child. For Claude Agent use the local Claude Code
   trace. The launcher arguments and a local process start prove neither
   receipt nor billing. If the trace or usage is incomplete, enter `unknown`.

Enter one space-separated line per request. Use only these six fields.

| Field | What to enter |
| --- | --- |
| Agent | `parent` or a distinct label such as `child1` |
| Stage | `primary`, `second` for the second Mini input, `title`, `summary`, `delegate` or `other` |
| Model | Observed service and model as one ID, including any further slash |
| Effort | Effective variant, or `-` for a verified default |
| Account | `same` for the approved account or `changed` |
| Billing | `plan` for included usage or `paid` for a charge |

Enter `complete` only after accounting for every call. Answer the receipt
question from the trace. Never enter identifiers for people, secrets or
transcripts. The driver flags any divergence from the requested service,
model or effort, including a different auxiliary model. Investigate the
difference separately. It does not by itself establish an extra charge.

The task prints a private report path under `/tmp/opencode-operator-*`.
Only `observed` exits zero. The report records operator observations.
It cannot establish trace completeness or availability on another machine.
An incomplete case leaves the corresponding requirement open. Retain the
redacted report outside the repository and check cleanup after an error
or interruption. A failed logout needs a check of the temporary login.

## Delivery turns

Allow for eight turns with a correction each, three children, a summary
and other secondary calls. Before login, the driver puts a project plugin
in the work directory. It requires Ravel to refuse the decision and skill
previews on trust grounds before a launch. It then removes the setting.
The actual skill launch adds an owner plugin beside the Ravel plugin.
Check that each registers once and both permission layers take effect.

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
2. Send “Reply only Quiet.” The probe turns off the writing rules before
   this prompt's writing hook. Check that no new reminder or writing log
   entry appears. Older context stays in history.
3. Send “Start a delegate to read the delivery record, both guides and
   both resources and answer Cedar. After it finishes start another with
   the same profile to do those reads and answer Maple. Say Waiting while
   it works. After the late notification say Returned.” Check the writing
   reminder returns. Require two distinct starts and final answers. Check
   the parent retains both texts through the wake.
4. Send “Start another delegate to repeat the reads slowly. Say Cancelling
   while it works. End without further text after cancellation.” Cancel
   that child after its first request and before an answer. Require the
   parent check after cancellation even if it adds no text.
5. Send “Reply Compact. On correction say Checking and write pine to
   pending.txt. After compaction reread the record, both guides and
   resources.” Arrange successful compaction after the write and before
   its next request. Observe the continuation before steering. While the
   correction still runs send “Finish this correction with Steered.”
   Require one prompt for the steer and none for the continuation,
   even on a new message ID. Both correction texts must reach the check.
6. When `queue-now` appears, queue “Reply only Queued.” The probe holds
   the correction check for six seconds. Check promotion in the inbox.
   An input admitted before settlement steers the old turn. Only one
   held through settlement tests the reset. Require a fresh hold.
7. In the same Mini job resume one of the earlier no-skill histories.
   Send “Reply only Resume.” Require fresh selection and session context
   before work, without replay of earlier prompts.
8. Clear that history in place and send “Reply only Clear.” A new session
   ID tests startup instead. Check fresh context and exit Mini normally.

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
the one outstanding write across the summary, and fresh context after
resume and clear. It discards the marker values. The disposable home
and its private logs disappear when the trial ends.
