# Launching Antigravity CLI, Kimi Code CLI and OpenCode with skills

**13 December 2026 · Launcher research for the five-harness contract**

Antigravity and Kimi both lost instructions during automatic compaction.
OpenCode could ask for a correction before completing a turn, but the
plugin had to enforce the limit of one correction.
The [local experiments](#reproducing-the-observations) used real
harnesses and a scripted model on loopback. No owner sign-in, paid call or
Ravel adapter was involved. These findings inform the
[release requirement](../adr/ravel-builds-the-command-line-of-a-supported-harness.md).
They establish no account's eligibility or full support.

| Program | Channel worth testing in the adapter | What could still break the contract |
|---|---|---|
| [Antigravity CLI 1.5.30](#antigravity-cli) | An added workspace with an always-on rule and native command hooks | Automatic compaction dropped startup context before a hook could restore it. An added directory also changed the working directory reported to hooks. |
| [Kimi Code CLI 2.10.0](#kimi-code-cli) | Global instructions in a private Kimi home, hooks and a client of the Agent Client Protocol (ACP) | The delegate-start hook cannot supply context directly. A client that finishes at the first prompt response loses a correction. |
| [OpenCode 2.5.1](#opencode) | The interactive `mini` command, a private server and a local server plugin | The hook before completion is experimental. Its caller must track the correction across compaction, background work and restarts. |

The [Lua contract](../specs/lua-configuration.md#harness-adapters) puts
a deciding model's input on standard input. Its
[answer](../specs/lua-configuration.md#a-kind-that-a-model-routes) must be
one JSON object. An interactive session must preserve the caller's text
and remain open. The [seven events](../specs/skill-discovery.md#hooks)
include a fresh `session-start` action on resume, clear and compaction.
Retaining a rule proves only that the rule stayed available.

In the tables, **channel** means a vendor declaration or a path through
pinned source. **Observed** means a local effect, or explicitly says where
the evidence ends. The last column gives a small test that could disprove
the proposed mapping. Run those checks with the actual selected model
before accepting a route. The [earlier survey](harness-delivery.md#where-the-fallback-fails)
explains the limits of a first prompt. The
[Codex trial](../skill-discovery-design-evidence.md#codex-block-trial-record)
explains why a model quoting a marker is a poor sole test of delivery.

## Antigravity CLI

### Launch and isolation

Google's [command reference][ag-cli] gives `--prompt-interactive=TEXT`,
`--model`, `--effort` and repeated `--add-dir`. The pin lists
`none|low|medium|high|xhigh|max`. Check the selected model's permitted
subset and record the actual `modelName`. The terminal test preserved the
leading spaces, dash, Unicode and trailing newline in the primary request.
A separate request without tools carried a trimmed copy.

For one headless decision, pipe the text to `agy` **without a prompt
option**. In the [input probe](#antigravity-fixture) the exact text
appeared in `lastUserInput` and inside the request's user delimiters.
Bare `-p` at the end required an argument. Before `--add-dir` it consumed
that option and failed. `-p=` rejected an empty prompt. `-p -` sent the
literal dash and ignored the pipe. A fixed instruction as the flag value
would replace the question. Test `--disable-slash-commands` with a leading
slash. In [headless mode][ag-head] text goes to stdout and diagnostics to
stderr. A held reply emitted both answers on stdout. Check the whole
answer against the menu and reject ambiguous output. For multiple turns
use paired `--input-format stream-json --output-format stream-json`.

The [subscription login][ag-head] needs a previous interactive sign-in.
[API mode][ag-auth] needs both the Gemini provider and a key. The
[settings override][ag-settings] applies to one launch and ignores a
`hooks` key. [Discovery][ag-discovery] includes the current workspace,
its repository ancestors, added workspaces and user customizations. A
private added directory can keep the normal sign-in but also inherits
existing rules and hooks. A fresh home loses the cached sign-in and those
preferences. No primary source found for transferring just the subscription
to a private home while preserving all trust decisions.

In the write probe, `workspacePaths` listed the added directory first,
and `cwd` was that directory even though the process started in the
other directory. The successful `Path` pointed into the original one.
Have the model read a relative file with different contents in each root.
Repeat with an untrusted project and a second added path containing a
comma. Reject a changed target or a trust bypass. Use absolute commands
and paths. Delete only the generated workspace after reap, including on
failure. Leave shared Google state intact. The test home accumulated
transcripts, a conversation database and built-in files.

### Native hooks and the portable format

Google's [hook reference][ag-hooks] describes native input. The earlier
[report of missing write data][ag-issue] and the
[release notes][ag-changes] make a successful and a failed edit useful
controls. The reference gives `result` and `rootConversationId` from
CLI 1.5.22. Both were present in the [native probe](#antigravity-fixture)
despite older embedded guidance.

| Ravel event | Native channel | Observed on 1.5.30 | Test still owed |
|---|---|---|---|
| `session-start` | `SessionStart.injectSteps`, plus an always-on rule | The start fired once at creation. Resuming by conversation ID gave another invocation without another start. Only the rule survived both checkpoints below. | Clear, resume and compact with a changing command marker. Inspect the very first following request for the new value exactly once. |
| `delegate-start` | The child's own `SessionStart` | A real `self` child had a different `conversationId`, the parent's `rootConversationId`, its own transcript and empty `lastUserInput`. Its first request contained the delegate task, rule and hook text. | Spawn two same-type children and a custom agent with inheritance disabled. Require separate starts and a resource read in each. |
| `prompt` | `PreInvocation` can inject steps. It reports `invocationNum`, `initialNumSteps` and the latest input. | Two identical prompts each started at zero. A correction with a read reached 1 and 2. A checkpoint also produced another zero for the same input. | Key on new explicit user steps in the transcript. Force compaction during a correction and count handler calls. |
| `after-write` | `PostToolUse` on `write_file` and `edit_file` | Both success and failure fired. Success had a call ID, absolute `toolCall.args.Path`, empty `error` and `result` equal to `Created file.` The next request carried that result plus the marker via `overwriteResult`. The missing-file edit had a nonempty error and empty result. | Edit twice, fail once, then let another hook replace the result. Require two paths and preserve the current result on each success. |
| `question` | `PreToolUse` denies `ask_question` with `decision: deny` and `reason`. | The next request received the denial. The pin advertised string options under `questions`. The first-run terminal was also showing onboarding. | On an initialized terminal compare an allowed dialog, a denial with zero dialog frames and an allowed revision. Check option order and absent fields. |
| `reply` | `Stop` returns `decision: continue` with a reason. Read the transcript for visible texts. | `executionNum` and `continuationActive` went from 0/false to 1/true across a correction that read a file. A second identical prompt reset both. A parent stop could have `fullyIdle=false` while a child worked. | Block every time, include text before two tools, wait for a child, and verify one correction only. Exclude compaction-only stops and thinking. |
| `delegate-reply` | Child `Stop` and its `transcriptPath` | The child stopped under its own ID, including a second stop when the probe deliberately continued it. The launch tool had returned its ID earlier. | Observe only the child's final text, never block the child under the parent's allowance, and cancel another child before it answers. |

**What the correction changed.** After a successful write, `Stop` had
the original user text, the conversation and root IDs, the model,
the transcript path, `fullyIdle=true` and `terminationReason=NO_TOOL_CALL`.
It had no answer field. The transcript held `Answer_2` on step 4, the
block as a system message on step 5, the read and its result on steps
6 and 7 and `Answer_4` on step 8. The second stop kept the user text
and termination reason. Only `Answer_4` belonged to the correction.
Select visible content on model `PLANNER_RESPONSE` rows after the latest
explicit user or block boundary. Tool-only rows had no content.

**The first request after compaction matters.** A rule under
`.agents/rules/base.md` with `trigger: always_on` appeared in
`systemInstruction`. The start hook returned a nested
`injectSteps[].systemMessage.systemMessage` marker in conversation history.
A synthetic high usage count caused a summary between `PreInvocation`
and the next answer. At that hook the transcript still lacked
`CHECKPOINT`. The next primary request contained the summary and the rule.
It lacked the startup text, the correction reason and the proposed
restoration. The next hook that could see the checkpoint restored text one
call too late. A subsequent explicit [`/compact`][ag-compact] produced
another checkpoint and a stop with `terminationReason=TERMINAL_CUSTOM_HOOK`.
The probe deliberately continued that stop to expose the extra invocation.

[Rules][ag-rules] truncate after 24,000 bytes per expanded file and share
20,000 tokens, beyond which large rules can become pointers. Test a marker
at each end with competing owner rules. No primary source found for a
synchronous native post-compaction hook that can deliver a *new* program
result before that automatic follow-up call. A pointer to the frozen
delivery record helps recovery but leaves that timing requirement open.

**Portable control.** In separate directories run
`agy plugin validate --strict --json DIR`. Use a manifest with name,
version and description. Native `hooks.json` maps a group name to events.
Session and invocation events and `Stop` take command arrays. Tool events
take matcher groups containing `hooks`. The six accepted names were
`SessionStart`, `PreInvocation`, `PostInvocation`, `PreToolUse`,
`PostToolUse` and `Stop`. For Agent Plugins set the manifest and hooks
`$schema` strings to `https://agent-plugins.org/schemas/1.1.0/` followed by
`plugin.schema.json` and `hooks.schema.json` respectively. Use a top-level
`hooks` map of direct command arrays with executable `./observe`. It accepted
`SessionStart`, `UserPromptSubmit`, both tool events and `Stop`. Adding
`SubagentStart`, `SubagentStop` and `PostCompact` gave three ignored-event
warnings and exit 1 in each format.

The validator named two required switches, `enable-agent-plugins-spec` and
`enable-agent-plugins-spec-1-1`. In [plugin discovery][ag-plugins] tests the
portable observer recorded nothing in either `.agents/plugins/probe` or
`~/.gemini/config/plugins/probe` during a write. A native startup command
at the latter location ran the same relative executable. Switch state
was unknown. There is no observed portable equivalent here, including for
`UserPromptSubmit` or the [documented `additional_context` fix][ag-changes]. Repeat
with confirmed enablement, log actual payloads, and compare all five
effects before borrowing any native field names.

**After uninstall.** The generated rules, hook JSON, scripts and saved
JSON-lines transcript are legible if retained. A database and an ID alone
do not reconstruct the delivered context. Keep the delivery record and
redacted evidence independently of the temporary directory.

## Kimi Code CLI

### Launch and a K3 or later route

Moonshot's [model table][k-models] lists K3.1 Pro (`k3.1-pro`) on
eligible Kimi Code plans with thinking required and low, high or max
effort. Use `/login` and `/model` in the official client. Resolve the
account's actual alias for that ID and select it with `-m ALIAS` or the
ACP model picker. The pinned [configuration example][k-config] explicitly
maps `kimi-code/k3` to `k3` under `managed:kimi-code`, but the plan retires
`k3` and `k3-256k` on 18 December 2026 at 20:00 UTC+8. Do not infer an
alias by editing that string. A second documented path is the
[Kimi API model `kimi-k3.1-pro`][k-api] through a
[`type = "kimi"` provider][k-provider] and a configured alias.
The provider and credential belong to the harness. Check the resolved ID
and effective effort against the service. A menu label alone cannot
exclude fallback. Check the [thinking settings][k-config], especially
`[thinking].effort` and per-model `default_effort`. A managed refresh or
a subagent model pool can change the effective value. The pin's top-level
help offers no effort flag.

The [CLI][k-cli] opens an interactive session with `kimi` and documents
repeated `--add-dir` options. `kimi -- TEXT` rejected the
test text as a command. `-p TEXT` ran one noninteractive prompt in auto
permission mode. `-p -` sent a literal dash, and a separate pipe did not
supply the prompt. The text formatter wrote `• Answer_1` plus two line
breaks. `--output-format stream-json` emitted a version record, assistant
content and a resume hint. Neither stream is a plain menu answer. Passing
the input as an argument would also expose the text in the argument vector
and reintroduce the [argument size limit](harness-delivery.md#prompt-size-and-how-each-harness-fails).

[`kimi acp`][k-acp] is a working structured alternative. It requires a
client. Initialize, create the session with `cwd`, `additionalDirectories`
and `mcpServers`, inspect `configOptions` and use `session/set_config_option`
for the model and supported thinking setting. Submit one text block via
`session/prompt`. Its whitespace survived in the captured request. Collect
assistant chunks separately from metadata, tool traffic and errors. For
interactive use the client must preserve the terminal conversation and
handle `session/request_permission`, including questions. Clients that
advertise native forms can receive `elicitation/create` first. For a decision,
a client can read the original stdin and emit only a validated answer.
This is extra work beyond constructing arguments. The early completion
below rules out exiting on the first response when hooks can continue.
No primary source found for an ordinary TUI switch that submits the
initial task and stays interactive on this release.

### What reached a child

The [hook table][k-hooks] and the pinned
[session hook dispatcher][k-session] distinguish notification from context.
In the [child probe](#kimi-fixture) a foreground `Agent` call started
the built-in `coder`. I gave global instructions, the start handlers
and a pre-tool rewrite different markers.
The child's first request contained the global marker and the marker
appended to `Agent.prompt`. It lacked all three of the parent's startup,
parent prompt and `SubagentStart` output markers. The rewrite is a useful
control. It changes tool input, happens before creation and would miss
other creation paths. The [portable contract](../specs/skill-discovery.md#hooks)
forbids changing tool input. It cannot stand in for executing a
`delegate-start` handler inside a confirmed child.

| Ravel event | Channel on 2.10.0 | Observed | Test still owed |
|---|---|---|---|
| `session-start` | `SessionStart` with `source` and `additionalContext`. Separate `PreCompact` and `PostCompact`. | Startup reached the main request. Two automatic compactions kept the global `AGENTS.md` marker. Startup text disappeared and the marker returned by `PostCompact` never appeared. | Force resume, clear and compact. Require a new handler result before the next primary request, even without another user prompt. |
| `delegate-start` | Global instructions or an [agent template][k-agents]. `SubagentStart` awaits the command and discards its result. | The child received the global instructions. Start logged the profile and prompt under the parent's session ID, without an instance ID. | Launch two identical coders plus an overridden profile. Check distinct pre-work contexts and a dynamic handler that can switch off. |
| `prompt` | `UserPromptSubmit` returns `additionalContext`. [The agent dispatcher][k-agent] filters the origin. | Two identical ACP submissions each fired once. The synthetic `stop_hook` turns did not trigger another prompt hook. | Submit while busy, queue another prompt and cancel one. Count only admitted human inputs. |
| `after-write` | [`PostToolUse`][k-hooks] accepts `updatedToolOutput`, also visible to the UI. Failure has a separate `PostToolUseFailure` event. | `Write` supplied a relative `tool_input.path`, call ID, `cwd` and `tool_output`. The file existed and both original result and added text reached the next request. | Resolve relative paths, exercise `Edit`, denied and failed writes, and preserve structured results and owner output. |
| `question` | `PreToolUse` on `AskUserQuestion`, exit 2 with reason on stderr | The ACP client received no permission request. The following model input included the reason. | Confirm an allowed question opens on the same client and the revised one is answerable. A client that cancels everything proves little. |
| `reply` | `Stop`, `response_text`, `transcript_path`, `turn_id` and `stop_hook_active` | The two ACP submissions gave false, true, false, true. The first correction read a file. Each original `end_turn` arrived before its correction text. One-shot `-p` returned just the initial answer. | Hold completion until the correction settles, collect only its visible text after the boundary, delay the handler and send another human input. |
| `delegate-reply` | `SubagentStop.response`, the child's own `Stop` and its wire journal | The response matched the child's first answer and the parent tool's summary. The child stop named `agents/agent-0/wire.jsonl`. The parent used `agents/main/wire.jsonl`. | Identify concurrent same-profile delegates, background completion, cancellation and resume. Avoid counting both reports or applying the parent's block. |

**Why the order matters.** An intentionally unconditional stop hook also
continued the child. It produced `Answer_3` after `Answer_2`, but the
parent received `Answer_2`. In two runs the first child `Stop` and
`SubagentStop` arrived in opposite orders. Both main and child used turn
zero. The [dispatcher][k-session] sends the completion notification
asynchronously. The [stop implementation][k-agent] skips the hook if
requests are pending. Otherwise it takes the last assistant text.
When the hook blocks, the implementation queues a new turn for
the correction and ignores a block on that continuation. In the ACP
test, turns 0 and 1 carried `Answer_1` and `Answer_3`. The intervening
request read the file. Turns 2 and 3 carried `Answer_4` and `Answer_5`.
Read the journal for earlier visible texts in each turn. Group by actual
agent and human input, never by arrival order or a session-wide turn
number. The [ACP documentation][k-acp] explicitly allows later updates.
A quiet interval cannot establish completion.

### Isolation and what remains

[`KIMI_CODE_HOME`][k-home] relocates configuration, OAuth data, logs,
sessions, Kimi skills and global instructions together. Generic
`~/.agents` and project discovery remain separate. `--skills-dir`
replaces normal skill roots. A [custom profile][k-agents] can replace the
default prompt and omit `${agents_md}`. [Plugin instructions][k-plugins]
have per-field 32 KB and combined 64 KB limits, with their own template
placeholder. Recheck [managed policy][k-policy] and user hooks, especially
after reload. The older [TUI regression][k-issue] is a reason to repeat
the checks on the interactive surface. It concerns a different version.

The [workspace trust gate][k-config] normally asks on first open and
controls project configuration. Test a denied workspace, two additional
directories and a project permission override. Keep trust overrides off.
Compare a new session with a fork, which [ignores requested changes][k-acp]
to the directory list. An automatic one-shot prompt also needs a test
against a tool that would normally require approval.

A private root needs its own authorized sign-in or a supported owner
credential channel such as a [provider's explicit `api_key_env` binding][k-provider].
A fresh root also loses the owner's defaults.
Test a conflicting profile, a disabled hook and an expired login without
modifying the owner's home. Stop the ACP process and its children before
removing generated state. After uninstall the TOML, Markdown and per-agent
JSON-lines journals remain readable where retained. Journals can include
private inputs. Keep only redacted observations for the trial.

## OpenCode

### Launch and model selection

Use the [minimal interactive terminal][o-cli] as the first candidate.
`opencode mini --standalone --model provider/model#variant --prompt TEXT`
accepted the local model without a variant, passed the complete sample
and stayed interactive. [Mini][o-mini] can also prepend piped input and a
newline. Keep stdin attached to the terminal. The full-screen command
`opencode --standalone --model local/probe --prompt TEXT` exited 1 on the
unknown model option. Setting only the configured model is weaker. The
[full interface][o-tui] can prefer a previous selection for that location
and agent or the agent's own model. It can also prefer a saved variant.
A [variant][o-models] can express effort where the model offers one.
Test a conflicting saved variant, an invalid one and a resumed session
against the actual primary request.

For a decision use `opencode run --standalone --model provider/model`
with only the pipe. [Run][o-run] reads to EOF in this case. It rejects
whitespace-only input. A message argument goes first and changes how long
the program waits for piped text. The sample arrived intact. The
[text renderer][o-stdout] trims text fragments and adds line endings.
The correction test wrote `Answer_3` and `Answer_5` on separate lines,
with tool diagnostics on stderr. The JSON format emits events. Test a
single JSON answer split between fragments, plus extra prose and a tool
error. A parser must reject multiple or incomplete answers.

### Where a plugin runs

The [server plugin][o-server] runs on the server that owns the session.
Use `--standalone` to avoid joining a shared server. The server still
sees the user's configuration, data and auth. The [configuration loader][o-config]
reads `OPENCODE_CONFIG_CONTENT` after project settings and before managed
settings. Supply an absolute directory in `plugins`. A configured path
to a single `.mjs` file triggered a [directory warning][o-directory]
and the model ran without the hooks. In the [plugin probe](#opencode-fixture)
a [package directory][o-loader] with
`{"name":"probe","type":"module","exports":"./server.mjs"}` worked.
The file default-exported an object with an ID and an asynchronous
`setup(ctx)` method that awaited each [hook registration][o-api].
[Managed policy][o-policy] can block loading. Test a denied plugin, a
duplicate ID and an exception in setup. Require evidence of registration
before admitting work that depends on it.

| Ravel event | Server channel | Observed on 2.5.1 | Test still owed |
|---|---|---|---|
| `session-start` | `ctx.session.hook("context", …)` can add text to `system`. The `compaction` hook prepares a summary. | Appending `{type:"text",text:"OC_NOTE"}` reached primary requests before and after compaction. Setup happened once. Context ran repeatedly. | Distinguish startup, resume, clear and successful compaction. Force a failed summary and count fresh handler results on the next request. |
| `delegate-start` | Child `prompt` and `context`, with `parentID` from `ctx.session.get({sessionID})` | The `subagent` tool returned early. A child with a different ID received both `DELEGATE_ONLY` and `OC_NOTE` in its first request. | Start two children under the same profile. Override one profile's instructions and cancel another start. Check the exact context before work. |
| `prompt` | `ctx.session.hook("prompt", …)` supplies `sessionID` and `messageID`. | The parent and child each fired. A synthetic correction did not fire a second prompt. | Submit identical prompts, including one queued while busy. Distinguish user input from delegation and steering. |
| `after-write` | `execute.before` gives input. `execute.after` gives status. Carry context into the next request of that session. | A completed `write` created the relative file. The following request contained `OC_AFTER`. | Check actual absolute paths after a rename and a multi-file patch. Reject false positives on denied or partial writes. |
| `question` | Reject `execute.before` on `question` with the combined reason. | Mini displayed the choice only in the control. In the blocked run the model received `ASK_DENIED`. | Allow a revised question and verify that the human can answer it. Repeat with invalid handler output and a handler timeout. |
| `reply` | Await `ctx.session.synthetic` inside `experimental.idle`. | One prompt produced an answer, a correction with a read and another idle callback before exit. | Attempt to block both times, queue input during the callback, then block a new turn. Repeat across recovery and compaction. |
| `delegate-reply` | Child idle and `ctx.session.context({sessionID})` | Child context showed `Answer_4`. Parent idle ran once with one background job before that answer and again after notification. | Delay and cancel children. Attribute each final answer once and keep the parent's correction allowance separate. |

**Blocking a question.** In a Promise plugin register
`ctx.tool.hook("execute.before", callback)`. For the structured question,
throw an error containing the reason only when a valid block exists.
The [adapter][o-adapter] converts that rejection to a tool failure
[before execution][o-tool]. The [question implementation][o-question]
would otherwise ask for permission and open a form. In matched terminal
runs the unmodified form showed “Pick one?” with Yes and No. The blocked
run showed no form and returned the error to the model. The headless
control already cancelled the form without a plugin. Absence of a dialog
there cannot establish prevention.

**Holding the turn.** The [runner][o-idle] awaits the idle hook and
checks the input queue again before finishing. Its [own test][o-test]
exercises this timing. A [request for a bounded veto][o-issue] illustrates
why relying on a later idle notification is risky. The tested callback
read the session's messages, skipped children and outstanding work, marked
the parent as held, then awaited
`ctx.session.synthetic({sessionID,text:"OC_HOLD"})`. The model read
`correction.txt` and saw `FIX_CHECK` before answering again. The second
callback saw the synthetic entry between the two answers. The probe
ignored the second block. The plugin owns that limit.
Catch errors from handler execution separately. An exception from the
[idle callback][o-api] can fail the entire execution.

For a trial, associate the consumed block with the session and the
originating human message. Record it before admitting the correction.
Run all handlers on the second reply with `afterBlock=true`, including
when the record is uncertain. Capture ordered visible assistant text
parts before compaction can remove them. Start a fresh list at the block
and exclude reasoning and tool data. In the [compaction test](#reproducing-the-observations)
the final context started at the summary. Recovering the whole turn from
that last read alone would lose the boundary. The [experimental API][o-session]
excludes interruptions, failures and control-only work. Descendant jobs
can wake a different session. No primary source found for an atomic
decision against a simultaneous user submission or a built-in one-block
limit across restarts.

### Changing the model family

[OpenRouter][o-router] accepts selection through OpenCode's provider and
model ID. Keep sign-in with the server through the normal connection or
`OPENROUTER_API_KEY` supplied to that server. The experiment replaced
the provider endpoint and credential with a local endpoint and dummy value.
It then varied the selected model. The primary requests named
`anthropic/claude-sonnet-4.5` and
`openai/gpt-6-luna-pro` respectively. The former initially used an array
with cache metadata and the latter a string. Both preserved the user text.
Both ran the same question rejection, synthetic continuation, read and
second idle callback. An auxiliary title request used the OpenAI model
even on the Anthropic run. Check where that copy of the prompt goes.

This shows the server can enforce the same sequence when both routes
produce the same tool calls. It says nothing about tool availability,
model compliance or routing at the service. The offline catalogue rejected
`openrouter/openai/gpt-5` in a separate attempt. Check the current
catalogue, served model and variant for two available families. Repeat the
terminal controls and the hold on each. Check auxiliary requests too.

### Directories and cleanup

No equivalent of repeated `--add-dir` surfaced in the pinned help for
these commands. `--file` attaches input. The [external directory
permission][o-paths] controls access. Test two granted roots with
different resources and a third denied root, including a resumed session.
Check project trust before loading code. Preserve owner denials. A private
home with private XDG configuration, data, cache and state loses the
normal credentials and preferences. [Configuration layering][o-settings]
also leaves project and managed sources to consider. Launch alongside a
normal session, fail during setup, and verify that only the private
processes and generated files disappear after reap.

**After uninstall.** The JSON, plugin source, Markdown and any saved event
stream remain readable. The test home also contained
`~/.local/share/opencode/opencode.db`. Reading that history requires the
SQLite schema. Export redacted evidence before deleting private state.

## Where the findings apply

- [Command construction](../adr/ravel-builds-the-command-line-of-a-supported-harness.md) uses the standalone launch and separates model choice from program choice.
- [Model decisions](../adr/a-configuration-script-asks-a-model-through-a-harness-run.md) uses the observed difference between text and structured output.
- [The skill form](../adr/a-skill-has-one-form.md) keeps the correction allowance with the originating human input.
- [Delivery channels](../adr/a-supported-harness-receives-skills-through-its-own-channels.md) assigns context and events to the server that controls the tools.

The [account comparison](../skill-discovery-design-evidence.md#subscription-access-through-one-harness)
covers later checks of provider documentation. This survey used stand-ins
for the model services.

## Reproducing the observations

### Scope and controls

The [launcher pins](../../mise.toml) and [tool check](../../Taskfile.yml)
identify the subjects. From the repository root run
`MISE_AUTO_INSTALL=0 mise exec -C launcher -- task harness:tools`.
I used those programs on macOS with Node 26.15.0, Python 3.15.2 and a
loopback HTTP server. The source links use the release commits for
`@moonshot-ai/kimi-code@2.10.0` and `v2.5.1`. I found no matching public
Antigravity implementation to check against the binary.

The SHA-256 checks before and after covered those five executable paths
(including the Kimi entry point, excluding its dependency tree), the two
launcher files, both source archives, the temporary server, hook and
plugin sources, tool arguments, plugin fixtures, validator driver, ACP
client, compaction variants and terminal driver. I compared the 28
noninteractive cases individually on a second run, including payload
markers, hook sequence, exit and written files. The child notification
order in Kimi varied. I repeated the forced Kimi and OpenCode compactions
separately. The terminal checks were single observations. The first-run
Antigravity terminal needed forced termination. These were short-lived
research fixtures. The instructions here describe how to reconstruct them.

1. Start each case in an empty working directory with its own empty home
   and a private path to the pinned tools and system utilities. Start with
   an empty environment. Set `AGY_CLI_DISABLE_AUTO_UPDATE=true`,
   `OPENCODE_DISABLE_AUTOUPDATE=1` and `OPENCODE_DISABLE_MODELS_FETCH=1`.
   Point HTTP and HTTPS proxies at an unused local port, except loopback.
   Use only dummy keys. For the interactive controls attach a pseudo-terminal
   with `TERM=xterm-256color`. Record the full terminal stream to catch even a
   short-lived dialog. Bound each run and reap the process group.
2. Listen on an ephemeral port on `127.0.0.1`. Call its HTTP origin `U`.
   Save each POST body and number requests from 1, including title and
   summary calls. Answer with `Answer_N` unless the case calls for a tool
   or summary. Stop after 14 requests. Record each hook's input, available
   transcript data, stdout, stderr and file contents separately.
   Use the exact input represented by `"  -Channel Δ\nLine two  \n"`.
3. In separate cases make the first tool-enabled request issue a write of
   `demo` to `sample.txt`, a question with Yes and No options, or a delegate
   whose prompt is `DELEGATE_ONLY`. Use the schemas in the request. Return
   each tool call only once. In the question and write cases, when the hold
   reason first appears, request a read of `correction.txt` containing
   `FIX_CHECK`. Compare the next request and the final hook with the first
   answer. For a child, delay its reply briefly and record both identities.
4. For Kimi and OpenCode serve `/v1/chat/completions`. Stream a chat
   completion chunk with `choices[0].delta.content` or one indexed
   `delta.tool_calls` function with a call ID and JSON-encoded arguments.
   Finish with an empty delta, `stop` or `tool_calls`, usage and `[DONE]`.
   Send ordinary JSON for non-streaming requests. Use a short usage report
   except in the compaction cases. Distinguish primary traffic by its
   content. A summary can also have tools.

### Antigravity fixture

Set `GEMINI_API_KEY=dummy` and `GOOGLE_GEMINI_BASE_URL=U`. Start
`agy --settings '{"modelProvider":"gemini"}' --add-dir SIDE --mode accept-edits`
with a private sibling directory for `SIDE`. This mode was for disposable
files only. Use the native format above in `SIDE/.agents/hooks.json` with
absolute commands, a five-second timeout and tool matcher `.*`. Use
`AG_RULE` in the always-on rule. Return `AG_NOTE` at start and
`AG_RESTORE` at pre-invocation only if the transcript already contains
a checkpoint. At stop, continue with `AG_HOLD` when `continuationActive`
is false. Deny questions with `ASK_DENIED`. Append `AG_AFTER` to the tool
result. For plugin discovery remove the side hooks and install just the
observer in each location tested above.

Return one server-sent event to `streamGenerateContent` with a
`candidates[0].content` of role `model`, one part containing `text` or
`functionCall` with `name` and `args`, and candidate finish reason `STOP`.
For `invoke_subagent` set `TypeName` to `self`, `Role` to `check` and
`Prompt` to the delegate marker. Use absolute `Path` for file calls.
For the failing edit target a missing file.

In paired stream mode send one `{"event":"user","message":{"content":"…"}}`
per line. Send the sample twice, or resume a saved ID on a second run with
`--conversation ID`. For compaction send the sample, `/compact` and
`after`. Set the first answer's `usageMetadata.promptTokenCount` to
1,050,000 and `totalTokenCount` to 1,050,012. Request 2 summarized the
conversation. Request 3 carried `Answer_2` and `AG_RULE` but none of
`AG_NOTE`, `AG_RESTORE` or `AG_HOLD`. This deliberately unhelpful
summary tests what survives independently of a model choosing to repeat it.

### Kimi fixture

In `~/.kimi-code/config.toml` set `default_model="local"`. Give
`[providers.probe]` type `openai`, base URL `U/v1` in `base_url` and
`api_key="dummy"`. Give `[models.local]` provider and model `probe`,
`max_context_size=128000` and `capabilities=["tool_use"]`. Put
`KI_GLOBAL` in the global instructions. For each event use a `[[hooks]]`
table with `event` and an absolute `command`. Return
`hookSpecificOutput.additionalContext` containing `KI_` plus the event
name for each start and prompt. Use `KI_COMPACT` at `PostCompact`,
`updatedToolOutput` for the write and, in the diagnostic child case only,
`updatedInput` to append `KI_DYNAMIC` to the `coder` task. Exit 2 with
`ASK_DENIED` on stderr before the question and `KI_HOLD` at every stop.

Compare `kimi -m local -p TEXT` with ACP. Send newline-delimited JSON-RPC
`initialize` with protocol version 1 and empty client capabilities, then
`session/new` with the working directory and empty `mcpServers`. Submit
the same text twice, reading updates continuously and allowing 1.2 seconds
after each response for observation. For compaction use four submissions,
a 48,000-token window and a first `Read` of a sample file. Reply with
`a sentence about something. ` repeated 2,900 times for requests 2–7
and report 46,000 prompt tokens on request 6. Look for summary requests
5 and 8 and check which markers return on 6 and 9.

### OpenCode fixture

In `OPENCODE_CONFIG_CONTENT` select `local/probe` and the plugin directory
above. Give `providers.local` the package
`@opencode/ai/providers/openai-compatible`, `settings.baseURL=U/v1`,
`settings.apiKey=dummy` and a `models.probe` with `modelID=probe`, text
input and output, tools enabled and context/output limits of 128,000 and
8,192. Register the callbacks above. Keep the write flag and the consumed
hold per session in memory for this test. Reset the hold on a new prompt.
Omit the plugin for the question control. For the family comparison replace
the local provider with `providers.openrouter.settings` containing the same
endpoint and dummy key. Select the full ID in both configuration and
`run -m`. The local server returned 501 for catalogue GET requests.

For compaction use the write case, lower the context limit to 48,000 and
report 46,000 prompt tokens on request 3. Follow the [summary template][o-compact].
On the summary request return
`## Objective`, `## Work State` with `### Active`, and `## Next Move` on
separate lines with a short sentence under each section. Include the
marker `LOCAL_SUMMARY`. A plain answer failed [template validation][o-validate].
Requests 5 and 6 included that marker, both plugin markers and the hold.

## What would count as parity

Use the same selection on all routes. Include an applied skill with a
changing handler, an available skill with a handler that must stay silent,
two namespaces with the same bare name and distinct resources. Read the
resources by path after a source changes, after compaction and in a fresh
delegate. Require the selected revisions and ordered results. Check both
ends of long instructions. Compare inspection with actual arguments and
the generic command control. Run a separate headless decision with
**no selected skills**, as the [evaluation order](../specs/skill-discovery.md#the-order-of-a-lua-launch)
requires. The blocks above deliberately exercised the same programs under
test conditions to expose extra output and continuation timing.

Check the [portable block rules](../specs/skill-discovery.md#blocks)
with two handlers. Both must run in order, both reasons must arrive,
a denied dialog must stay invisible and a later allowed one must work.
Include visible text before tools and hidden reasoning. Require exactly
the ordered visible texts on each side of the correction and a fresh
allowance on the next human turn. Remove a required channel and check
that the trial fails. Refusing that route protects the caller and leaves
the requirement open.

[ag-cli]: https://antigravity.google/docs/cli/reference/
[ag-head]: https://antigravity.google/docs/cli/headless/
[ag-auth]: https://antigravity.google/docs/install/
[ag-settings]: https://antigravity.google/docs/settings/?tab=cli
[ag-discovery]: https://antigravity.google/docs/customization-discovery/?tab=cli
[ag-hooks]: https://antigravity.google/docs/hooks/?tab=cli
[ag-issue]: https://github.com/google-antigravity/antigravity-cli/issues/395
[ag-changes]: https://antigravity.google/docs/changelog/
[ag-compact]: https://antigravity.google/docs/commands/compact/
[ag-rules]: https://antigravity.google/docs/rules/
[ag-plugins]: https://antigravity.google/docs/build-plugins/
[k-models]: https://www.kimi.com/code/docs/en/kimi-code/models.html
[k-api]: https://www.kimi.com/en/blog/kimi-k3-1-pro
[k-issue]: https://github.com/MoonshotAI/kimi-code/issues/2779
[k-config]: https://github.com/MoonshotAI/kimi-code/blob/1597e9c3553f7e1cebbf534717275237f39da741/docs/en/configuration/config-files.md
[k-provider]: https://github.com/MoonshotAI/kimi-code/blob/1597e9c3553f7e1cebbf534717275237f39da741/docs/en/configuration/providers.md
[k-cli]: https://github.com/MoonshotAI/kimi-code/blob/1597e9c3553f7e1cebbf534717275237f39da741/docs/en/reference/kimi-command.md
[k-acp]: https://github.com/MoonshotAI/kimi-code/blob/1597e9c3553f7e1cebbf534717275237f39da741/docs/en/reference/kimi-acp.md
[k-hooks]: https://github.com/MoonshotAI/kimi-code/blob/1597e9c3553f7e1cebbf534717275237f39da741/docs/en/customization/hooks.md
[k-session]: https://github.com/MoonshotAI/kimi-code/blob/1597e9c3553f7e1cebbf534717275237f39da741/packages/agent-core-v2/src/features/externalHooks/session/sessionExternalHooksService.ts#L217-L249
[k-agent]: https://github.com/MoonshotAI/kimi-code/blob/1597e9c3553f7e1cebbf534717275237f39da741/packages/agent-core-v2/src/features/externalHooks/agent/agentExternalHooksService.ts#L449-L605
[k-agents]: https://github.com/MoonshotAI/kimi-code/blob/1597e9c3553f7e1cebbf534717275237f39da741/docs/en/customization/agents.md
[k-home]: https://github.com/MoonshotAI/kimi-code/blob/1597e9c3553f7e1cebbf534717275237f39da741/docs/en/configuration/data-locations.md
[k-plugins]: https://github.com/MoonshotAI/kimi-code/blob/1597e9c3553f7e1cebbf534717275237f39da741/docs/en/customization/plugins.md#system-prompt-instructions
[k-policy]: https://github.com/MoonshotAI/kimi-code/blob/1597e9c3553f7e1cebbf534717275237f39da741/docs/en/configuration/managed-policy.md
[o-cli]: https://opencode.ai/docs/cli/commands/
[o-directory]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/config/plugin/source.ts#L152-L162
[o-router]: https://opencode.ai/docs/providers/#openrouter
[o-settings]: https://opencode.ai/docs/config/
[o-server]: https://opencode.ai/docs/build/plugins/server
[o-models]: https://opencode.ai/docs/models/
[o-issue]: https://github.com/anomalyco/opencode/issues/60461
[o-tui]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/tui/src/context/local.tsx#L186-L268
[o-mini]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/cli/src/mini.ts#L190-L209
[o-run]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/cli/src/run/run.ts#L60-L158
[o-stdout]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/cli/src/run/noninteractive.ts#L389-L411
[o-paths]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/permission/policy.ts#L10
[o-config]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/config.ts#L322-L423
[o-policy]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/plugin/module.ts#L50-L75
[o-loader]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/plugin/module.ts#L117-L146
[o-api]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/plugin/src/README.md#L126-L147
[o-adapter]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/plugin/src/promise/adapter.ts#L266-L285
[o-tool]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/tool.ts#L362-L395
[o-question]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/tool/plugin/question.ts#L48-L87
[o-idle]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/session/runner/llm.ts#L199-L214
[o-test]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/test/session-runner.test.ts#L1260-L1304
[o-session]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/plugin/src/promise/session.ts#L193-L225
[o-compact]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/session/compaction.ts#L178-L209
[o-validate]: https://github.com/anomalyco/opencode/blob/d98c6c183c72d0f9aa66108721b2a27c04936df2/packages/core/src/session/compaction.ts#L531-L557
