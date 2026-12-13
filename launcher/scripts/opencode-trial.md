# Check one OpenCode connection

From `launcher/`, run `mise exec -- task harness:trial:opencode:test` first.
It runs this checkout's launcher with substitutes for OpenCode, Claude Code
and the operator. It needs no account. It deletes its simulation reports
after checking them.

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
3. After **each** run, compare the sender trace with service usage, including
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
It cannot establish the completeness of the trace, sign-in availability
on another machine, or skill delivery and hook behaviour. Retain the
redacted report outside the repository and check cleanup after an error
or interruption. A failed logout needs a check of the temporary login.
