# Skill delivery design review

Review `skill-delivery-contract-k47`, 2026-11-28. This is an inspection of
`skill-contract-k22` at `02427ef187318137b768c8466878c08230b62ec7` and
`skill-delivery-contract-k46` at
`c9decf2fa9ca404071dc69063a23971584921d41`. It produces findings, not fixes.

The design needs repair before the implementation leaves rely on it. Three
findings prevent the specified delivery or the agreed pack conversion. Five
more leave material gaps in the delivery guarantees or contradictory rules
for implementers. P1 means a direct obstacle to acceptance. P2 means a
material risk or an unclear contract that needs integration.

## Findings

### F1 — P1: Codex hashes a normalized identity, not the declaration as written

**Location:** [Codex delivery](specs/skill-discovery.md#codex), lines 796–800.

The specified SHA-256 of compact, key-sorted declaration JSON is not a complete
recipe for the hash that Codex 0.172.0 compares with `trusted_hash`.
[`hook_hash`](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/hooks/src/engine/discovery.rs#L985-L1008)
builds a new identity: the snake-case `event_name`, the effective matcher and
a group with exactly one normalized handler. The handler has an effective
timeout and async value; default context limits are normalized. That identity
passes through TOML before
[`version_for_toml`](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/config/src/fingerprint.rs#L54-L66)
sorts and hashes its JSON representation, and the stored value has the
`sha256:` prefix. The upstream
[hash helper in the hook-list tests](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/app-server/tests/suite/v2/hooks_list.rs#L43-L78)
independently states the same normalized input.

For example, hashing the written `hooks.SessionStart` array omits
`event_name: "session_start"`; hashing its command object omits the enclosing
matcher group too. Either differs even if key sorting is correct. A trust
entry must also use Codex's source/event/group/handler key, built by
[`hook_key`](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/hooks/src/lib.rs#L124-L134).
Session flags use the synthetic configuration path
`/<session-flags>/config.toml` on Unix.

**Consequence:** implementing the stated recipe can leave every generated
hook untrusted on the very version the design names. This is separate from
the documented risk of a future upgrade changing the hash.

**Smallest useful correction:** specify the normalized hash input, encoding,
prefix and state key, with a pinned expected example from Codex's own
representation. Keep the real trust smoke as additional acceptance evidence.

### F2 — P1: The Gemini overlay is placed one directory too high

**Location:** [Gemini CLI delivery](specs/skill-discovery.md#gemini-cli),
lines 815–826; the glossary's **Session home** entry; the harness-channel view.

The design sets `GEMINI_CLI_HOME` to the directory whose immediate entries
are links to `~/.gemini` entries, plus `extensions`. Gemini 0.71.1 treats
that variable as a replacement for the user's home.
[`homedir`](https://github.com/google-gemini/gemini-cli/blob/v0.71.1/packages/core/src/utils/paths.ts#L18-L29)
returns its value, then
[`Storage.getGlobalGeminiDir`](https://github.com/google-gemini/gemini-cli/blob/v0.71.1/packages/core/src/config/storage.ts#L50-L75)
appends `.gemini`. The two vendor surveys already distinguish these levels.

For `GEMINI_CLI_HOME=/session/root`, Gemini reads
`/session/root/.gemini/settings.json` and
`/session/root/.gemini/extensions`, not the specified
`/session/root/settings.json` and `/session/root/extensions`.

**Consequence:** neither the owner's settings and sign-in nor the generated
extension loads from the layout as stated. The fake-harness acceptance row
also describes the wrong level, so it could approve this implementation.

**Smallest useful correction:** distinguish the temporary home root from its
`.gemini` overlay directory in the spec, glossary, view and acceptance case.
The agreed link and cleanup trade-offs can remain.

### F3 — P1: Mechanical conversion cannot preserve the writing hooks on Gemini

**Location:** [Hook mapping](specs/skill-discovery.md#hooks-on-each-harness),
lines 870–894; `pack-form-k28`'s acceptance; the node's requirement that
launch-time hooks work on every supported harness.

The writing pack's
[Claude hook file](../../skills/communication/plugins/communication/craft/technical-communication/hooks/hooks.json)
and
[Codex hook file](../../skills/communication/plugins/communication/craft/technical-communication/harnesses/codex/hooks.json)
declare six events. Their required conversion is:

| Current event | Form event and behavior | Gemini result under the design |
|---|---|---|
| `SessionStart` | `session-start`: run code that checks the off switch, logs the start and injects the instruction | `run` refuses |
| `SubagentStart` | `delegate-start`: the same code, with delegate identity | `run` refuses |
| `UserPromptSubmit` | `prompt`: inject the reminder, respecting the off switch | A `run` handler can carry it |
| `PostToolUse` | `after-write`: run the document check and return feedback | A `run` handler can carry it |
| `Stop` | `reply`: run the reply recorder | A `run` handler can carry it, subject to the declared real-trial gap |
| `SubagentStop` | `delegate-reply`: run the delegate reply recorder | Every handler refuses |

The first two handlers do more than inject static text. In
[`tc_hook.py`](../../skills/communication/plugins/communication/craft/technical-communication/scripts/tc_hook.py),
lines 312–343, start events call `log_start`, reply events call `log_reply`,
and `main` checks the off file before either. Changing start handlers to
`inject` loses those behaviors and their switch. Moving the skill to
`available` loses all its launch hooks. Neither is the mechanical,
meaning-preserving conversion that `pack-form-k28` requires.

**Consequence:** the agreed refusal policy and the agreed pack acceptance
cannot both hold. A complete writing skill would refuse every Gemini launch.

**Smallest useful correction:** reconcile this concrete incompatibility in
integration. The owner's later decision below authorizes narrowing full
support to capable harnesses. That can mean classifying Gemini's writing-hook
support as limited and routing those kinds elsewhere, with the spec and task
acceptance updated together. Alternatively, delivery would need a mechanism
that preserves the behavior. Do not delete events or treat offering the skill
as available as equivalent behavior.

### F4 — P2: Native delivery does not reach every delegate as promised

**Location:** [Native delivery table](specs/skill-discovery.md#native-delivery-on-a-supported-harness),
lines 749–757; [delegation](specs/skill-discovery.md#delegates-compaction-and-continuations),
lines 974–983; the native-channel ADR.

Codex's
[`inherited_developer_instructions`](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/agent/child_config.rs#L176-L183)
prefers `multi_agent_v2.subagent_developer_instructions` when configured.
The same child-configuration module applies a requested role after deriving
the child, and
[role overrides](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/agent/role.rs#L171-L188)
can replace `developer_instructions`. A fresh child using either path can
lose the whole Ravel preamble and catalogue. The design specifies no Codex
recovery injection for this case.

Gemini's
[local executor](https://github.com/google-gemini/gemini-cli/blob/v0.71.1/packages/core/src/agents/local-executor.ts#L664-L675)
omits extension context when the agent sets `includeExtensionContext: false`.
The pinned built-in
[skill-extraction agent](https://github.com/google-gemini/gemini-cli/blob/v0.71.1/packages/core/src/agents/skill-extraction-agent.ts#L410-L425)
does so. This contradicts the statement that the extension context reaches
each delegate, even after the home layout is repaired.

**Consequence:** the default delegation path can work while another ordinary
native path loses unconditional skills and triggers. An inherited environment
variable alone supplies neither the instruction to recover nor proof that
the model can read it.

**Smallest useful correction:** preserve the delivery on the supported child
paths, or name the excluded paths and their alternative or refusal in the
gaps and inspection. Include role-configured fresh Codex children and the
Gemini exclusion in acceptance, rather than checking one default child only.

### F5 — P2: Configured native switches can suppress all generated hooks

**Location:** [Native delivery](specs/skill-discovery.md#native-delivery-on-a-supported-harness)
and [gaps](specs/skill-discovery.md#gaps-of-each-harness).

Registering and trusting a hook does not enable its subsystem. Codex builds
[`HooksConfig.feature_enabled`](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/session/mod.rs#L6351-L6382)
from `features.hooks`. Gemini only initializes the hook system when
[`getEnableHooks()` is true](https://github.com/google-gemini/gemini-cli/blob/v0.71.1/packages/core/src/config/config.ts#L1571-L1575),
and its CLI takes that value from `settings.hooksConfig.enabled`. Its registry
also honors disabled hook names. The overlay deliberately retains those
settings. Claude's documented
[`disableAllHooks`](https://code.claude.com/docs/en/hooks#disable-or-remove-hooks)
can suppress generated settings hooks too. The survey records these controls.

The delivery contract specifies neither an enablement action nor an explicit
gap or refusal for these states. The existing workspace-trust and upgrade-hash
gaps do not cover them. This is also independent of F1.

**Consequence:** an applied skill can pass the route's capability check, then
receive no hook execution even on the pinned harness with a correct hash.

**Smallest useful correction:** define how delivery handles the effective
disabled state. If the adapter cannot establish it before launch, disclose
that limitation and its explicit remedy instead of claiming the hooks run.
Do not silently override an owner's disabling choice.

### F6 — P2: Claude's available-skill channel can omit the triggers

**Location:** [Claude delivery](specs/skill-discovery.md#claude-code),
lines 764–775; [bounds](specs/skill-discovery.md#bounds); the native-channel ADR.

Claude receives no catalogue in the appended system file. Its native skill
listing is therefore the only unconditional delivery of the available-skill
descriptions. The official
[skill listing documentation](https://code.claude.com/docs/en/skills#skill-descriptions-are-cut-short)
states a total budget of 1% of the context window: when it overflows, names
remain but descriptions can be dropped. The individual 1,536-character cap
does not reserve enough room for all descriptions. The combined survey
records this budget as unmeasured on the pinned binary.

A selection of many long but valid descriptions can pass the 1,024-skill
count and 1 MiB record bounds while exceeding the native listing budget.
Native skills that Ravel did not deliver also compete for that budget. The
gaps table contains no trigger-budget limitation.

**Consequence:** a skill can be listed by name while the model lacks the
description needed to select it for an unnamed task. Re-listing after
compaction does not restore a description that the listing itself omits.

**Smallest useful correction:** account for or independently carry the
delivered triggers, or disclose the budget loss with an explicit alternative
or refusal. Establish the pinned version's behavior in the adapter trial;
the unversioned documentation is evidence of risk, not a measurement of
2.1.322.

### F7 — P2: The session-start mapping lacks a rule for native clear and fork

**Location:** [Form hook object](specs/skill-discovery.md#hooks), line 260;
[native event table](specs/skill-discovery.md#hooks-on-each-harness), line 872;
native hook-object table, line 903.

The form promises `session-start` after a clear. The Codex cell lists only
`startup`, `resume` and `compact`. The pinned
[`SessionStartSource`](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/hooks/src/events/session_start.rs#L23-L41)
includes `Clear` and `Fork` too, and
[session initialization](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/src/session/session.rs#L2164-L2181)
uses those values. The object table copies native `source`, although `fork`
is outside the form's stated four values.

**Consequence:** an implementer can follow the table and miss the required
clear event, or forward `fork` into a handler that correctly expects the
form's closed set. The alternative of discarding fork also needs a stated
continuation rule. A fork is not always a delegate; Codex's hook runtime
distinguishes those cases.

**Smallest useful correction:** define the clear mapping and the normalization
or treatment of fork, then align both tables and the form's source field.
Check Claude's documented fork source against the pinned binary in the same
acceptance case rather than silently passing an unknown value there too.

### F8 — P2: Shared source rules still contradict the new Lua contract

**Location:** [Default directory](specs/skill-discovery.md#default-skill-directory),
lines 1343–1391 and 1490–1503; the two headings named “The preamble”.

This section expressly serves both languages. Its opening correctly says
Lua reads installed sources unless `defaults` is false. But the installation
record subsection still says Ravel reads the record **only** when settings
name no `sources` (line 1389), and its isolation remedy says `"sources": []`
or naming one's own sources removes the installed set (lines 1499–1503).
Those are Rhai rules. Under Lua, configured sources add to the installed set,
including an explicitly empty array. The upgrade row “delivers the other
sources and refuses nothing” also needs its language/selection condition:
Lua must refuse when a selected namespace disappeared.

The added Lua “The preamble” heading at line 663 also takes the old
`#the-preamble` anchor. The Rhai heading at line 1779 becomes
`#the-preamble-1`. The shared read-access paragraph at line 2089 still links
an unreadable-resource report to the first anchor, which now gives Lua
record recovery instead of Rhai mandatory-file and descriptor recovery.
The link resolves but reaches the wrong contract.

**Consequence:** an implementer can read two incompatible instructions for
whether to consult the installation record and what an empty source array
means. A reader following the Rhai recovery reference reaches the Lua rules.
These are executable semantics and recovery instructions, not wording
preferences.

**Smallest useful correction:** scope each retained Rhai-only clause, and give
the two preambles distinct stable anchors with reconciled callers. Preserve
Rhai 2.0.0 semantics while making the Lua exceptions unambiguous.

## Owner decision: full skill support requires a hook-capable harness

**Location:** [Prompt delivery](specs/skill-discovery.md#delivery-through-the-prompt),
[hook refusal](specs/skill-discovery.md#hooks-on-each-harness), the generic
harness gaps and the exclusion of executable generic-harness plugins.

During this review, the owner observed that the writing skill is unconditional
and that refusing its hooks makes every generic route unusable for that policy.
Moving the writing skill to `available` would remove its unconditional behavior
and its hooks, so it would not solve the problem.

The owner proposed using non-subscription API services through a harness that
provides hooks, accepting less emphasis on “any harness”. The session recommended
requiring a hook-capable harness for unconditional skills with hooks, routing
API services through such a harness where supported, and retaining arbitrary
command launches with explicit limits. The owner answered:

> Yes—narrow the full-support promise

**Settled boundary:** the model service and the harness are separate choices.
The full skill contract requires a harness route whose adapter carries the
required events and handlers. An API-billed service can use that route where
the harness supports the service. An arbitrary command remains launchable,
but prompt delivery alone does not provide executable hooks. A route that
cannot carry a required handler still refuses; the remedy is a capable
harness route, not weakening an unconditional skill.

The integration must make this distinction explicit in the spec, inspection,
gaps and migration guidance. It should show a concrete API-service route
through an existing hook-capable harness when supported by the intended
service. No particular service or new harness support was selected here, and
no provider configuration or authenticated trial was inspected. A configurable
generic hook bridge is not required by the settled scope.

This is an owner-accepted trade-off, not a ninth unresolved finding. It gives
integration an authorized remedy for F3 as well: state which harnesses carry
the complete writing policy, retain explicit limitations elsewhere, and
reconcile the original acceptance with that boundary. The writing skill's
meaning stays intact.

## Answers to the review questions

| Task question | Result and evidence |
|---|---|
| Can the adapters build the specified channels? | Findings F1, F2 and F5. The owner decision above settles the generic-hook support boundary. No additional finding against Claude's plugin-folder, appended-file or inline-settings mechanisms: both vendor surveys record the required 2.1.322 controls. Codex session flags and trust-state layers exist in the pinned source. Their availability does not establish correct generation. |
| Does the Codex hash match, and can hooks run twice or never? | F1 and F5. The design registers Ravel hooks through one channel, so no additional internal-duplication finding is supported. Independent native copies can still run twice; the existing Claude gap explicitly requires disabling that native plugin. Fail-open handler errors, payload limits and removal of the canonical executable are already disclosed causes of no effect. |
| Do the event rows and payload rows match? | F7 concerns session start. The other event names have native counterparts or are expressly not carried. Claude paths use `file_path`/`notebook_path`; Codex receives the patch input and its stop schemas use `last_assistant_message`; Gemini write tools use `file_path` and `AfterAgentInput` uses `prompt_response`. The form metadata comes from Ravel, while native `cwd`, session and agent IDs supply event data. Codex's shared session identity is confirmed by `Session::session_id`; Gemini has no delegate ID channel. Native absolute/relative paths must be converted to the promised absolute paths. No additional payload-name finding is supported. Claude's optional model field needs care: current documentation reports it on SessionStart, while the table deliberately says null; the pinned trial must resolve that informational limitation. |
| Can the four packs' writing hooks convert and run everywhere? | F3 supplies the event-by-event map from the writing pack. It is a concrete acceptance conflict, not a request to add speculative hooks. |
| Do the size bounds hold together? | No additional finding. Three ordinary 60,000-byte ASCII skill files are each below 65,536 bytes. Their roughly 180,000-byte preamble fits a 1 MiB record but cannot fit one Linux 131,072-byte argument including its NUL. The spec explicitly requires a pre-launch `skill_limit_exceeded` for the Codex developer argument. On macOS the relevant bound is the combined argument/environment budget, so individually admissible files likewise need the stated later check. These are derivations, not executions or measurements. F6 is a separate native context budget that byte checks do not handle. |
| Can forbidden bodies or caller bytes reach a record, notice, logs or inspect-config? | No additional unacknowledged flow found in the specified generated channels. The record is built from captured skills after evaluation and contains no original-prompt value. Available entries and native pointers contain descriptions and locations, not bodies. Marker-origin text has placeholders in the notice. There is an explicit, agreed exception: a route function can copy `request.originalPrompt` into a literal argument, and the notice then reveals it; `print` can reveal it too. The preview warns about a whole-prompt copy only. Thus absolute prose saying that no notice ever contains a prompt must be read with that exception; the design offers no general secret detector. Static inspection must render route markers symbolically, as the routing contract states. No privacy trial ran. |
| Can static inspection know the selection and limitations of a function without calling it? | No, and no additional finding is raised. Lines 1053–1055 explicitly show conditional defaults and the function's location. A function can choose another adapter or skill set from request data, so only the evaluated preview can show the actual result. Defaults and any refusal inferred from them must remain conditional in text and JSON, including with `--kind`; they are not a certificate that the function will return that route. |
| Do skills survive compaction, fresh context and delegation? | F4 and F6 identify missing native guarantees. The ordinary Codex developer channel is reconstructed, and the Gemini main chat rebuilds initial context through `getInitialChatHistory` after compression. Gemini extension context is Tier 2 user-message context, not a system instruction, but reconstruction supplies a recovery path. Claude's main appended file is a durable channel; its interactive child instead needs the short pointer and a record read. This review does not prove compliance after that child's own compaction. Generic prompt loss and external resumes already have named gaps. |
| Is Rhai unchanged, and are rules and links coherent? | F8 identifies clauses that need scoping and an anchor redirected to the wrong contract. No additional intended change to Rhai 2.0.0 is supported: version-1 settings, pre-worker preparation, descriptor recovery, request fields and native-only behavior remain explicitly retained. The current `skills::command::output` reads settings and resolves sources without loading a configuration script, confirming the old standalone boundary. This is source inspection, not a regression run. |
| Are the slices, glossary and Grove bare names consistent? | F2, F3 and F8 identify the material contradictions. No additional namespace or Grove-prompt finding: a delivered unique bare name maps to its identifier, and Grove 22.14.0 calls names without fixing a namespace. The configured selection must include each needed kind and craft skill. No caller-task parser or Grove change is required for that map. |

## Design assessment

The responsibility boundaries are supported by the artifact: the worker chooses
references, source capture owns immutable resources, delivery owns native
representations, and supervision owns process lifetime. The existing command-line
seam plus real-harness trials provides concrete substitution needs without a
new service or public adapter assembly protocol. No additional seam or ADR split
is warranted by this review.

Required behavior remains unresolved at F1–F8. State ownership is otherwise
explicit: content records persist, Gemini's overlay is per-session, and the
documented replacement-file loss and fail-open hooks are visible trade-offs.
The ADRs distinguish authoring, identity, acquisition, selection, transport and
lifetime; no material redundant ADR is supported. Native representations add
maintenance coupling, which the ADR already acknowledges. The hook incompatibility
needs an owner decision, not a speculative extension system or an unreviewed
change to the pack's meaning.

## Evidence and limits

The review read the specification, cited ADRs, glossary and editable views
before the producer logs. It then compared the combined research and both
vendor surveys, the existing design-evidence record, the writing hook sources
and Ravel's source boundaries. Ravel source inspected includes
`src/skills/command.rs`, `src/skills/launch.rs`, `src/skills/bounds.rs`,
`src/adapters.rs`, `src/selection.rs`, `src/run.rs` and `src/environment.rs`,
under `launcher/crates/ravel/`. None of the new Lua delivery is implemented yet.

Vendor sources were read from official release-tag archives downloaded for
inspection only. Their archive SHA-256 digests are:

- Codex `rust-v0.172.0`:
  `8a4a4bd174f87394ed7a63c8fe1bf8207d9d691468e465fe56e418018ecc5549`.
- Gemini CLI `v0.71.1`:
  `40553d126544abeaeef051f34bb884bdd0e8e3305facbc27e9558a0f2ff5a705`.

Claude evidence combines the repository's pinned 2.1.322 observations with
current official documentation, obtained through Context7 and the vendor
site. Unversioned documentation is not proof of behavior on the pin. No new
authenticated trial, model call, test, build, lint or format command ran. No
harness home was modified. Suggested corrections are findings for integration;
the design and production/test code are unchanged by this review.

The requested graph index refused with: “CBM CLI could not start because a
pre-coordination or unverified CBM generation is active; close all CBM sessions
and commands, then retry.” Direct source reads and targeted searches were the
fallback. No graph generation or coverage result was available, and no
exhaustive graph claim is made. Some initially guessed source filenames were
absent; only located and read definitions support this report.
