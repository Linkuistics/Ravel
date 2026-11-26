# Skill and hook delivery across coding harnesses: survey B

Research date: **2026-11-26**. Consumer brief: `harness-delivery-k5`.

A launcher can deliver useful instructions through a user prompt, but that
does not register a skill, install an event handler, reserve context, or define
what a child agent inherits. Native delivery adds some of those mechanisms.
It also introduces trust, naming, persistence and size rules that differ
between harnesses. Inspection therefore needs to describe each property
separately, rather than promise a single level of “skill support.”

This is an independent breadth survey. I did not read survey A. It proposes
questions and adapter candidates for the consumers below; it chooses no Ravel
format or implementation. The scope follows the root brief and
[Ravel issue 6][R6]. [Issue 4][R4] supplies the hook requirement. Pi and Hermes
remain prompt-only consumers in this workstream even though both have native
extension mechanisms.

## Evidence and version boundary

The following commands ran locally through the launcher's mise environment:
`claude --version`, `claude --help`, `claude auth login --help`,
`codex --version`, `codex --help`, `codex exec --help`,
`gemini --version` and `gemini --help`. They returned successfully and made no
model call. **No authenticated harness trial ran.** Statements about successful
delivery, recovery or hook execution still need those trials.

| System | Local observation or immutable research revision | Documentation boundary |
| --- | --- | --- |
| Claude Code | CLI 2.1.322 | Official documentation retrieved 2026-11-26 is unversioned. Feature minimums are stated where material; help confirms the listed launch flags. |
| Codex | CLI 0.172.0 | Official manual refreshed 2026-11-26; its linked pages are unversioned. Help confirms the CLI surface, including the current file-based profile form. |
| Gemini CLI | CLI 0.71.1 | Tagged documentation at `v0.71.1`, commit `7059de513d5987eba0f3a89932ff5cb8d66aa8f0`; website pages are labelled separately. |
| Pi | No local executable trial | Upstream documentation at commit `5d0823bb363114c23742425f8817b775ed366dbe`, committed 2026-11-26. `badlogic/pi-mono` now resolves to `earendil-works/pi`. |
| Hermes | No local executable trial | Upstream documentation at commit `04be1bc06ba9fb3a7326679b0036bb65daaeda85`, committed 2026-11-26. Website pages are unversioned. |

All external sources below were read on the research date. An issue is evidence
of a reported incident, not a reproduced defect or proof that today's version
still has it. The failure table records the incident's version and date.
Context7 supplied current documentation for Claude and Gemini and explicitly
reported that it had no version-specific index for the local pins. It was used
for discovery, not as proof of parity with those releases.

## The skill-contract design (`skill-contract`)

### What a prompt delivers

An inline skill body reaches the model as conversation text. A catalogue in
that text can advertise names, descriptions and resource paths. With readable
files and a file-reading tool, the model can load a chosen body later. Without
file access, only the bytes actually included are available. Mentioning a file
does not supply its contents or grant access to it.

This can deliver procedural guidance. It cannot, by itself, cause the harness
to execute code before a tool call or after compaction. Claude's documentation
explicitly directs users to hooks for rules that must execute every time;
Gemini defines hooks as configured command handlers. These are separate host
mechanisms, not an interpretation of Markdown. [Claude skill lifecycle][C-skills],
[Gemini hook reference at 0.71.1][G-hooks]

For an applied skill, “included on the first turn” and “available again after
every boundary” are different promises. For an available skill, a catalogue
does not prove activation. A native skill's metadata can also affect routing
without appearing in its body. The common Ravel authoring form therefore
needs an explicit account of what each adapter translates and what remains
instructional guidance.

### Compaction, continuations and delegated work

Compaction replaces part of conversation history with a summary. An unchanged
file on disk preserves the source bytes, but does not ensure that a model
remembers to read it. A resumed transcript can preserve the summary rather
than restore the original model-visible history. A new process also needs its
launch configuration again. These distinctions matter independently of
whether the source snapshot is immutable.

| Harness | Native mechanism and documented boundary | Consequence for prompt-only delivery |
| --- | --- | --- |
| Claude Code | Invoked skills are reattached after compaction with at most 5,000 tokens per skill and 25,000 tokens combined, newest first. Project-root `CLAUDE.md` is reread; nested and path-scoped rules reload on demand. | A pasted body does not acquire native skill bookkeeping. Even native recovery can truncate or omit bodies. [Skills][C-skills], [memory][C-memory] |
| Codex | Local hooks include compaction and session-start events. The documentation examined does not establish an unlimited verbatim replay guarantee for every previously read skill. | Keep recovery addressable outside summarizer prose; do not infer exact preservation from a saved rollout or the presence of a hook. [Hooks][O-hooks], [skills][O-skills] |
| Gemini CLI | Skills are activated into history. `PreCompress` is asynchronous and advisory; its documented output cannot modify or block compression. `SessionStart` sources are startup, resume and clear, without a compact source. | A Claude-style `SessionStart(compact)` mapping is unavailable in this tagged contract. Consider a request/turn hook for rereads and test the timing. [Skill discovery][G-skills], [hooks][G-hooks] |
| Pi | The next request uses the system prompt, a compaction summary and the retained recent messages. Older raw entries remain stored but are not sent. | An ordinary early user-message skill can leave active context. Native extension events could restore it, but that requires executable integration. [Compaction][P-compact] |
| Hermes | Native `skill_view` and slash-command loads receive pruning markers and reload instructions. `-s` and `skills.auto_load` preloads are system-prompt content. | Arbitrary pasted text is not documented as acquiring the native reload markers or preload lifetime. [Compression][H-compress], [CLI][H-cli] |

Delegation has another boundary. Claude supports explicit skill preloading in
a custom subagent's `skills` field. Its Explore and Plan startup contexts omit
`CLAUDE.md`; a parent must supply the task's required context. Claude's native
fork is a distinct case: it inherits the parent's system prompt, tools and full
conversation, while non-fork subagents start with the supplied task. Gemini describes
subagents as separate context loops with their own prompts. Neither feature
establishes that every raw parent prompt transfers to every child.
[Claude subagents][C-agents], [Gemini subagents at 0.71.1][G-agents]

Codex's multi-agent documentation distinguishes agent roles and instructions,
while its app server distinguishes resume, fork and new-thread operations.
Those are different transports, not one inheritance contract. A Ravel design
should state which it supports, pass the same source reference and read access
to isolated delegates, and avoid passing the parent's completion authority.
This last restriction is a Ravel design implication, not a vendor guarantee.
[Codex multi-agent operations][O-agents], [app-server methods][O-server]

### Size means three different limits

1. **Process transport.** Argument and environment bytes have an operating
   system limit before a harness starts. Local macOS `getconf ARG_MAX`
   returned 1,048,576 bytes; this is not an available prompt allowance, since
   arguments and environment share it. File or stdin input avoids putting the
   whole body in one argument, but does not enlarge model context.
2. **Harness-specific guidance budgets.** These may shorten a catalogue or
   reread even when the initial request fits. They are not total prompt caps.
3. **Model request capacity.** Instructions, tools, history, attachments and
   the new prompt consume the request budget together. The model, provider,
   route and retained history affect the remaining capacity.

| Harness | Evidence for a numeric limit | Excess-size behaviour and confidence |
| --- | --- | --- |
| Claude Code | No single fixed maximum initial prompt was established. The native catalogue currently defaults to 1% of the model context window; per-entry description text has a separate 1,536-character cap. | A user reports local refusal with `Prompt is too long` and missing terminal hook notifications in 2.1.310. See the incident below. Do not treat the catalogue fraction as an accepted task size. [Skills][C-skills], [incident][C-overflow] |
| Codex | `model_context_window` and `model_auto_compact_token_limit` are model/configuration controls. The skills catalogue has a default 2% context budget and an explicit cap of 10,000 tokens for its override. | A 0.171.0 custom-provider report shows both context-window and generic stream failures. No stable harness-wide byte maximum was found. [Configuration][O-config], [catalogue][O-skills], [incident][O-overflow] |
| Gemini CLI | No model-independent launch-prompt maximum was found. A 0.64.0 ACP report names a particular model's 1,048,576-token input limit. | That report received a 400 input-token error after one large tool result. It is an ACP observation, not evidence that 0.71.1 interactive input has the same defect. [Incident][G-overflow] |
| Pi | Compaction is relative to the selected model context window, with a documented default reserve of 16,384 tokens. | Provider overflow can select compact-and-retry recovery; failed or cancelled recovery does not guarantee a retry. No universal initial-prompt ceiling was found. [Compaction][P-compact] |
| Hermes | Capacity is provider-specific. Its compression documentation distinguishes configured limits from provider-confirmed limits. | No universal input ceiling or cross-provider failure string was found. A known model limit is needed for a useful bound. [Compression][H-compress] |

The CLI documentation and local help establish stdin for `codex exec -`, piped
input with Claude print mode, and Gemini `-p` combined with stdin. Those are noninteractive
transports. They do not establish equivalent interactive behaviour, prompt
visibility, or continuation support. The exact transport belongs in adapter
inspection. [Claude CLI][C-cli], [Codex noninteractive mode][O-exec],
[Gemini headless mode][G-headless]

Codex has an additional guidance-file limit: its `AGENTS.md` guide specifies a
default combined 32 KiB budget controlled by `project_doc_max_bytes`. The
advanced configuration page describes the setting as an amount per file.
That wording differs; measure the aggregate loading behaviour in the pinned
adapter trial. Neither description is a total user-prompt allowance.
[Instruction discovery][O-instructions], [advanced configuration][O-advanced]

### Failure evidence from use

These incidents explain why “put every skill into the prompt” is insufficient.
They also warn against treating native mechanisms as lossless.

| System and source | Date, version and observed status | Reported failure and design relevance |
| --- | --- | --- |
| [Claude #98747][C-idle] | Opened 2026-10-01; 2.1.286, macOS; closed when read | Idle compaction replaced detailed instructions with summaries before the context limit. Recovery cannot depend only on a user choosing `/compact`. |
| [Claude #104951][C-overflow] | Opened 2026-10-25; 2.1.310, Linux; open when read | A local blocking-limit refusal reportedly bypassed both `Stop` and `StopFailure`. A launcher cannot assume every failed request emits a final hook. |
| [Codex #63017][O-retained] | Opened 2026-11-21; reproduction against 0.171.0; open when read | Retained old user instructions were resent without boundary provenance. Recovery needs current applicability as well as remembered text. |
| [Codex #45343][O-delegate] | Opened 2026-09-14; Windows desktop, exact build uncaptured; open when read | A delegated assignment was forgotten after compaction. The reporter explicitly calls the correlation an observation, not a confirmed cause. |
| [Codex #64124][O-overflow] | Opened 2026-11-26; CLI 0.171.0, Windows/custom gateway; open when read | Context rejection and transport/provider problems produced poor diagnostics. A failure string alone does not measure prompt capacity. |
| [Gemini #16070][G-count] and [#21890][G-intent] | Opened 2026-01-07 and 2026-03-10; no release pinned in these bodies; both closed when read | Token accounting omitted instructions/tools; the follow-up also called for preserving active user intent. Reserve for full request overhead and test recovery semantics. These are historical findings. |
| [Gemini #29777][G-overflow] | Opened 2026-10-16; 0.64.0 and a 0.66 nightly, ACP; open when read | New tool output escaped truncation and overflowed before a later compression check. A large skill read is another input whose arrival needs budgeting; that analogy is an inference. |
| [Pi #11058][P-split] | Opened 2026-10-16; local patch against 1.3.0; closed when read | Split-turn summarization omitted custom compaction focus from one summary path. A summarization instruction alone is weaker than deterministic rereading. |
| [Hermes #131487][H-marker] | Opened 2026-10-02; source `0a374d1674`; open when read | Reload notices reportedly carried unvalidated skill names through successive summaries. Validate recovery references against the selected snapshot. |
| [Hermes #159737][H-drift] | Opened 2026-11-24; source `ae2a81cc`; open when read | Compaction rebuilt prompt sections from changed skill/memory content, restarting a cached prefix. Retaining a source directory and using a fixed session view are separate choices. |

### Native names can change which content runs

| Harness | Collision rule in the examined documentation | Implication for the contract |
| --- | --- | --- |
| Claude Code | Plugin skills have `/plugin-name:skill-name` names. Non-plugin locations use precedence; added-directory collisions can acquire prefixes in 2.1.309 and later. | A plugin namespace is useful, but Ravel must still validate the generated identity and existing plugin names. [Skills][C-skills] |
| Codex | Same-name skills are not merged and both can appear in selectors. Config can enable or disable by exact path or name; name selectors can affect multiple entries. | A bare name does not identify one selected source. Inspection needs the resolved path and generated native name. [Skills][O-skills], [configuration][O-config] |
| Gemini CLI | Workspace beats user, extension and built-in tiers; `.agents/skills` wins over `.gemini/skills` within the same user/workspace tier. | A user or project skill can hide a same-name extension skill. An extension name alone is not evidence of skill identity. [Skills at 0.71.1][G-skills] |
| Pi | First discovered skill wins; a collision produces a warning. | Discovery order is an implicit override unless the launcher checks identities first. [Skills][P-skills] |
| Hermes | Project, local, create-directory and external tiers have precedence. Within one directory, distinct same-name skills require a relative path; plugin skills use `plugin:skill`. | Native resolution does not implement Ravel's no-precedence rule. [Skills][H-skills] |

**Design implication:** resolve Ravel identifiers before generating harness
files. Preserve a mapping from each namespaced identifier and content digest to
its native representation. Detect hidden or duplicate content instead of
treating a vendor's warning or precedence rule as Ravel's selection decision.
No particular namespace syntax is selected here.

## The Claude Code adapter (`claude-code-adapter`)

### Launch configuration

The 2.1.322 help confirms `--plugin-dir <path>` as a repeatable session-only
load, `--settings <file-or-json>`, `--setting-sources <sources>`,
`--append-system-prompt`, `--system-prompt`, `--agents <json-or-file>`,
`--add-dir`, `--model`, `--effort`, `--resume` and `--continue`.
Use the original task as the task input and account separately for additional
instructions. Appending instructions and replacing the built-in system prompt
have different effects. [CLI reference][C-cli]

A candidate native bundle has `.claude-plugin/plugin.json`,
`skills/<native-name>/SKILL.md` and `hooks/hooks.json`. Point
`--plugin-dir` at a retained session snapshot. No marketplace installation is
required for that load. Settings can instead carry the hook registrations.
The candidate must avoid registering the same hook through both routes.
[Plugin authoring][C-plugin]

`CLAUDE_CONFIG_DIR` relocates configuration, plugin and session storage.
`--setting-sources` controls the ordinary user/project/local settings layers;
managed settings still constrain launches. Additional directories give file
access, not a general configuration overlay. A sandbox trial should control
the home, config directory, working directory and managed policy observations,
rather than infer isolation from one flag. [Settings][C-settings]

The observed help warns that `--bare` skips configured/plugin hooks and
OAuth/keychain authentication. `--safe-mode` disables customizations.
`--disable-slash-commands` disables skills and commands. Those modes cannot
silently satisfy a request for native skills and hooks. Print mode also warns
that invalid settings files can be silently ignored; validate generated JSON
before relying on a launch. These are observations from 2.1.322 help, not a
real-delivery test.

### Hook declaration and events

The current hook reference declares event groups under `hooks`, with matchers
and handler arrays. A command handler has `type: "command"` and a command.
The event inventory read on the research date is:

`SessionStart`, `Setup`, `InstructionsLoaded`, `UserPromptSubmit`,
`UserPromptExpansion`, `PreSkillShellCommand`, `MessageDisplay`, `PreToolUse`,
`PermissionRequest`, `PostToolUse`, `PostToolUseFailure`, `PostToolBatch`,
`PermissionDenied`, `Notification`, `SubagentStart`, `SubagentStop`,
`TaskCreated`, `TaskCompleted`, `Stop`, `StopFailure`, `TeammateIdle`,
`ConfigChange`, `CwdChanged`, `DirectoryAdded`, `FileChanged`,
`WorktreeCreate`, `WorktreeRemove`, `PreCompact`, `PostCompact`,
`PreModelSwitch`, `PostModelSwitch`, `SessionEnd`, `Elicitation`,
`ElicitationResult`. This is the unversioned documentation inventory, not a
claim that each event was exercised in 2.1.322. [Hook reference][C-hooks]

For recovery, `SessionStart` distinguishes startup, resume, clear, compact and
fork. Its output can add context. `PreCompact` stdout can guide a summary,
with a 10,000-character cap per handler. `PostCompact` supplies the summary
but has no decision control. These are different intervention points; an
adapter should map the writing rule's actual requirement, rather than merely
match similarly named events. [Hook reference][C-hooks]

### Authentication and walk-away check

For a subscription trial in the sandbox environment, run
`claude auth login --claudeai` and complete browser sign-in. An alternative is
an owner-provisioned `CLAUDE_CODE_OAUTH_TOKEN` created by `claude setup-token`.
It has narrower capabilities than a normal login and is ignored by bare mode.
Do not substitute API-key billing and call it a subscription trial.
[Authentication][C-auth]

**Without Claude Code:** the plugin manifest, skill Markdown, hook JSON and
scripts remain readable files. `CLAUDE.md` also remains prose. The hook runner,
skill invocation, context recovery and native transcript interpretation need
Claude Code or another implementation. A retained plugin snapshot can explain
what was delivered even after the harness is gone. [Plugin layout][C-plugin]

## The Codex adapter (`codex-adapter`)

### Launch configuration

The 0.172.0 help confirms `-c/--config key=value` with TOML values and dotted
keys, `--enable`/`--disable`, `--strict-config`, `--model`, `--cd`,
`--add-dir`, `--sandbox`, `--ask-for-approval`, `--no-daemon`, resume and fork.
`--profile NAME` now layers `$CODEX_HOME/NAME.config.toml`; do not assume an
older inline-profile recipe describes this pin. Exec additionally offers
stdin input, `--ephemeral`, `--ignore-user-config` and `--ignore-rules`.
`--trust` persists trust even with `--ephemeral`, so the latter is not a
general no-write guarantee. [CLI reference][O-cli], [exec][O-exec]

Current configuration supports `developer_instructions`,
`model_reasoning_effort` and inline `hooks`. Thus
`-c 'model_reasoning_effort="high"'` is the configuration form of an effort
override; accepted levels still depend on the model.
`model_instructions_file` replaces built-in instructions; it is not an
additive skill-file flag. A launch can pass small TOML overrides, or use an
isolated Codex home containing generated `config.toml`, `hooks.json` and a
named profile. The effective layering and operator policy still need checking.
[Advanced configuration][O-advanced], [configuration reference][O-config]

For applied Markdown, `$CODEX_HOME/AGENTS.md` is a documented global
instruction source, with `AGENTS.override.md` taking priority when present.
A generated isolated home can use that mechanism, subject to the instruction
budget above. Account for existing global and project instructions explicitly
instead of silently replacing them. [Instruction discovery][O-instructions]

Native local skills use `.agents/skills` in repository ancestors and the
user's home, plus admin and bundled locations. Relocating `CODEX_HOME` alone
does not establish that all other discovery roots are hidden. An isolated-home
trial must account for those roots. [Build skills][O-skills]

No Claude-style `--plugin-dir` was present in the observed CLI help. Codex
documents local marketplaces and enabled plugin identities; installation and
refresh are stateful operations. Its app server separately offers
`skills/extraRoots/set` for process-level extra roots and per-CWD extra roots
when listing skills. That is an explicit protocol integration candidate, not
an argument accepted by the ordinary CLI. A prompt catalogue with direct
snapshot paths remains an alternative when native discovery cannot be
configured without unwanted state. [Configuration][O-config],
[app-server methods][O-server]

### Hook declaration and events

Codex reads `hooks.json` beside active configuration layers, including
`$CODEX_HOME/hooks.json`, and equivalent inline TOML. Trusted project layers
can supply hooks; user hooks have their own trust requirement. Current events:

`SessionStart`, `SessionEnd`, `UserPromptSubmit`, `PreToolUse`,
`PermissionRequest`, `PostToolUse`, `PreCompact`, `PostCompact`,
`SubagentStart`, `SubagentStop`, `Stop`, `Interrupt`, `PreModelRequest`,
`PostModelRequest`. [Hooks][O-hooks]

The current contract supports command and MCP handlers; prompt and agent
handler forms are parsed but skipped. Multiple matching command handlers run
concurrently. Duplicate registrations can execute twice. Non-managed hooks
need review of their definition hash. The 0.172.0 help exposes
`--dangerously-bypass-hook-trust` for automation that has already vetted them;
that is a separate trust choice, not something merely copying a file
accomplishes. `features.hooks` can disable the subsystem. Inspection needs to
show whether a hook is configured, trusted and enabled. [Hooks][O-hooks]

### Authentication and walk-away check

Run `codex login` with the intended sandbox Codex home, completing ChatGPT
browser sign-in. Cached authentication can live in `auth.json` under
`CODEX_HOME` or in a credential store, according to
`cli_auth_credentials_store`. Use `codex login status` to verify the selected
method when the trial runs. API-key login selects usage billing rather than
the subscription. No credential was read or copied for this survey.
[Authentication][O-auth]

**Without Codex:** `AGENTS.md`, skills, TOML, hook JSON and helper scripts
remain ordinary readable files. They explain the intended inputs and
registrations, but do not execute themselves. Keeping the selected skills and
delivery mapping outside a mutable plugin installation avoids requiring that
installation to understand a historical session. This is a design implication
of the documented file interfaces. [AGENTS.md][O-instructions],
[configuration][O-advanced]

## The Gemini CLI adapter (`gemini-cli-adapter`)

### Launch configuration

The 0.71.1 help confirms `--model`, `--prompt`/`-p` for headless input,
`--prompt-interactive`/`-i`, `--extensions`/`-e`, `--include-directories`,
`--resume`, `--session-file`, `--approval-mode`, `--policy`,
`--admin-policy`, `--sandbox` and `--skip-trust`. The extensions argument
selects extensions by name. The help establishes no arbitrary-path equivalent
of Claude's `--plugin-dir`.

There is no `--effort` option in that help. The tagged settings instead expose
`modelConfigs.customOverrides` and `modelConfigs.customAliases`; generation
configuration carries `thinkingConfig.thinkingLevel` or `thinkingBudget`
depending on the model family. An adapter must select a model-compatible
setting instead of copying Claude's flag or Codex's effort string.
[Configuration at 0.71.1][G-config]

Tagged configuration documents three useful environment controls:

- `GEMINI_CLI_HOME=/session/root` makes the user configuration/storage directory
  `/session/root/.gemini`. Passing `/session/root/.gemini` would introduce an
  extra `.gemini` level.
- `GEMINI_CLI_SYSTEM_DEFAULTS_PATH` points to a low-precedence defaults file.
- `GEMINI_CLI_SYSTEM_SETTINGS_PATH` points to system settings that override
  other settings files. It is not just an additive low-priority overlay.

An adapter candidate can generate the isolated `.gemini/settings.json` and
retain explicit extension content under `.gemini/extensions`. A second option
is a launch-specific system-settings path, with its stronger precedence made
visible. Neither requires editing the owner's real home. The appropriate
relationship with existing enterprise settings is still a design question.
[Configuration at 0.71.1][G-config]

An extension uses `gemini-extension.json`, can carry `GEMINI.md`,
`skills/<name>/SKILL.md`, agent files and `hooks/hooks.json`. Hooks are not
fields of the extension manifest. `gemini extensions link <path>` is a
registration operation in the selected home, not a session-only load flag.
Using it in a generated home is different from modifying the owner's home.
Extension subprocess environment filtering also means a parent environment
variable is not automatically available to every extension component.
[Extension reference at 0.71.1][G-extension]

`GEMINI_SYSTEM_MD` replaces the built-in system prompt. A missing configured
file errors. It should not be mistaken for “append this applied skill.” The
native context mechanism instead uses `GEMINI.md` and configurable
`context.fileName`. A generated context file or extension can carry applied
guidance while keeping the built-in prompt. These remain candidates until the
real trial verifies loading and precedence. [System prompt at 0.71.1][G-system],
[configuration][G-config]

### Hook declaration and events

The tagged hook reference uses settings `hooks.<Event>[]`, matcher groups and
command handlers, or an extension's `hooks/hooks.json`. Its events are:

`BeforeTool`, `AfterTool`, `BeforeAgent`, `AfterAgent`, `BeforeModel`,
`AfterModel`, `BeforeToolSelection`, `SessionStart`, `SessionEnd`,
`Notification`, `PreCompress`. `hooksConfig.enabled` and disabled hook names
also affect execution. [Hook reference][G-hooks], [configuration][G-config]

Handlers exchange JSON over stdin/stdout. Exit 2 can block appropriate events;
other nonzero exits warn and continue. `AfterAgent` can reject a response and
request another attempt. Startup is advisory, `SessionEnd` is best effort,
and `PreCompress` cannot control compression. These distinctions are material
to writing-rule checks and recovery. The same script cannot assume that every
event shares the same rejection or reinjection semantics. [Hooks][G-hooks]

### Authentication and walk-away check

Start `gemini` with the trial's home/configuration roots and choose **Sign in
with Google**, using the account associated with Google AI Pro/Ultra if that
is the intended subscription. Organization accounts can require a Cloud
project. The credentials are cached for later use. The authentication website
documents API keys and Vertex as headless options; it does not establish this
survey's desired isolated subscription headless trial. That path needs a real
test after interactive sign-in. The owner has not supplied that sign-in here.
[Authentication][G-auth]

**Without Gemini CLI:** context Markdown, skill resources, extension manifest,
settings and hook scripts remain readable. The skill activation tool, trust
decisions and hook dispatch need the harness. Retain the generated extension
and settings together to explain how a session was configured.
[Extension layout][G-extension]

## Prompt-only delivery for other harnesses (`skill-selection`)

### Pi

Prompt-only delivery is usable for ordinary guidance and explicit requests to
read resources when the read tool can reach them. Native Pi advertises skill
metadata and reads full content on demand, which supports that general usage.
The native CLI also documents `--skill`, `--extension`/`-e`,
`--append-system-prompt`, `--no-skills` and `--no-extensions`; explicit
skill/extension paths can remain enabled when discovery is disabled. Those
flags show a possible future adapter, not work included by this brief.
[Skills][P-skills], [CLI][P-cli]

Pi's extension API includes `session_start`, `before_agent_start`, tool events
and compaction events such as `session_before_compact`, `session_compact` and
`session_compact_failed`. A loaded extension can react deterministically where
a pasted instruction cannot. Therefore prompt-only delivery does **not** meet
issue 4's native hook goal on Pi. An explicit user action or separate extension
is the alternative; a skill that requires that hook must report the missing
capability rather than claim that prose installed it. [Extensions][P-extension]

No universal Pi subagent inheritance rule was established. Do not attribute
the behaviour of an optional extension or a fresh `pi` subprocess to the whole
harness. Its compaction failure evidence is [#11058][P-split], above.

**Without Pi:** skill Markdown and references remain readable, extension code
remains inspectable, and the append-only JSONL session records retain raw
entries. Reconstructing the exact model-visible projection requires Pi's
session semantics; raw storage is not proof that all content reached the model
after compaction. [Compaction][P-compact]

### Hermes

Prompt-only delivery is likewise usable for guidance with sufficient tools and
file access. Hermes offers native `skill_view`, external skill directories and
preloading through `-s`; those facilities are not created by copying their
names into a prompt. A native preloaded body can live in the system prompt,
whereas conversation-loaded bodies can be pruned and require rereading.
[Skills][H-skills], [CLI][H-cli], [compression][H-compress]

The CLI documentation's cache-stable preload description sits beside the open
prompt-rebuild report cited above. The trial needs to check which bytes survive
compression on the selected revision; the documentation alone does not prove
that a running session always uses an immutable skill view. [CLI][H-cli],
[reported rebuild][H-drift]

Hermes has native hooks, including CLI/plugin tool interception and shell
hooks in a profile's `config.yaml`. Gateway `HOOK.yaml`/`handler.py` hooks are
a different facility and do not run in the ordinary CLI. This defeats both
“Hermes has no hooks” and “one pasted hook declaration configures Hermes.”
Prompt-only delivery does **not** satisfy issue 4's executable hook goal.
The explicit alternatives are operator-provided native configuration, a future
adapter, or refusal of a required hook capability. [Event hooks][H-hooks]

Native external directories can be writable and native discovery silently
skips nonexistent directories. Ravel's required-skill validation cannot defer
to that behaviour. Native duplicate-name rules are in the contract section;
the recovery-marker and prompt-drift incidents are [#131487][H-marker] and
[#159737][H-drift]. [Skills][H-skills]

No cross-provider exact prompt-size ceiling or universal delegation inheritance
guarantee was found. **Without Hermes:** Markdown skills and resources,
`config.yaml`, hook manifests and Python/shell handlers remain legible. Native
dispatch, consent and compression are lost. A user can still read the guidance;
a gateway hook directory alone does not explain CLI behaviour.
[Skills][H-skills], [event hooks][H-hooks]

## The configuration prototype (`configuration-experience`)

The prototype should make the following facts visible. These are research
implications for an inspection design, not new public field names.

| Inspection subject | What the reader needs to distinguish |
| --- | --- |
| Route | Harness executable, version checked, interactive/headless/protocol mode, model and effort. A flag accepted by one mode may not apply in another. |
| Selected skills | Applied versus available, namespaced Ravel identifier, generated native identity, exact snapshot/resource digest, loading order and collision result. |
| Delivery | Inline prompt body; prompt catalogue plus readable files; native skill; durable context/instruction file; plugin/extension; hook configuration. One launch can use several. |
| Authority | User-message guidance, added developer/system instructions, or executable event handling. Do not label all three “enforced.” |
| Recovery | Fresh start, resume, compaction and delegated child behaviour, each separately verified or marked unknown; truncation/catalogue budgets and reread source. |
| Hooks | Event, handler type, executable dependencies, retained script path, trust/enabled state, timeout and effect of rejection, failure or malformed output. |
| State | Temporary/generated configuration versus a persistent registration; discovered user/project/admin sources; whether existing native hooks could run twice. |
| Capacity | Prepared prompt bytes, transport, known model limit and reserved overhead; estimated token size labelled as an estimate. Unknown capacity is explicit. |
| Authentication | Intended subscription method and whether the isolated-home real trial succeeded. Show no credentials. |
| Exact prompt | The unmodified caller task and all launcher-generated text, including text that directs later file reads. Distinguish this from the full eventual provider request. |
| Inspection effects | Static inspection versus evaluated preview. Configuration evaluation can read files or run a harness; neither is a passive static read. |
| Remaining gaps | Missing file access, absent hook mapping, native shadowing, unverified recovery, unsupported invocation mode or unavailable authentication, with a concrete alternative or refusal. |

Showing the exact initial prompt alone is insufficient: a native skill can load
later, hooks can inject context, and a resume can reuse stored state. A useful
preview pairs that prompt with the selected snapshot and generated
configuration. Ordinary logs need only identifiers, sizes and outcomes; prompt
bodies stay opt-in, as issue 6 requires. [Ravel requirements][R6]

## Search limits and remaining verification

The search covered vendor documentation, pinned local CLI help, tagged Gemini
documents, pinned Pi/Hermes documents, and issue searches for instruction loss,
compaction, skills and oversized requests in the five upstream repositories.
It is not an exhaustive issue census. Closed reports above retain historical
value; none establishes a current reproduction by this researcher.

No primary source found in this bounded search established:

- One fixed maximum prompt size valid across all models and modes of any of
  these five harnesses.
- A cross-harness guarantee that every arbitrary pasted skill is restored
  verbatim after compaction or transferred to every delegated agent.
- A documented ordinary Gemini CLI flag that loads an arbitrary extension
  directory for one session as Claude's `--plugin-dir` does.
- A current ordinary Codex CLI counterpart to app-server
  `skills/extraRoots/set`, or a native guarantee of unlimited skill-body replay.
- A universal Pi/Hermes child-agent inheritance contract, or proof that a
  prompt alone can register either harness's executable hooks.
- A successful authenticated subscription trial under an isolated home for
  any harness in this session. Gemini sign-in remains a planned later trial.

These are confidence limits, not claims that an undocumented mechanism cannot
exist. The adapter leaves can resolve them with bounded trials: check loading
and collisions; trigger explicit/automatic compaction; resume with the same
snapshot; delegate with isolated context; exercise hook success, rejection and
failure; and exceed transport/context budgets in controlled fixtures. Fake CLI
tests can establish command construction, not model adherence or native
runtime behaviour. Keep their reports separate from real trials.

The codebase-memory CLI refused to start because an unverified or
pre-coordination generation was active. No Ravel source-code discovery or
structural conclusion relied on that unavailable graph. Repository context
here comes from the glossary, cited decision records, task brief, tool pins and
Taskfile, all read as documents.

## Primary sources

Reference links below identify the precise pages used. Unversioned pages were
retrieved 2026-11-26; tagged and commit links retain the revision named above.
Issue dates, reported versions and observed states are recorded in the failure
table. Local help observations are explicitly labelled throughout.

[R4]: https://github.com/Linkuistics/Ravel/issues/4
[R6]: https://github.com/Linkuistics/Ravel/issues/6
[C-cli]: https://code.claude.com/docs/en/cli-reference
[C-settings]: https://code.claude.com/docs/en/settings
[C-skills]: https://code.claude.com/docs/en/skills
[C-memory]: https://code.claude.com/docs/en/memory
[C-agents]: https://code.claude.com/docs/en/sub-agents
[C-hooks]: https://code.claude.com/docs/en/hooks
[C-plugin]: https://code.claude.com/docs/en/plugins/create
[C-auth]: https://code.claude.com/docs/en/authentication
[C-idle]: https://github.com/anthropics/claude-code/issues/98747
[C-overflow]: https://github.com/anthropics/claude-code/issues/104951
[O-cli]: https://learn.chatgpt.com/docs/cli/reference
[O-exec]: https://learn.chatgpt.com/docs/non-interactive-mode
[O-config]: https://learn.chatgpt.com/docs/config-file/config-reference
[O-advanced]: https://learn.chatgpt.com/docs/config-file/config-advanced
[O-skills]: https://learn.chatgpt.com/docs/build-skills
[O-hooks]: https://learn.chatgpt.com/docs/hooks
[O-auth]: https://learn.chatgpt.com/docs/auth
[O-instructions]: https://learn.chatgpt.com/docs/agent-configuration/agents-md
[O-agents]: https://learn.chatgpt.com/docs/agent-configuration/subagents
[O-server]: https://learn.chatgpt.com/docs/app-server
[O-retained]: https://github.com/openai/codex/issues/63017
[O-delegate]: https://github.com/openai/codex/issues/45343
[O-overflow]: https://github.com/openai/codex/issues/64124
[G-config]: https://github.com/google-gemini/gemini-cli/blob/v0.71.1/docs/reference/configuration.md
[G-system]: https://github.com/google-gemini/gemini-cli/blob/v0.71.1/docs/cli/system-prompt.md
[G-extension]: https://github.com/google-gemini/gemini-cli/blob/v0.71.1/docs/extensions/reference.md
[G-skills]: https://github.com/google-gemini/gemini-cli/blob/v0.71.1/docs/cli/skills.md
[G-hooks]: https://github.com/google-gemini/gemini-cli/blob/v0.71.1/docs/hooks/reference.md
[G-agents]: https://github.com/google-gemini/gemini-cli/blob/v0.71.1/docs/core/subagents.md
[G-auth]: https://geminicli.com/docs/get-started/authentication/
[G-headless]: https://geminicli.com/docs/cli/headless/
[G-count]: https://github.com/google-gemini/gemini-cli/issues/16070
[G-intent]: https://github.com/google-gemini/gemini-cli/issues/21890
[G-overflow]: https://github.com/google-gemini/gemini-cli/issues/29777
[P-skills]: https://github.com/earendil-works/pi/blob/5d0823bb363114c23742425f8817b775ed366dbe/packages/coding-agent/docs/skills.md
[P-cli]: https://github.com/earendil-works/pi/blob/5d0823bb363114c23742425f8817b775ed366dbe/packages/coding-agent/docs/cli.md
[P-extension]: https://github.com/earendil-works/pi/blob/5d0823bb363114c23742425f8817b775ed366dbe/packages/coding-agent/docs/extensions.md
[P-compact]: https://github.com/earendil-works/pi/blob/5d0823bb363114c23742425f8817b775ed366dbe/packages/coding-agent/docs/compaction.md
[P-split]: https://github.com/earendil-works/pi/issues/11058
[H-skills]: https://github.com/NousResearch/hermes-agent/blob/04be1bc06ba9fb3a7326679b0036bb65daaeda85/website/docs/user-guide/features/skills.md
[H-cli]: https://hermes-agent.nousresearch.com/docs/user-guide/cli
[H-hooks]: https://github.com/NousResearch/hermes-agent/blob/04be1bc06ba9fb3a7326679b0036bb65daaeda85/website/docs/user-guide/features/hooks.md
[H-compress]: https://hermes-agent.nousresearch.com/docs/developer-guide/context-compression-and-caching
[H-marker]: https://github.com/NousResearch/hermes-agent/issues/131487
[H-drift]: https://github.com/NousResearch/hermes-agent/issues/159737
