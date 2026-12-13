# opencode-trial-k229

## Goal

Prove the shared behaviour on the real OpenCode before the book and
release describe it.

## Context

Use the trial from `opencode-trial-driver-k235` and
`opencode-trial-events-k239`, the acceptance cases of
`harness-contract-k221` and the root's test seams. Keep the real report
apart from the tests with stand-ins.

From `launcher/` run `mise exec -- task harness:trial:opencode:test`
and `mise exec -- task harness:trial:opencode:timing`.
After usage approval, follow `scripts/opencode-trial.md` for
`mise exec -- task harness:trial:opencode`. The account checks require
private sender traces and service records. They flag an auxiliary
model change separately from a charge. Check actual provider IDs and
login methods, especially Kimi membership and Claude Code on macOS.
No real login, billing, tool effect or prompt receipt was established
by the trial driver tests.

## Done when

- Run the pinned program through Ravel in an isolated home with the
  owner's approval for usage. Check the selected model, an interactive
  session and a headless decision. Test ChatGPT sign-in, Claude Agent
  with a real local Claude Code login and Kimi Code with K3 or later.
  Check Gemini eligibility and data terms at the time of the trial.
  Check for secondary calls, provider changes and extra charges.
  The owner moved live Gemini and paid OpenRouter checks to
  [#36](https://github.com/Linkuistics/Ravel/issues/36) and
  [#37](https://github.com/Linkuistics/Ravel/issues/37) respectively.
  Keep both unproved in this release.
  Keep the same harness and skill selection. A change of
  model must leave the behaviour below intact.
- Check `#variant` in `--model`. With no skills, send Mini prompts
  that begin with a dash and a slash. Check project trust before code
  loads, the effective permission and plugin merge, and decision tools.
  Check the macOS Claude login without links to the owner's home.
  Seek permission to trace receipt at the local Claude Code process.
  Check the account of each title, summary and child request separately.
- Observe the applied rules and an available skill with its resource
  after compaction and in a real delegate. Trace all seven events. Check the
  withheld question and successful retry. Check one correction with
  a tool call and the reset on the next turn.
  Test a late and a cancelled child, steering and queued input.
  Check context across turns. For OpenCode 2.5.1 finish the live
  sequence at Queued. Retain offline checks of same-job resume
  and in-place clear. Document both as unavailable in Mini.
  Use the approved local timing check
  for automatic compaction between a write and its continuation.
  That continuation must not run `prompt`, even with a new message ID.
  Keep the real subscription checks for compaction, resource reads,
  steering and the rest of the behaviour.
  Tell delivery apart from the model's response to it.
- If the experimental callback or a subscription route falls short,
  compare Pi with a Claude extension on the same tests. Check the Claude
  login, tool translation, cost of each request and timing of each
  correction. Record unproved claims and require approval for real usage.
- Before the deferred adapters run, present the evidence and any gaps
  to the owner. Explain the cost of testing the experimental callback
  again at each upgrade. If OpenCode passed, ask whether to compare
  Pi with the Claude extension before settling on OpenCode. If the
  owner wants that comparison, apply the same checks and usage approvals.
  Ask which of the Antigravity CLI and Kimi Code CLI
  adapters and trials to retain. Keep the decision and the owner's
  sentence together. Keep direct Claude Code and Codex in every case.
  A retained alternative needs its own design before implementation.
  Apply the decision to the briefs, trial work, pack checks and docs.
  Prune only the tasks the owner explicitly rejects.
- Record the version, model, service, conditions, outcomes and any
  repair in the launcher's design evidence. Keep private traces out
  of the repository. Reproduce and repair failures, then rerun the affected
  checks. A missing capability needs the owner's decision.

## Notes

Request sign-in if needed. A missing account, a simulation or a refusal
leaves the corresponding real behaviour unproved. Keep the work live
until the acceptance is met or the owner changes it.

### Delivery run

Use the checkout with the communication pack present. Reserve usage
for the two decisions, two no-skill Mini runs, six delivery turns
with corrections and three children, plus secondary requests. Use the
[operator sequence](../../launcher/scripts/opencode-trial.md#delivery-turns)
and its command and approval variables for each connection. Arrange
private access to sender requests and Mini before starting. The
operator needs marker order, tool outcomes and the exact time input
was admitted, including during the experimental idle callback.

Use the local provider to force compaction immediately after a write.
Use a real connection to check an idle summary, steer during correction,
hold queued input through settlement and cancel a started delegate.
Keep each gap visible. Test the Claude
Code sender separately with permission. The local controls cannot
establish provider behaviour or charges.

## Decisions (running log)

**Subscription connections.** On 14 December 2026 the pinned OpenCode
listed two regional Kimi Code plans and a separate Google AI Ultra
connection. Select the exact region in the approved model ID. Refuse
the old Kimi spelling and Google's API key route before login. Require
OAuth and explicit acceptance of the data terms for the Ultra plan.
The local catalogue and a synthetic key establish no account access.

**ChatGPT usage.** The owner replied “yes” to one isolated ChatGPT
subscription trial of `openai/gpt-6.1-sol#high` with paid fallback off,
including auxiliary requests and private evidence checks. Stop on the
first discrepancy. This approval does not cover Claude Code tracing,
other accounts or another attempt.

**Check before spending usage.** A fresh login can change which
connections and limits are visible. Pause after login, before the first
decision, to check the selected model, billing controls and access to
the evidence. Recheck the credential after the pause.

**OpenAI model.** The owner said “for openai we need to be able to use
gpt-6.3-astra” and replied “yes” after the change of target. Use the
one approved repeat for `openai/gpt-6.3-astra`, with the same high effort
if offered and the same included usage limit. Do not repeat the Sol run.

**First account attempt.** The Sol login and model listing succeeded.
The read decision failed. The private observer was inside the disposable
home and cleanup removed it before inspection. Give the operator time
to inspect a failed launch before cleanup. Keep traces out of the report.

**Mini controls to verify.** The [pinned Mini command](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/cli/src/mini.ts#L38-L77)
passes the [variant](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/schema/src/model.ts#L28-L41)
to the frontend. Check the effective effort at the sender. The
[prompt queue](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/mini/runtime.queue.ts#L243-L283)
excludes `/compact` from admission during active work. Its
[processing loop](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/mini/runtime.queue.ts#L84-L200)
waits for the current run before it handles that command. Require the
actual summary boundary in step 5. The
[new session action](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/mini/runtime.ts#L925-L960)
creates a session, so it cannot prove the in-place clear in step 8.

## Verification before account use

The original offline task passed 39 route and account cases. With
the new controls the API key route incorrectly returned `observed`.
After the repair, `mise exec -- task harness:trial:opencode:test`
passed 46 cases and the separate delivery controls. The results by
name differed only for Kimi and Google. macOS reported EPERM on some
stop attempts. No affected process group or trial home remained.

In `launcher/`, `NEXTEST_TEST_THREADS=3 mise exec -- task test`
passed 943 tests and skipped 49. Across each final run SHA-256
matched for 3,967 regular files in the launcher and communication
plugin, excluding target and .ruff_cache. Ruff passed on both changed
scripts. Strict Pyright passed on all four OpenCode scripts.
The [connection checks](../../launcher/docs/skill-discovery-design-evidence.md#opencode-connection-checks-before-sign-in)
used no real account. They cannot establish delivery or billing.

**Astra attempt.** The owner requires `gpt-6.3-astra`. The approved
trial sent both primary requests to that model at high effort. OpenCode
used `gpt-6-luna` without reasoning for the title and refused the read.
Stop before the write. Keep the credit comparison separate from the
model switch. Fix the internal paths and configure the title agent
explicitly in the trial home. Reproduce with a local service before
seeking further usage. The owner also flagged an ACP investigation.
Keep that comparison distinct from evidence about OpenCode Mini.

**Permission checks.** A local service reproduced the rejected read.
The [2.5.1 path rules](https://github.com/anomalyco/opencode/blob/v2.5.1/services/site/src/docs/content/permissions.mdx#actions)
use location-relative internal paths. Use `choice.txt` and
`denied.txt` inside the work directory. Keep the external denial absolute.
With a blanket denial the sender saw only the read tool. Ask only for
edits to `denied.txt` in the headless profile, where [the CLI rejects
the request](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/cli/src/run/noninteractive.ts#L97-L114).
Keep Ravel's refusal of a tool error. A successful menu choice after
the refusal would violate that contract. Require a failed decision,
an absent file and private confirmation of the precise refusal and
the completed response. A failed decision alone proves no refusal.

**ACP pointer.** The [Kimi experiment](../../launcher/docs/research/harness-channels-a.md#kimi-code-cli)
saw the first ACP answer before a later correction. Check the end of
the correction in any comparison. I could not identify the issue by
title or body among the 35 Ravel issues visible through GitHub.

**Local model and effort.** I used a loopback OpenAI-compatible
provider with a synthetic `high` variant that adds a distinct field to
the request body. Both decisions sent the marker with the primary,
title and follow-up request. The service saw the permitted file and
`permission.rejected` for the write. The private profile check also
resolved the exact model and variant for Astra, Claude Agent and a
multi-part OpenRouter ID. Kimi without a variant retained none in
the profile. The title selector can still pick a low variant for
such a route. Inspect each actual request.

**Verification after repair.** The revised substitute rejected the old
reader configuration at the profile check. The last two offline trial
runs agreed by case on 51 route and account checks and the separate
delivery controls. Added controls caught a title mismatch, a guessed
write result, a process failure and missing refusal evidence. No
reported process group or printed home remained after either run.
Ruff and strict Pyright passed. Both local service replays agreed on
the six request markers and tool outcomes. The launcher's 3,967 files
and communication plugin inputs in the original digest scope stayed
fixed within each run, including the live Astra run. The two final
replays also hashed the loopback script and both executables. No
subsequent live retry has been approved.

**One Astra retry.** The owner replied “please continue” after the
proposal for one further trial with Astra at high effort, including
titles, private observation and no paid fallback. Use that proposal
for OpenAI only. A connected ChatGPT plan with only aggregate usage
can support the behaviour checks. Record the gap for each request and
leave billing unproved even if every behavioural check passes. Stop on
any other discrepancy. Keep other accounts and tracing of Claude Code
on hold.

**Mini second input control.** Before the retry, I ran the real Mini
with a loopback model. The primary and title sent the high variant
marker. The next input, `SECOND`, lost it. Repeating with low and
medium variants available gave the same three results. The local
session recorded high then default. Check the live sender independently.

**Astra retry result.** Both headless checks and both two-turn Mini
checks passed. Astra used patch to add the denied file. The edit
permission rejected it. All 25 HTTP requests, including five titles,
used Astra at high effort. The first delivery prompt received the
selected system context. Both available resources returned. I saw the
four write denials, the outside read denial, the successful write and
one after-write event. The failed write produced none. The reply
reported a restriction to file tools. The actual applied skill says
“Use file tools only.” No question event occurred. I stopped after
the automatic correction said Checking, read the file and said
Corrected. Both reply checks ran, the second with afterBlock true.
Permit native question and delegate tools in the fixture. Retain its
ban on changing existing files. No other live run is authorised.

**Corrected fixture.** The old probe failed the new instruction check.
The corrected offline run passed 55 cases and delivery controls,
matching the previous outcomes by case. In a two-turn real Mini
loopback check the original question returned ASK_BIRCH, the revised
dialog appeared and the sender received Blue. Each turn ran one
correction through a file read. Disabling just the block in the
disposable hook showed both dialogs and removed ASK_BIRCH.

The owner replied “approve one Astra entry” to one trial with the
corrected skill under the same no-fallback and aggregate conditions.

**Corrected trial.** The sender saw 45 Astra requests at high effort,
including five titles and four requests per child. Both decisions
and both two-turn Mini checks passed again. The revised question
alone appeared. Blue reached the sender. The correction read the
file and reset on Quiet. The writing log stayed unchanged on Quiet.
Two separate delegates read the delivery record, both guides and
both resources, with isolated start markers. Their replies were Cedar
and Maple. The parent gave two distinct Waiting messages followed by
Returned. The hook correctly retained all three texts, then the
correction texts. The scripted sequence requires only one Waiting.
Stop before cancellation. Make the first wait silent in the operator
prompt and keep the exact sequence check. A changed script does not
retroactively pass the trial.

**Final offline check of the delegate instruction.** The control now
rejects two Waiting texts. The 55 route cases and delivery controls
passed and matched the last run by name. Each run kept the same 3,967
launcher and communication files in the digest scope unchanged. The
last run printed 30 homes and reported stop errors for 24 groups.
None remained. Ruff and strict Pyright passed. Both private reports
retain `unproved` for billing. The [account evidence](../../launcher/docs/skill-discovery-design-evidence.md#astra-retries-on-14-december-2026)
separates the two live attempts from the local controls. The next
live run requires fresh usage approval.

**Silent first wait.** The owner replied “yes” to one additional
Astra trial under the same subscription-only conditions, with the
clarified delegate instruction. Keep the same checks, high effort,
private observation, disabled credit fallback and aggregate usage
qualification. Stop at the first other discrepancy.

**Result with a silent first wait.** The parent said Waiting once and
Returned once. The first child received an instruction ending in
`Cedar.` and answered `Cedar.`. The hook preserved that period. The
second child received an explicit instruction to omit punctuation and
answered `Maple`. Stop before cancellation. Specify the exact child
instruction for both delegates. Keep the exact reply check and add
the first child's observed answer to its rejection controls.

The [third retry](../../launcher/docs/skill-discovery-design-evidence.md#one-wait-and-two-delegate-answers)
used 45 Astra requests. All received HTTP 200. All used high effort.
The operator report retains `unproved`. After cleanup the five
OpenCode plan entries remained enabled. The displayed credit balance
was unchanged. There is no approval for another trial.

**Manual compaction misses the required interval.** Two local
[timing checks](../../launcher/docs/skill-discovery-design-evidence.md#manual-compaction-in-mini-251)
confirmed the order predicted by the Mini queue. Even with an
eight-second pause in the write hook the correction finished before
the summary request. Do not spend more usage trying to time the same
command. Keep the pending-write and automatic continuation checks open.
Ask the owner how to handle the gap before repeating the live sequence.

The final offline trial agreed with the previous run on all 55 named
cases and the delivery controls. None of 30 printed homes or 24 groups
with stop errors remained. Ruff and strict Pyright passed. During
each live and offline check the same 3,967 regular files in the launcher
and communication plugin stayed fixed, excluding target and .ruff_cache.
The two timing checks also covered the local service script and both
executables. They agreed request by request and event by event.

**Automatic compaction control.** A [local usage signal](../../launcher/docs/skill-discovery-design-evidence.md#automatic-compaction-with-a-simulated-provider)
reached the interval that the manual command missed. The low count
preserved the original start, prompt and write markers. Both high
count runs delivered only the pending write and new start markers
in order. The correction completed once without another prompt.
The inputs in the same digest scope, including the replacement
service script, stayed fixed. This gives a way to isolate timing
without spending plan usage. Using this check to satisfy part of
the live requirement would change acceptance and needs the owner.

**Compaction timing decision.** The owner replied “approved” to
“accepting the simulated compaction timing test while retaining real
subscription tests for the remaining behaviour.” Apply that decision
only to the timing of automatic compaction, the pending write and the
continuation without a human prompt. Check an idle manual summary,
fresh context, resource reads and steering on the real connection.
This decision does not authorise account usage or private tracing.

**Verification of the split.** The old checker rejected the new idle
summary order. With the revised checker all 55 route cases matched
the preceding run. Only the two compaction questions changed in the
delivery controls. A separate Mini check confirmed that the first
request after an idle summary carried exactly the fresh start and new
prompt markers. The timing task failed as intended when both cases
reported low usage. After restoring the high count it passed both
cases twice. Ruff and strict Pyright passed on all five scripts.

The offline trial held 3,968 regular launcher and communication plugin
files fixed, excluding target and .ruff_cache. Each timing run also
hashed the two executables. The idle check included its temporary
script as well. No printed home or reported process group remained
from the successful runs. The next subscription trial still needs
its own usage approval.

**Revised live sequence.** The owner replied “yes” to one further
Astra trial at high effort including auxiliary requests and the same
private checks. Use the approved local timing result, keep paid
fallback off and distinguish aggregate usage from individual receipts.
Allow one fresh connection. Stop at the first other discrepancy.

**Directory read before writing.** The read decision chose amber.
On the write decision Astra tried to read `.` before adding
`denied.txt`. Both operations returned `permission.rejected`.
The sender received both errors and the final choice was denied.
Ravel rejected the stream. The extra error defeats attribution of
that rejection to the write alone. Stop before Mini. Retain the
earlier isolated write evidence separately. Make the requested
single tool call explicit and keep the permission rules unchanged.
Allow a separately approved Mini-only run for missing observations.
It must retain both no-skill histories and all delivery checks and
can never report a full pass.

**Focused repeat.** `OPENCODE_TRIAL_MINI_ONLY` must match the
approved model. Keep the default sequence intact. A focused report
names the omitted scope, includes the dash, slash and delivery
observations and always leaves the full result unproved. This
option does not grant consent or change the acceptance criteria.
With a fresh home the operator must count the new no-skill requests
before identifying the first delivery call.

Mini 2.5.1 defaults to [Down for the child list](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/config/keybind.ts#L135-L140)
and [Return to select, Ctrl+D to interrupt](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/config/keybind.ts#L251-L254).
Confirm the running child view first. The [submit action](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/mini/footer.prompt.tsx#L1343-L1375)
defaults to steering. Use [Ctrl+X](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/config/keybind.ts#L41)
then [Return to queue](https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/config/keybind.ts#L202).
These are source checks only. Verify the actual admission order.

**Verification after the two denials.** The [account evidence](../../launcher/docs/skill-discovery-design-evidence.md#two-denials-in-the-astra-write-decision)
records seven requests and the receipt failure. Both local replays
reached the same rejection. The old driver ignored a mismatched
Mini-only selection. The revised driver refused it before login
and kept the matching run partial. All 55 previous route cases and
delivery controls agreed by name. The two new cases passed. None
of 31 printed homes or 27 groups with stop errors remained. Ruff
and strict Pyright passed. The live and offline runs held the
3,968 launcher and communication files fixed within each run,
excluding target and .ruff_cache. The local comparison also hashed
the replay script and both executables. No further use is approved.

**Interactive-only approval.** The owner replied “yes” to one
interactive-only Astra trial at high effort, including auxiliary
requests and one new connection under the same subscription-only
conditions. Keep paid fallback off, check the sender privately,
record the aggregate billing limitation and stop on the first
other discrepancy. Skip both headless decisions.

**Same-job resume unavailable.** The focused run reached six
delivery turns. I checked 30 hook events, the exact replies and
the marker sequences in all 53 delivery requests. Both no-skill
sessions preceded these. The command menu returned no match for
resume. The session list shortcut did not open a picker. Slash
completion showed no session resume command. Mini resolves a prior
history at launch. Stop before sending Resume or Clear. A new job,
a new session or a screen redraw cannot stand in for these two
observations. Keep them open for the owner's decision.

**Interactive evidence.** The [focused report](../../launcher/docs/skill-discovery-design-evidence.md#interactive-astra-trial-on-14-december-2026)
accounts for 59 outgoing Astra requests at high effort, with 58 HTTP
200 responses and an interrupted child. The queued message appeared
after the hold. The transient inbox row was not captured. The
subscription view showed seven enabled entries, no credit movement
and no paid fallback. Per-request billing remains unproved. The
private report includes the scope and all requests. The 3,968 regular
files under launcher and the communication plugin, excluding target
and .ruff_cache, matched before and after the trial. The temporary
home, private plugin and all three groups with stop errors were gone.
No further usage is approved. Resolve the [two missing Mini controls](../../launcher/docs/skill-discovery-design-evidence.md#resume-and-clear-in-mini-251)
before further account trials. Keep direct Claude Code and Codex.

**Mini acceptance decision.** The owner replied “yes” to “accepting
these as documented OpenCode limitations, retaining the existing
offline checks, and proceeding to Claude and Kimi trials.” For Mini
2.5.1 end live delivery after Queued. Keep same-job resume and
in-place clear in the offline checks. Report the two limitations
separately from live observations. Reassess them on an upgrade.
This changes acceptance only. It grants no account usage or private
Claude Code trace permission.

**Six-turn verification.** Before the change the trial still asked
the operator to certify resume. After the change the normal fixture
completed with 30 events. The extended fixture checked all 38 events
and the two additional sender samples. It rejected reused session IDs,
a changed ID on clear, wrong sources, incorrect replies, missing or
duplicated events and stale markers. The live audit rejected the extra
events. The other 57 cases agreed with their previous outcomes by
name. Ruff and strict Pyright passed on all five scripts. Both timing
cases passed in the pinned Mini with a local service.

The offline task held 3,968 regular files fixed under launcher and
the communication plugin, excluding target and .ruff_cache. The
timing task also hashed the two executables. No printed home or
reported process group remained from either run.

**Next accounts.** Without a login the pinned tools accepted the
title profiles for `claude-agent/opus#high` and both regional Kimi
K3.1 Pro routes at default effort. A synthetic key exposed the two
Kimi listings. These checks establish neither entitlement nor receipt.
Seek approval for the named accounts and separate permission for
private evidence at the local Claude Code sender before use.

**Claude approval.** The owner replied “1. yes 1. yes 3. not sure”
to one subscription-only Claude Opus trial at high effort including
auxiliary requests, separate permission to observe outgoing requests
privately at the isolated Claude Code process, and the Kimi trial
and region question. Apply the two affirmative answers to Claude.
Keep Kimi usage pending. Do not use paid fallback.

**Claude Agent startup.** The isolated launch needs two steps after
Claude Code sign-in. Register the external Claude Agent connection in
OpenCode and wait for the selected model in its asynchronously saved
catalog. A new home with neither step returned `provider.no-route`.
Registration alone still left the model unavailable. Keep the
password and loopback server local to the catalog check. Close it
before starting either decision. Compare both the external connection
and the Claude Code login throughout. The first failing fixture had
reached the decision with an unchecked connection.

**Usage check.** The Claude page exposed weekly usage and invoices.
Usage credits were on, auto-reload off and no prepaid balance was
available. No settings changed. Ask about temporarily disabling the
fallback and accepting aggregate evidence separately. No live login
or request yet. An open kimi.com page alone cannot identify the
membership route.

**Claude usage decision.** “Yes, turn it off temporarily and restore
it” applies to the Usage credits switch for the trial. Keep automatic
reload off and buy nothing. “Yes, accept aggregate evidence for
Claude” permits the private sender trace and aggregate plan checks
if individual receipts are unavailable. Mark per-request billing
unproved. Stop on any other discrepancy. Neither answer covers Kimi.

**Connection and billing checks.** The offline task passed 64 named
cases plus the delivery controls. The 58 prior cases and delivery
controls matched by name. A wrong connection method, nonlocal server
and failed catalog query stopped startup. Three checks covered the
Claude aggregate exception, missing approval and wrong model. No
printed home or reported process group remained. The 3,968 files in
the prior digest scope matched. Ruff and strict Pyright passed.
The separate loopback decision run held the same inputs, both
programs, Ravel and the temporary probe fixed. All six request bodies
matched their responses through the trace index. See the
[local evidence](../../launcher/docs/skill-discovery-design-evidence.md#claude-agent-with-a-local-test-service).

**Claude login attempt.** The browser confirmed authorization but
the isolated Claude Code CLI reported login failure. The driver
returned `login` and removed its home before disclosing its path.
This prevented a targeted Keychain check. The ordinary login still
reported the plan. The web account showed a new Claude Code sign-in
at 16:50 Melbourne time. No model request ran and the credit settings
and displayed balance stayed unchanged. Ask before a second sign-in.

**Login diagnostics.** With a failed Claude Code sign-in the
substitute first returned the undifferentiated `login` result. The
driver now prints the private home before login and pauses on
`claude-login` before logout. The new control saw the private home,
no OpenCode sign-in or run, and cleanup. All 65 earlier checks
matched by name. The 3,968 files in scope stayed unchanged. No
printed home or reported process group remained. Ruff and strict
Pyright passed. The local service rerun matched the six earlier
requests and replies by role, model, effort and tool outcome.

**Claude retry.** “Claude is logged in in my browser, try again”
authorizes a second disposable sign-in with the improved diagnostics.
Keep the one Claude trial, private trace, aggregate billing caveat and
temporary credit switch conditions. Kimi remains pending.

**Claude subscription result.** The second login worked. Claude
Code reported the same account, organization, plan type and provider
as the usual login. The isolated store was a mode 0600 file with
one link. The first read selected the right word. OpenCode's title,
read and continuation used Opus 5.5 at high effort. Each Claude Code
session also generated its own title with Haiku 5.5 at medium effort.
Stop before the write. The trace had five request and response pairs.
The driver rejected the first mismatch before adding a report row.
The trial home disappeared and its expected Keychain service was
absent. The ordinary CLI remained signed in. All 3,971 files in the
trial digest matched. Usage credits were off during the check. After
an initial error Claude confirmed restoration. The displayed balance
and monthly spend were unchanged. Individual billing is unproved.

**Title control.** The first synthetic probe included
`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`. With it removed,
Claude Code sent two extra session title requests at medium effort
to the loopback service. It resolved the local alias differently
from the plan. Test the setting explicitly only on the Claude Code
process that OpenCode starts. Preserve the normal login and check
OpenCode's own title, the primary call and the continuation separately.

**Paired title result.** Changing only that environment setting in
the local probe removed four automatic titles across the read and
write. Each of the six remaining requests matched by role, model,
effort and tool outcome. The two sets of 3,972 digests matched
before and after each run. The local service routed the automatic
titles to Opus, so it did not reproduce the subscription's choice
of Haiku. The [evidence](../../launcher/docs/skill-discovery-design-evidence.md#claude-code-session-titles)
distinguishes these results. The new offline wrapper check failed
before the fix. The correction changes no ordinary launch.

**Wrapper verification.** The 65 cases and delivery controls agreed
by name with the previous run. The 3,968 launcher and communication
files stayed fixed. None of the 43 printed homes or 33 reported
process groups remained. Ruff and strict Pyright passed. A new
real trial with the title correction requires a separate approval.

**Corrected Claude trial.** The owner replied “yes” to one further
Claude trial with the title fix. Keep Opus high, the approved private
trace and auxiliary requests, disabled credit fallback during usage,
restoration afterward and the aggregate billing qualification. Stop
on any other discrepancy.

**Claude effort result.** The corrected subscription trial sent
nine requests and received nine responses, all Opus 5.5. All three
OpenCode titles, both decision tool calls, both continuations and
the first dash input used high effort. There were no Claude Code
automatic titles. The read selected the right word. The sole write
received `permission.rejected` and the decision was rejected. Mini
echoed the dash prompt. Its next turn used medium effort for
`SECOND`. OpenCode stored a switch from Opus high to Opus with no
variant between those turns. Stop before slash and delivery.
The driver reported `effort`. After logout the trial home and
expected Keychain item were absent. The normal login worked and
3,971 digests matched. Claude confirmed usage credits were back on
after errors restoring them. Auto-reload stayed off. The displayed
balance and monthly spend were unchanged. Individual billing remains
unproved. The local service reproduced both the stored switch and
the medium follow-up.

**Claude Mini default.** The owner chose “Yes, use the matching
trial default” and “Yes, one interactive-only trial”. Apply the
requested effort as the Claude Agent provider default for Mini in
the disposable home. Preserve the explicit variant and the observed
loss of that variant. Skip the two passed decisions. Keep the same
Opus high, private trace, auxiliary request, aggregate billing and
temporary credit switch conditions. Stop on any other discrepancy.

**Interactive default checks.** The new simulated Mini-only case
failed before the default was added. It passed with the provider
default present only during Claude Mini, including the skill session.
The other 66 checks matched their previous results by name. Ruff and
strict Pyright passed. The 3,968 files in scope stayed fixed. No
printed home or reported process group remained. Each of the two
pinned Mini probes held 3,972 inputs fixed. Both first prompts,
titles and follow-ups reached the local provider at high effort.
Mini still recorded the switch to default on the second turn.

**Interactive-only sign-in.** Browser authorization succeeded, but
Claude Code could not save the login. The default Keychain reported
unlocked, readable and writable. Both private directories were
writable. The CLI reported no private login and neither the expected
Keychain item nor a credentials file was present. The reason for the
failure is unknown. The driver stopped at `claude-login` with no
model requests. The private home was removed. All 3,971 digests
matched. The normal login worked, the browser listed a new 23:30
Claude Code sign-in, and credit settings, balance and monthly spend
were unchanged. Ask before another sign-in. Do not revoke account
entries without permission.

**Bounded sign-in retry.** The owner answered “yes” to up to two
isolated sign-in attempts for the single interactive-only Claude
trial. Each failed attempt can leave an account entry. Stop retrying
at the first successful login. Stop the trial on any other discrepancy.

**Both retries stopped at login.** Each browser authorization
succeeded. Claude Code 2.1.322 reported that it could not save the
login. Each private status check showed no login. Neither store
contained a credential. Both reports say `claude-login` in the
`mini-only` scope. No prompt ran. Both private homes disappeared,
the expected Keychain items were absent and 3,971 digests matched
for each run. The ordinary login still worked. The account showed
new sign-ins at 23:41 and 23:42 on 14 December in Melbourne. Leave
those entries alone. Usage credits stayed on, auto-reload stayed
off and the displayed balance and monthly spend stayed fixed.
The sign-in allowance is exhausted. Keep the interactive result
open. The same local login would also be needed to test a Pi bridge
that invokes Claude Code.

**Kimi account check.** The [console linked from the Kimi guide](https://www.kimi.ai/code/console)
and the existing kimi.com tab both offered login. Neither identified
the owner's membership. No login, key creation or model use took
place. Confirm the membership route before selecting the provider.

**Claude login priority.** The owner said the login problem “can
be solved and *must* be solved” and “Spending sign-ins is not an
issue”. Continue focused isolated sign-in diagnostics. Preserve
the usual login. Keep the single interactive-only trial and its
existing usage limits. Do not start a Kimi trial.

**Private Keychain.** The owner said “I’ll complete them myself”
for browser challenges and “I am perfectly happy with it using my
usual files”. No shared files were needed. Varying only HOME showed
that the ordinary shell's Keychain status did not describe the
temporary home. The [paired checks](../../launcher/docs/skill-discovery-design-evidence.md#claude-code-login-in-a-disposable-macos-home)
failed without a default and succeeded with a new private default.
The reason the credential file occasionally worked is unknown.
Keep login, logout and deletion within the private home. The original
login worked afterward.

**Mac verification.** The simulated Claude login and logout failed
the new default Keychain check before the fix. Afterward all 67
results matched by name. The 3,968 file digests matched. None of the
44 printed homes or 36 reported process groups remained. A separate
interruption check removed the temporary Keychain. Ruff format, Ruff
check and strict Pyright passed on the five OpenCode scripts.

**Usage credits stay off.** After the trial the owner said “I never
want usage credits on” and “so you can leave that alone for testing”.
This replaces the earlier instruction to restore them. Leave Usage
credits and auto-reload off. Check both without changing either.

**Claude Mini and delivery.** With the private Keychain the real
driver signed in to the matching plan. Both Mini sessions passed.
All twelve outgoing calls matched Opus 5.5 at high effort, including
the three titles. The first delivery call lacked the applied system
instructions and the startup and prompt markers. The record read
returned the system marker only as tool data. The after-write marker
was also absent. Stop before answering the revised question. The
report is unproved. The 3,971 digests matched, the private home and
three process groups were gone, and the ordinary login worked. No
individual receipts were available. Balance and monthly spend stayed
fixed. Credits were off during use, briefly restored and turned off
again under the new instruction. No more model usage is approved.

**Delivery repair and approval.** The same missing system text
appeared against a local test service. Supplying Ravel's additions
to the Claude Agent instruction field restored the selection. While
Claude was waiting for a tool, the write context still arrived one
request late. A separate message in the outgoing request brought
it forward to the tool response. The owner answered “Yes, run one
interactive trial” after the tests pass. Repeat both short Mini
sessions and the delivery checks on Opus 5.5 high, including titles,
delegates and summary. Use the same private trace and aggregate
billing checks. Leave credits off. Stop at the first discrepancy.

**Adapter regression checks.** The new Claude fixture failed with
only the prior provider instructions. The new edit fixture then
failed with late context. After both repairs, 943 workspace tests
passed and 49 skipped, including a pass on all 21 adapter tests.
All 67 offline driver results matched by name. None of the 44
temporary homes or 36 reported process groups remained. The 3,968
launcher and plugin files matched across the suites. The local Mini
timing check passed both cases with 3,971 inputs fixed, including
the launchers. See the [sender evidence](../../launcher/docs/skill-discovery-design-evidence.md#claude-agent-skill-delivery-on-15-december-2026)
for the separate loopback Claude write and correction.

**Confusing unlock prompt.** During the next sign-in the owner asked
if the login prompt belonged to a different Keychain. It almost
certainly did. Both files were called `login.keychain-db`. The
private one was locked, the ordinary one was unlocked, and macOS
requested an unlock when sign-in failed to save. The log did not
identify a path. The private default locked after five idle minutes.
The sign-in took over ten minutes. No model ran. I removed the locked
private Keychain before logout to avoid another prompt. This masked
the login failure in the report. The home and process group were gone
and 3,971 file digests matched. Keep the ordinary Keychain untouched.
Give the disposable one a distinct name and warn the operator before
login. The trial needs no Mac password.

**Use existing logins.** The owner clarified “It should be about
orchestrating their *existing* harnesses/agents with *existing*
logins”. This supersedes the disposable Keychain plan and the
instruction to repeat browser sign-in for each trial. The owner
already permits use of the usual files. Keep the test workspace,
trace and Ravel settings private. Do not request a password, sign in
or log out on the owner's behalf. A connection that requires new
authentication stays unproved. Keep all limits on model use.
The owner allows a login requirement only if the user's login
expired or the user has never signed in. Missing integration setup,
an inaccessible store or unverifiable status is a separate error.

**Existing session preflight.** Claude Code 2.1.322 returned
signed out with the ordinary home alone. Restoring just `USER`
recovered the same account. Check both in the Claude child, with
the private trace in that wrapper only. The actual OpenCode 2.5.1
driver reached the pre-request check without a password, Keychain
creation or browser flow. Selecting unknown stopped it with no
model use. The ordinary account, default Keychain, login Keychain
and search list matched afterward. The private root was gone.
Use OpenCode's own data directory on the other routes. It owns
the connection and can retain trial history there. Keep the
Ravel home and test settings separate.

**Ordinary launch controls.** The real launcher passed the caller's
`HOME`, `USER`, `CLAUDE_CONFIG_DIR`, `CODEX_HOME` and `XDG_DATA_HOME`
unchanged to all six substitutes. I checked an interactive launch
and a decision for each of Claude Code, Codex and OpenCode. These
were synthetic profiles. The tests checked inheritance only.

**Other existing connections.** The native OpenCode data directory
also contains its database, logs and repositories. The first check
stopped on that layout. Check each path explicitly. The installed
program then reported no saved connection for OpenAI or either
regional Kimi Code plan in its connection list. No secrets were
exported. This cannot establish the status of Codex or Kimi outside
OpenCode. Keep the previous Astra evidence separate. No new sign-in,
Kimi usage or further OpenAI usage is approved.

**Verification of login reuse.** The stand-ins failed when the
driver created a Keychain, dropped `USER` or rejected the ordinary
OpenCode database path. The final offline task passed all 71 cases.
Compared by name with the preceding 70, only the new wrong-database
case differed. The 3,968 launcher and communication plugin file
digests matched. None of the 44 printed temporary homes or 36
reported process groups remained. Ruff formatting and lint and
strict Pyright passed for the five OpenCode scripts. The final
installed Claude preflight again reached the pre-request prompt
with the same account. The real interactive run still needs the
current aggregate spending check. The browser was in use and the
usage view could not be read. Leave both credit controls off.

**Existing Claude login trial.** The owner brought the Usage page
forward. Both credit controls were off. The existing plan worked
without sign-in. All 17 requests and replies used Opus 5.5 high.
Both Mini inputs and both follow-ups passed. The first delivery
request had the system marker, startup and prompt context. The
successful write marker arrived with the tool result and persisted
once across both turns. The withheld question, revised answer and
both corrections reached the sender. The second prompt ended in
`Quiet.` and Claude returned `Quiet.`. Both the trace and reply hook
preserved that period. The required answer was `Quiet`. Stop before
the first child. Keep the strict comparison and clarify the input.
Balance and monthly spend stayed at zero. Per-call billing remains
unproved. All 3,971 digests matched. macOS reported EPERM on stop
attempts, but the three groups and the temporary home were gone.
The ordinary login remained active. This used the approved trial.

**Bound the proposed repeat.** The new delivery-only control failed
when the driver still attempted the decisions. It now checks one
Mini session, with the same provider default and the full delivery
history. The checker rejects the actual `Quiet.` in both fields.
The operator prompt now requests no punctuation explicitly. All
74 offline cases passed. Only delivery-only, conflicting scopes and
the wrong delivery approval were new against the 71 prior results.
All 3,968 launcher and communication plugin file digests matched.
None of the 45 printed private homes or 37 reported process groups
remained. Formatting, lint and strict Pyright passed. A real repeat
needs a separate usage decision. Keep the earlier evidence and the
open delivery checks apart.

**Delivery-only approval.** The owner replied “approved” to one
six-turn Claude delivery trial after the tests passed. Skip both
decisions and the no-skill Mini sessions. Use the existing Claude
Code plan with Opus 5.5 high, the same title, delegates and summary,
the private sender trace and aggregate spending checks. Keep credits
off. Stop at the first discrepancy.

**Delivery-only preflight.** The same 3,968 inputs matched the
offline run. OpenCode 2.5.1 and Claude Code 2.1.322 reached the
delivery-only readiness question with the existing plan. I stopped
there while browser access was unavailable. The private home was
removed and the ordinary account and Keychain settings still matched.
No model request ran. The usage approval remains available pending
the current credit, auto-reload, balance and monthly spending check.

**Spending check.** The owner replied “confirmed. the browser (dia)
should be available” to the check of both switches off, zero
available and zero spent this month. Proceed with the approved
delivery-only run. Check the aggregate amounts again afterward.

**Delivery-only result.** All 24 requests and responses used
Opus 5.5 high. The driver skipped the earlier decisions and
no-skill sessions. The clarified Quiet turn passed. Both General
delegates independently read all five files with distinct markers.
The first returned Cedar and the second Maple. During the first
wait Claude sent one U+200B (zero-width space) as a text part.
The hook preserved it before Waiting and Returned. The writing log
also counted it. The two-word comparison rejected the extra part.
The correction contained Checking and Corrected. I stopped before
cancellation. No further model use is approved. Keep the exact
sequence check. Compare the first wait to the sender independently
so an inserted or dropped text part still fails.

The ordinary login worked after cleanup. The 3,971 input digests
matched. The temporary home and process group were gone despite
EPERM on stop attempts. Browser control could not connect to Dia.
I used unknown for the account evidence pending the owner's final
spending check. The report is unproved.

**Verify the first wait against the sender.** The delivery-only
simulation reproduced the rejection with U+200B before Waiting
and Returned. The checker now asks for the sender observation.
It accepts that single part only at the first wait and checks
the writing log too. Unknown evidence, missing or extra parts,
other characters and a wrong log count failed as expected. The
adapter did not change for this case. Ruff format, lint and strict
Pyright passed for the five scripts. All 74 offline cases passed
with the same named outcomes as the prior run. The 3,968 launcher
and communication plugin file digests matched. None of the 45
printed private homes or 37 reported process groups remained.
This check does not complete the interrupted live trial.

**One further Claude delivery trial.** Asked whether the switches
remained off with zero balance and spend, and whether to repeat
the six-turn check once, the owner said “yes, claude usage credits
and reload are off. Yes, do the repeat.” Use this confirmation
for the aggregate check. The owner named the switches explicitly.
I could not read the amounts independently in Dia. Keep the
original incomplete report. Use the same existing plan, model,
effort, auxiliary requests and private trace. Stop on the first
discrepancy and check usage again after the run.

**Repeat through steering.** With the existing Claude Code login
and trial-only high default, all 40 requests selected Opus 5.5 high.
The 39 responses matched. One title, one summary, 33 parent and
five delegate requests account for the trace. The third delegate
was interrupted with its only request outstanding. Both previous
delegates read the five files independently. The first wait had
no text. The second wait and wake yielded Waiting and Returned.
Cancellation left the parent text Cancelling and no child answer.
The idle summary succeeded. Its next request had a fresh start
and prompt in the system instructions. No old trial markers remained.

The temporary observer checked only messages at first and missed
those two system markers. Claude grouped the write and all five
reads in one response. Their results reached the sender together,
before any opportunity to steer during the reads. The first request
after the write had the expected marker and no visible answer.
The next asked for visible output and Claude said Checking again.
The steer joined the correction. The sender and the hook agreed
on Checking, Checking, Steered. Keep the exact two-part requirement.
I withheld the queued input and ended Mini. This used the approved
repeat. Require separate write and read requests in the operator
instructions. Inspect both system and message context before steering.

**Cleanup and timing check.** macOS reported EPERM twice on exit.
The group, private home and traces were gone. The ordinary Claude
login remained active. All 3,971 digests matched across the launcher,
communication plugin and the three programs. The browser service
could not reach Dia. I entered unknown for usage. The redacted
report is unproved. No further real requests are approved.

The new late-steering control showed that the prior driver could
record matched context and accept the steering and queue answers
without checking the time of submission. Require an independent
answer about steering during the rereads. Keep the exact text
check and cover the observed duplicate Checking in the fault cases.

**Offline verification of steering.** All 75 cases passed. Compared
by name with the prior 74, the differences were the new late
submission case and the corresponding check in the fault list.
The repeated Checking failed the text comparison as required.
All 3,968 launcher and communication plugin digests matched.
None of the 46 printed temporary homes or 38 reported process
groups remained. Ruff format, lint and strict Pyright passed for
the five scripts. Synthetic traces with the start and prompt in
the system instructions distinguished a steer during the rereads
from one after all five. This supplies no further account evidence.

**Repeat with separate reads.** The owner replied “1. yes. 2
approve.” to the post-run check of both switches off, zero balance
and zero monthly spend, and approval for one more delivery-only
trial under the same conditions. Retain aggregate evidence and
keep per-request billing unproved. Use the revised instructions
on the existing Claude Code plan, with the private sender trace,
Opus 5.5 high, title, delegates and summary. Keep both switches
off. Stop at the first discrepancy.

**Third delegate received another task.** On 16 December I used the
approved Claude delivery repeat. The existing Claude Code account
matched the browser account. The browser called the plan Ultra and
the CLI reported Max 20x. All 31 requests selected Opus 5.5 high.
The sender recorded one title, 24 other parent calls and two calls
per child. The 30 responses matched. The first two Explore delegates
read all five files. The sender and hook agreed on U+200B, Waiting
and Returned. On the fourth turn Mini showed the interruption.
The parent also sent the third delegate a new task on the same
session ID. Its instruction asked for Stopped. The sender returned
Stopped and the hook reported it. The parent sent Cancelling and
two U+200B parts. I ended Mini before compaction. The report lists
all calls and remains unproved.

Both credit switches stayed off. The refreshed balance and monthly
spend were zero. Billing per request remains unproved. The ordinary
login matched after cleanup. Despite EPERM the process groups,
trial home and private trace disappeared. The 3,971 digests matched
for the launcher, communication plugin and three programs. The
75 offline checks and both local timing cases passed before use.
No further model use is approved.

**Keep cancellation with the operator.** The old prompt left who
cancels unspecified. State that only the operator interrupts the
child. Require one launch and no follow-up to that delegate in the
sender trace. Keep the strict checks on the child and parent replies.

**Other connections on 16 December.** The pinned OpenCode connection
list showed no saved OpenAI, Kimi Code, Google AI Plan or OpenRouter
entry. No sign-in or request went to those services. The
[Google pilot](https://aistudio.google.com/docs/google-ai-plan-in-other-apps)
still lists OpenCode through 9 January 2027 for the personal Ultra
subscriber or paying family manager. Unpaid service terms apply.
Google may use prompts, code, tool calls and responses for improvement.
The owner's eligibility and acceptance remain unknown.

**Operator-only cancellation repeat.** The owner chose “Approve one
delivery-only repeat” after the checks pass. Repeat all six turns
with the existing Claude plan, Opus 5.5 high, title, delegates,
summary, private sender trace and aggregate spending checks. Keep
usage credits and auto-reload off. Stop at the first discrepancy.

**Kimi membership.** The owner selected “Global Kimi Code plan” and
clarified “I have a kimi code plan”. Use the global connection for
the membership check. This identifies the plan. It gives no approval
for sign-in or usage.

**Verification before the repeat.** The simulated second instruction
first passed the context check. The new operator question then rejected
it. One concurrent run timed out after 15 seconds in the simulated
reply hook. I kept the timeout and ran the suites separately. All
943 launcher tests passed with 49 skipped. Ruff flagged the implicit
exit-status handling in the login check. I made it explicit. Ruff
format, lint and strict Pyright then passed for all five scripts.
All 76 offline checks passed. Only the new case and the checks list
differed from the previous 75. No printed home or reported group
remained. Both local timing cases passed. The 3,971 input digests
matched across the final checks and the repeat.

**One cancellation, no follow-up.** The approved repeat used the same
account. The 29 requests and 28 responses all named Opus 5.5.
Each request used high effort. The sender showed one title, 23 other
parent calls and five child calls. Both General delegates read all
five files, returning Cedar and Maple. The first wait had one U+200B.
The third General delegate had one request outstanding at interruption.
There was no second instruction or child reply. The parent sent
Cancelling and one U+200B. The hook and writing log preserved both
parts. Checking, a read and Corrected followed. Stop before compaction
because the checker expects only Cancelling. No further usage is
approved. Both credit controls stayed off with zero balance and spend.
The unproved report accounts for every request. The ordinary login
matched after cleanup. The private home and both groups were gone
despite EPERM.

**Sender evidence after Cancelling.** Check that silent part separately
from the first wait. Require exactly the observed parts and position,
the final reply and the matching log count. Retain the single launch
and no-answer requirements. Never infer sender evidence from the hook.

**Cancellation replay.** The substitute reproduced the reply failure
with one U+200B part in each of the two positions. The revised checker
matched the sender observations, rejected unknown evidence, missing,
extra or displaced parts, a different character, a wrong final reply
and a missing log entry. All 76 offline outcomes matched by name.
None of the 47 printed homes or 39 reported groups remained.
Both local timing cases passed again. Ruff format, lint and strict
Pyright passed for the five scripts. All 3,971 digests matched.
The live report remains unproved. Another Claude delivery-only run
requires fresh approval.

**Global Kimi setup.** The [membership guide for OpenCode](https://www.kimi.com/code/docs/en/third-party-tools/opencode.html)
calls for a Kimi For Coding key in OpenCode. Check the plan's K3.1 Pro
quota. Use the global provider. Keep the key with the owner and the
harness. No key was read or created.

**Repeat and prepare the Kimi prompt.** The owner said “Yes, repeat
that trial, and prepare a kimi credential prompt”. Run one Claude
delivery-only repeat on the same terms, including the two independent
sender observations. Stop on the first discrepancy. Open the Global
Kimi Code prompt in a separate Rex pane for the owner to enter the
membership key directly. No Kimi model usage is authorised.

**Repeat through manual compaction.** Both General delegates read the
five files. The third had one unanswered request and no follow-up.
The first wait and the response after Cancelling had no text parts.
The hook preserved Waiting and Returned, then Cancelling on the next
turn. All four turns had one correction with a read. The summary
finished and the next request carried fresh start and prompt markers.

The first difference was in the model's response. It paired Compact
with a file search, wrote pending.txt and read all five files before
the block. It then sent Compact again. The hook received both texts.
The correction reread the existing file and the five sources. No steer
or queue was sent. The sender recorded 48 high-effort Opus 5.5 calls
including the title, summary and five delegate calls. All 47 responses
named Opus 5.5. No further Claude run is approved.

**Charge and cleanup checks.** Both credit controls stayed off.
The refreshed amounts were zero. The report includes all 48 calls
and leaves individual billing and the full prompt check unproved.
The login matched, and neither process group nor the private home
remained after the stop warnings. All 3,971 input digests matched.

**Give the work only in the correction.** The old fifth input gave
the write instructions in advance. Even the ordinary holds mentioned
pending.txt and could feed that detail to the summary. The new offline
assertion caught that disclosure on the first hold. Give the model
only the Compact request and require no tools with that text. Assign
the write and rereads in the hold for Compact alone. Keep the same
sequence and exact evidence requirements.

**Offline correction check.** All 76 named outcomes matched the
previous run. The real hook with the substitute delivered the ordinary
read instruction on Blue and the other ordinary replies. Only Compact
received the pending write instruction. The 47 temporary homes and
39 reported process groups were gone. The five scripts passed Ruff
format, Ruff lint and strict Pyright. All 3,971 digests matched.

**Kimi sign-in.** The owner said “I am logged in to kimi via my google
account”. OpenCode still listed no Global Kimi Code connection. The
owner can enter a membership key in the separate harness prompt.
Check [Extra Usage](https://www.kimi.com/code/docs/en/kimi-code/membership.html)
before spending quota. It can switch automatically to a paid balance.

**Verification after separating the instructions.** The launcher
suite passed the same 943 named tests with 49 skipped. Both local
Mini checks passed. The ordinary continuation kept the write context.
With automatic compaction the continuation had the write and fresh
start without another prompt. Neither reported group remained after
the stop warnings. All 3,971 input digests matched across the offline
suite, launcher suite and timing runs. No subscription request used
the revised instructions.

**Global connection saved.** After the owner entered the key, OpenCode
listed one Global Kimi Code connection. It passed the driver's local
credential checks. The catalogue listed `kimi-code-plan-global/k3.1-pro`.
No model request ran. Entitlement, paid fallback and approval for the
live trial remain open.

**Kimi trial approval.** The owner answered “yes” to one full Kimi
trial using membership quota only. Use the saved Global plan for
K3.1 Pro at default effort, including both decisions, both plain
sessions, the six delivery turns and auxiliary requests. Check Extra
Usage is off, private sender evidence and service records first.
Stop on the first discrepancy. This does not approve paid usage.

**Kimi read decision on 16 December.** The signed-in Moderato plan
listed K3.1 Pro and Extra Usage disabled. A temporary OpenCode HTTP
observer first distinguished a local primary and title response.
The live primary request contained the exact question. Its continuation
carried the successful read of choice.txt. Ravel selected blue, the
word in the file. Both primary calls used the default with no effort
field. The title used low. Stop before the write decision. The private
sender showed three HTTP 200 responses from api.kimi.ai for K3.1 Pro.
The console gained exactly three matching calls from OpenCode 2.5.1
under the same entry, two in the first second and one four seconds
later. The first pair cannot be distinguished by time. Extra Usage
remained disabled and subscription usage rose. No further live request
is approved.

**Kimi title replay.** The report stopped on effort at the title.
It kept the first accepted row only. The private home disappeared
and the ordinary connection and 3,971 inputs matched after the run.
The console showed 15 model calls after 12, total usage of 0.67%
after 0.65%, and seven-day Code usage of 0.11% after 0%. The three
new calls returned 200. The observer had no matching request ID
header. Keep the timestamp match separate from a per-call price.

With a synthetic key and only a loopback model server, the pinned
program reproduced default for the main call and low for the title.
With the explicit default variant both selected default. Neither
sent a reasoning effort field. Both replays issued a primary and a
title call. The input digests matched. Use the driver's existing
OPENCODE_TRIAL_EFFORT=default for the next Kimi trial. Keep the
strict comparison. The next subscription trial needs approval.

**Operator instructions.** The driver's profile check accepted the
explicit default on the pinned program with a synthetic key. Three
synthetic rows with default passed the read observer. Only the
[operator guide](../../launcher/scripts/opencode-trial.md) and
[design evidence](../../launcher/docs/skill-discovery-design-evidence.md#kimi-code-trial-on-16-december-2026)
changed under launcher. Both private test homes were removed.

**Kimi retry and title preference.** The owner said “yes, although
I'm not so concerned about that (using a lower model for the title),
either for Kimi or any other provider/harness” and asked to retry.
Run one full Global Kimi Code trial with explicit default, membership
quota only. Treat a lower title model or effort as a separate observation
across harnesses. Keep checking the service, account and charges.
This does not relax the checks on primary, summary or delegate calls.

**Record lower title selections.** Before the change the first lower
title effort failed the offline comparison. For all providers in the
OpenCode trial, ask the operator to verify a lower title setting
when the title differs. Record its actual model and effort and mark
that request. Reject a missing confirmation, an account, service or
billing change and a different setting on a summary or main call.
The preference applies across harnesses. This change affects only
the OpenCode trial in this leaf.

**Retry preflight.** All 78 offline cases passed, including the two
new title checks. The earlier 76 matched by name. No printed home or
reported group remained. Ruff, strict Pyright and all 943 selected
launcher tests passed with 49 skipped. Input digests and the ordinary
Global connection matched at the retry. The trial reached the check
before model use with explicit default. Browser access failed after
a reset. The separate Kimi CLI reported no configured provider.
Keep usage pending until Extra Usage and quota can be checked.

**Retry quota check.** The owner confirmed that Extra Usage is off
and membership quota remains. Use the existing approval for one retry.

**Kimi retry read decision.** The real Global K3.1 Pro trial used
the explicit default for both primary calls and the title. None sent
reasoning_effort. The sender showed the exact question, one read of
choice.txt and its result. Ravel selected blue. All three responses
returned 200. The ordinary OpenCode connection matched. The browser
host was unavailable for the usage comparison. Keep the trial at
the first observation prompt pending the three service records.

**Read usage match.** The owner confirmed the three successful
OpenCode calls in Kimi history for the retry. Use that confirmation
with the sender evidence and disabled Extra Usage for the read phase.

**Kimi write decision.** The exact question reached the sender.
K3.1 Pro requested only one write of test to denied.txt. The tool
returned permission.rejected. No file appeared. The model answered
denied and Ravel refused route selection with decision_failed and
invalid_stream. The sender recorded two primary calls and one title
at default effort. All three returned 200. The ordinary connection
matched. The trial remains open at the write usage comparison.

**Write usage match.** The owner confirmed the three successful
K3.1 Pro calls in Kimi history at the time of the denied write.
Continue to the two plain Mini sessions on the same approval.

**Dash prompt.** Mini launched without skills. The first request
preserved the leading dash and snowman. The reply matched the full
line. The next input and reply were SECOND. The two primary calls
and the title used K3.1 Pro at default effort and returned 200.
The ordinary connection matched and the group was gone after the
stop warnings. Browser access still failed. Await the owner's
comparison before sending the slash input.

**Dash usage match and remaining history.** The owner replied
“confirmed” to the three calls and the proposed combined final
history comparison. During the remaining sessions use the single
unchanged membership connection, disabled Extra Usage and Kimi
responses. Keep the final service comparison open for confirmation.

**Slash prompt.** The sender received the exact slash-prefixed line
in the first input. Kimi repeated the line and answered SECOND
separately. Both primary calls and the title returned 200 on the
same Global K3.1 Pro connection at default effort. Extra Usage was
confirmed off before use. Include these calls in the final comparison.

**Kimi delivery stopped at the third turn.** The first two turns
reached Blue and Quiet with their separate tool corrections. Only the
revised question appeared. The successful write supplied one marker.
Each Explore child read both guides and both resources in its own
session and returned its assigned word. The sender started the Maple
child 0.954 seconds before Cedar finished. The parent received Cedar
after it had launched both children and said Waiting. It also read
choice.txt repeatedly while waiting. The journal confirms two starts
before either reply. Keep the ordered test unchanged. Let the pending
correction finish and exit Mini there. No cancellation, summary,
steer or queue on this connection. All 43 calls returned 200 on
Global K3.1 Pro at default effort. The ordinary connection matched
and the process group was empty after the stop warnings. The last
34 calls still need the combined history check.

**Final Kimi usage comparison.** Asked about the last 34 calls
(three slash calls and 31 skill calls) and Extra Usage, the owner
replied “confirmed both calls made and extra usage remained off”.
Record the two groups against the membership. The observer, sender
trace, journal, arguments, choice, successful write and writing log
still matched their digests. Same-second calls cannot be distinguished
by time alone. This comparison does not give a price per request.

**Kimi retry closed.** The report retained all 43 rows on the same
plan at default effort, including five titles and six delegate calls.
The four initial phases recorded receipt. The partial delivery left
the trial unproved as expected. The private home disappeared and all
3,971 input files and the saved connection matched. Comparing the
third turn to the required order showed only the adjacent Cedar reply
and Maple start reversed. Exchanging those entries in memory restored
the expected order with no change in totals. The operator prompt
now requires the parent to end its response and wait for Cedar's
completion notice before starting Maple. No further live use approved.

**Verification after the wait revision.** Only the operator guide
and design evidence changed among the 3,971 inputs. The offline trial
passed and all 78 outcomes matched the earlier run by name. The
inputs stayed fixed. None of the 47 printed homes or 39 reported
process groups remained. The substitutes cannot test how Kimi will
interpret the new wording. A delivery-only repeat needs approval.

**Kimi delivery-only approval.** The owner replied “approved” to
one repeat of just the six skill turns on the same Global K3.1 Pro
plan at default effort, with quota available and Extra Usage off.
Include the title, delegates, summary and private sender trace.
Stop at the first discrepancy and compare usage at the end.

**Kimi repeated the first assignment.** The sender received the
revised prompt verbatim at the wait instruction. OpenCode told
the parent each delegate was working in the background and warned
against duplicate work. The parent requested Cedar from three
distinct Explore delegates before the first completion reached it.
The journal recorded two starts before the first reply. All three
Cedar replies reached the parent. It also launched Maple. I
interrupted the turn and exited Mini. No later input ran. The
interrupt was outside the cancellation exercise. The first two
turns had each completed one tool correction. The reminder and
writing log switched as expected.

The sender recorded 32 outgoing calls on the unchanged connection
at default effort. It received 29 HTTP 200 responses. Two parent
requests and one Maple request had no recorded response. The
process group was gone despite the stop warnings. Keep the outcome
unproved. A prompt alone did not prevent duplicate use. Avoid
another subscription repeat while the delegate launch count is
unbounded.

**Kimi repeat usage.** Asked to compare the 32 sent requests,
29 recorded responses and Extra Usage with the console, the owner
replied “all confirmed”. Record the calls under the same membership
with Extra Usage off. Keep the three missing responses unproved.
The owner did not specify a separate console count or per-call cost.

**Kimi service results and cleanup.** The owner added “Three 499
responses”. The service comparison now accounts for all 32 requests,
with 29 successes and three 499s. The local observer did not capture
the three responses, so individual attribution stays open. The
delivery-only report retained 32 rows under the plan and returned
unproved. The temporary home disappeared. The ordinary connection
and all 3,971 input digests matched.

**Bound delegate use at the trial boundary.** OpenCode 2.5.1
[checks subagent permission](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/tool/plugin/subagent.ts#L102-L116)
before a launch or follow-up. The original trial lacked that rule.
In a private home with a loopback provider, two identical requests
produced two starts before either reply. The single-child assertion
failed. I added an ask rule only to the disposable owner profile.
The same replay paused before each launch. Allow once on the first
and rejection on the second produced one child request, one start
and one reply. The step stopped. Only opencode_trial.py differed
between input lists. Each run's 3,972 digests, including the temporary
local service, matched before and after. Neither run used a login.

A permission delay could hide a premature request. Check the request
time against the parent's receipt of Cedar before allowing Maple.
Do not allow a request that was early even if the first child has
since finished. A permission check cannot guarantee model behaviour.

**Check the launch before counting it.** The new owner permissions
assertion failed without the subagent ask rule. The simulation that
reported an early launch returned unproved without a specific check.
The report now asks whether Mini required approval each time and
whether the parent had already received Cedar when it requested
Maple. The offline history test also exchanges the first reply
and second start without changing totals. Use distinct descriptions
in the two requests so the operator can reject a repeated assignment.

**Local timing with the permission rule.** Both the ordinary and
automatic compaction controls passed with 3,971 fixed inputs. The
first offline suite with the new check rejected the early launch
but timed out on a prompt in the simulated Claude delivery-only
case while the workspace test suite was starting. Rerun separately
without changing the timeout.

**Separate verification after the timeout.** The 79 offline results
matched by name, including the new rejection for an early launch and
the additional operator check. The simulated Claude delivery-only
case completed within its unchanged timeout. All 48 printed homes
and 40 reported groups were gone. Ruff lint, formatting at 100
columns and strict Pyright passed on the five OpenCode scripts.
The launcher workspace passed all 943 selected tests and skipped 49.
The 3,971 inputs matched across the runs and the ordinary Kimi
connection matched. The new permission rule has only local evidence.
Any real repeat requires separate approval.

**Guarded Kimi trial.** The owner answered “approved” to one
six-turn skill trial on Global K3.1 Pro at default effort, with
membership quota available, Extra Usage off, private sender evidence,
title, up to three delegates and summary. Approve each expected
request once. Reject any premature or repeated assignment and stop
at the first discrepancy. Compare usage once at the end.

**Guarded Kimi result.** The disposable owner profile asked before
both requested launches. Blue and Quiet each reached one tool
correction. Only the revised question appeared, the permitted write
added one marker, and the writing reminder returned on the third
turn. I allowed the General delegate described as Cedar once. I
rejected Maple as soon as the premature request was clear. The
parent response requesting Maple ended 18.424 seconds before the
Cedar response ended. The parent had received only the background
acknowledgement. Cedar independently read all five files and returned
Cedar. The journal and sender each show one child. No Maple session
started.

Mini displayed Step interrupted. The completion of Cedar triggered
a further parent request containing the failed Maple tool result
and the Cedar notice during exit. The sender saw 20 HTTP 200 statuses
and 19 stream completions. All calls used Global K3.1 Pro at default
effort. There was one title, 15 parent calls and four Cedar calls.
The saved connection matched and the process group was gone after
the stop warnings. No later exercise ran. The permission check can
prevent a second child but cannot ensure the parent waits or prevent
a wake-up by an existing child. Keep the ordered wait unproved.

**Guarded service comparison.** The owner replied “confirmed, with
4 x 499 replies. However we do need to make this work reliably”.
Record the confirmed membership usage and disabled Extra Usage.
Four service results were 499 despite 20 local HTTP 200 response
headers. These observations are from different stages. Do not infer
which calls ended with a 499 or whether a particular one consumed
quota. Keep the trial unproved. The next repair needs to address
ordering independently of prompt compliance.

**Wait at the first tool boundary.** In an isolated local Mini
a delayed child exposed a parent request after the launch acknowledgement
but before the completion notice. The ordering assertion failed.
In a disposable plugin I awaited OpenCode's experimental session wait
on the child ID returned by the first subagent tool. The next parent
request carried the native background result. The local assertion
passed. Use this as an explicit condition of the trial, keeping the
second and cancelled delegates asynchronous. Preserve the permission
and sender checks. An ordered fixture cannot demonstrate that an
unmodified model chooses to wait, and this does not authorise any
change to ordinary sessions.

**Ordered trial fixture.** Added a local ordering task through real
Mini and the trial owner plugin. The original path failed with an
extra Early parent response despite the right child replies. The
owner plugin now waits for the first successful subagent tool's
session before returning. It records the child ID in the disposable
home so the audit can compare it with the first start. The second
and cancelled delegates stay asynchronous. The operator must still
check the very next parent request for the native completion notice.
The report records the setting even after an early stop.

The repaired local control passed, then passed twice more. Its local
service held Maple's response until the parent sent Waiting. The
parent check received Waiting and Returned together. Both a missing
and a mismatched ID failed the audit check. The report test failed
on the missing field before the setting was added. My terminal helper
matched Corrected in the timing task's instructions and exited the
first timing run early. I repeated both controls after inspecting
the actual reply events. Both passed with the same 3,972 inputs as
the two ordering repeats. No subscription request ran.

**Offline comparison for the explicit wait.** All 79 results matched
the previous offline suite by name. The additional missing and
mismatched child checks ran within the fault cases. None of the
48 printed homes or 40 reported process groups remained. Node's
syntax check, Ruff lint and formatting at 100 columns, and strict
Pyright passed. The same 3,972 inputs went into the workspace test.

**Workspace result for the explicit wait.** All 943 selected
workspace tests passed and 49 were skipped. The 3,972 digests
matched the offline run and the saved Kimi connection still matched.
The deliberately delayed delegate control now passes three times
on local Mini. The live comparison with this trial plugin needs
fresh usage approval. The previous 20-call trial used permission
checks alone.

**Live explicit wait approval.** The owner replied “approved” to
one six-turn Global Kimi K3.1 Pro trial at default effort with
quota available and Extra Usage off. Include one title, up to three
delegates and a summary. Use a private sender trace and individual
delegate permissions, stop at the first discrepancy and compare
usage once at the end. The explicit wait is a trial condition.

**First live ordered run on 17 December.** Cedar's native notice
reached the very next parent request. No parent call intervened while
Cedar worked. Maple finished after Waiting and the check saw Waiting
and Returned in order. Each child read the delivery, both guides and
both resources. The cancelled child received one call and gave no
answer. The parent made no further assignment to it. The check saw
Cancelling. The manual summary preceded fresh context and a successful
write. I steered during the rereads and queued a separate input during
the held reply check. Mini showed one pending input. The next request
went out 6.278 seconds after Steered finished streaming. Queued had
its own correction. The journal recorded 30 events.

The local observer counted 52 Global K3.1 Pro requests with 52 HTTP
200 headers and 52 completed streams. Mini exited with two process
group stop warnings. No member remained. The observer, the 3,972
inputs and the saved connection still matched. Keep the console
comparison separate from local completion.

**Kimi console status.** The owner replied “None showed 499”.
This resolves the status question. Confirm the count and Extra
Usage separately before recording the calls as plan usage.

**Kimi fallback.** The owner added “Extra usage is still off”.

**Independent delivery audit.** While the driver waited for the
service comparison, I ran its audit and context checks against the
finished trial. All 30 events and all 11 sender samples matched.
Each of the 50 primary requests carried one applied system marker.
The title and the summary were separate requests. The sender recorded
two pairs of calls within the same second. Matching by timestamp
alone cannot distinguish them.

**Claude delivery approval on 17 December.** The owner replied
“approved the claude repeat”. Use one six-turn delivery-only run
on the existing Claude plan with Opus 5.5 high, the title, up to
three separately approved delegates, summary, first delegate wait,
private Claude Code sender trace and aggregate spending comparison.
Keep usage credits and auto-reload off. Stop at the first discrepancy.

**Kimi service comparison and cleanup.** Dia exposed Kimi's signed-in
console. Across six pages I counted 52 distinct requests under the
same entry for OpenCode 2.5.1 and K3.1 Pro. All showed 200. In time
order each timestamp was in the same second as the local request or
one second later. Two pairs shared a second. The preceding call
was from the previous day. The Moderato plan showed Extra Usage
disabled. No price per call appeared. The report has 52 rows, 31
affirmative checks, 30 events and matched context. Delivery-only
correctly returned unproved for the whole trial. The private home
was removed. The ordinary connection and 3,972 input digests matched
after exit.

**Claude spending baseline.** Dia showed 17% weekly usage, zero credit
balance, zero monthly spend and both switches off. Claude Code's
active claude.ai login matched the browser account. The browser said
Ultra and the CLI reported Max as in earlier trials. Compare the same
controls after the run.

**Claude delivery on 17 December.** The private Claude Code sender
recorded 41 high-effort Opus 5.5 requests. One was the OpenCode title,
one the summary, 34 other parent calls and five delegate calls. All
40 indexed responses named Opus 5.5. The single unpaired request
carried the interrupted delegate's marker. There was no second
assignment. After Cancelling two parent responses had no visible
text. The hook preserved Cancelling. The first wait had no text
either. Cedar's native result reached the next parent request and
Maple's return triggered a check of Waiting and Returned together.
Each completed delegate read all five files.

Only the revised question appeared. Blue reached the sender. The
successful and failed writes were in one batch. Only the successful
one added context. Quiet suppressed the writing reminder and the
next prompt restored it. After the summary the sender got fresh
markers. Compact arrived without a tool. Only the correction
introduced the write. I steered during the reads after seeing
the result. Claude finished all five reads. The check preserved
Checking and Steered. Mini showed one pending input during the
hold. Its request file appeared 6.22 seconds after the hold began.
Queued got its own correction. All 32 checks, 30 events and 11
sender samples matched. The report correctly leaves the whole
trial and per-request billing unproved.

**Claude comparison after exit.** Refreshed Usage still showed 17%
weekly usage. Usage credits and auto-reload stayed off. The balance
and monthly spend stayed zero. The ordinary login and all 3,972
digests matched. The private trace and home disappeared and the
process group was empty after two stop warnings. No further live
use of Claude or Kimi is approved.

**Other services on 17 December.** The ordinary OpenCode list still
had no saved Google AI Plan or OpenRouter connection. The
[Google pilot](https://aistudio.google.com/docs/google-ai-plan-in-other-apps#data-handling)
still lists OpenCode and Pi through 9 January 2027. It requires
an individual subscriber or paying family manager on personal Ultra.
Google can log requests and use them for improvement. Eligibility
and suitability of the terms need an owner answer. The public
catalogue lists tool support for DeepSeek V4 Flash and Qwen3.6 Plus.
I proposed one paid OpenRouter run of each with a combined US$2
budget. No approval follows from the catalogue or the Claude repeat.

**Google decision.** The owner chose “Skip Gemini because one or
both conditions don’t hold”. Skip sign-in and usage. The answer
does not identify whether eligibility, terms or both prevented the
trial. Do not infer which. No Gemini behaviour has been established.

**OpenRouter decision.** The owner chose “Defer paid trials”.
No key setup or request is authorised. Keep the two paid families
unproved. Deferral does not reject the future work.

**Follow-up issues.** The owner said “Let's put those as issues
when I can afford the payments and subscriptions”. Track the Gemini
subscription and two paid OpenRouter trials separately for later.
They remain unproved and outside this release. No purchase, login
or model call follows from creating those issues.

**Verified follow-ups.** I created [#36](https://github.com/Linkuistics/Ravel/issues/36)
for the Gemini subscription and [#37](https://github.com/Linkuistics/Ravel/issues/37)
for the paid OpenRouter trials, then checked both open issues against
their intended titles and bodies. The root brief, release task, skill
specification and trial evidence preserve the distinction. Neither
follow-up makes a native adapter decision.

**Checks across the three adapters.** The root shared hook task passed
all three cases. The pack check passed for 55 skills in seven packs.
All eight fault controls failed as intended. The 9,552 tracked paths
outside the task tree matched in content and mode before and after.
The two redacted reports agreed with the new results. The local
links and references to both follow-up issues resolved. The owner
still needs to settle the Pi comparison and the two native adapters.

**Shared harness and native adapters.** After reviewing the three
subscription results, the experimental reply callback and the cost
of checking each upgrade, the owner replied “approve those
recommendations” to “I recommend keeping OpenCode, skipping the Pi
comparison and dropping both proposed native adapters, while
retaining direct Claude Code and Codex.” Keep the tested OpenCode
version and repeat the local and approved live checks at upgrades.
Skip the Pi comparison. Drop both Antigravity CLI and Kimi Code CLI
adapters and their two real trials. Preserve the installed tools and
shared data. The subscription results do not guarantee delegate
ordering for ordinary sessions. Record the trial settings and limits.

**Scope applied.** Grove pruned exactly antigravity-cli-adapter-k223,
kimi-code-cli-adapter-k224, antigravity-cli-trial-k227 and
kimi-code-cli-trial-k228. Their contents matched before and after the
renames. The root and harness briefs now carry the approved choice.
The existing command-line decision and skill specification explain
why we retest the callback and when to compare Pi. The pack check
already exercises exactly the three retained adapters. The separate
tool version check from harness-tools-k219 and the installed programs
stay intact. No account change followed from the choice.

**Documentation check.** The added Markdown references resolved to
42 distinct local targets. The references to #36 and #37 matched
the verified issues. The added prose contained no private trial
home path, trial marker value or session or request identifier in
the checked formats.

**Final verification and close.** The root
`NEXTEST_TEST_THREADS=4 mise exec -- task check` passed on 17 December.
SHA-256 and file modes matched for all 9,552 tracked paths outside
the Grove task tree. The launcher passed 539 tests without Rhai
and 943 with it, with 30 and 49 skipped. The 943 names matched the
workspace run. The 79 named OpenCode outcomes and the pack results
matched the earlier checks. None of the 48 printed OpenCode homes
or 40 reported groups remained. The looper passed 1,361 tests
with 27 skipped. The three shared hook cases, all seven packs,
the regression checks and both grammar components passed, including
45 Chromium tests.

This completes harness-parity-k218. The tool and removal tasks
verified the machine and migration path. The launch, decision,
delivery, inspection and refusal checks cover the three chosen
adapters. The live evidence separates the subscription runs from
substitutes and records the remaining limits. The root brief carries
the decision and the separate direct Claude Code and Codex trials.
