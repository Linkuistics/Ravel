# antigravity-switch-k165

## Goal

Settle with the owner how Ravel switches from Gemini CLI to Antigravity CLI
and supports the other models they want. Then cut the leaves that make the
switch and bring the root brief into line with it.

## Context

- The owner's words, on 2026-12-09, during `spine-documents-conversion-k115`:
  - "BTW: Gemini CLI has been deprecated in favour of AntiGravity CLI"
  - "This affects both what we have done in this grove, and some of the future
    tasks."
  - "We need to switch to AntiGravity CLI. You will need to install it."
  - "Remember we use mise bootstrap for our installations."
- Homebrew marks its formula `gemini-cli` as deprecated, because Google no
  longer supports it. Homebrew disables the formula on 2026-12-18, and it names
  the cask `antigravity-cli` as the replacement. The cask installs the command
  `agy`.
- `spine-documents-conversion-k115` installed `agy` 1.5.25 on the owner's
  machine. It ran `mise bootstrap packages use -g brew-cask:antigravity-cli`,
  so `~/.config/mise/config.toml` declares the cask. No account is signed in
  yet. The machine copy of Gemini CLI stays declared until this leaf decides
  its removal.
- Mise's registry lists `agy` through the aqua backend, as
  `aqua:google-antigravity/antigravity-cli`. A component can pin its own copy
  that way, as `launcher/mise.toml` pins `gemini` today.
- The work that this grove delivered for Gemini CLI:
  - The node `skill-delivery` (`.grove/11-k9/`): `gemini-cli-adapter-k27`,
    `gemini-cli-trial-task-k53` and their running logs. The probe of the
    blocks, `gemini-block-probe-k135`, added a fourth trial launch.
  - In `launcher/`: the adapter in `crates/ravel/src/` (for example
    `adapters.rs` and `skills/gemini_home.rs`), its tests, the fake harness,
    the trial scripts `scripts/gemini-cli-trial*`, and the pin in `mise.toml`.
  - The decision records and specs that name Gemini CLI, such as
    `a-supported-harness-receives-skills-through-its-own-channels`,
    `ravel-builds-the-command-line-of-a-supported-harness` and
    `docs/specs/skill-discovery.md`.
  - In `skills/`: text and tools of the writing pack and the regression screen
    that name Gemini CLI.
- The future leaves that name Gemini CLI: `gemini-cli-trial-k33`, and through
  the root brief, `book-k13` and `release-k14`.
- The root brief names Gemini CLI in "Supported harnesses", "Test seams",
  "Decomposition" (item 10) and the note "Gemini CLI".

## Done when

The running log records the owner's answer to each question below, in the
owner's words, with the evidence that the session brought.

- What can Antigravity CLI carry that the adapter needs? The question covers
  skills and each launch-time hook of an applied skill. It also covers the
  launch configuration, a run without a terminal, and the sign-in. Answer it from the vendor's official
  documentation and from `agy` itself, or commission research first.
- Does Antigravity CLI get full skill support, or prompt delivery with
  documented gaps?
- What happens to the delivered Gemini CLI adapter, its tests, its trial
  scripts and its pin? The options include removal, a period beside the new
  adapter, and prompt delivery only.
- What happens to `gemini-cli-trial-k33`: a prune, and a trial of Antigravity
  CLI in its place?
- Does the machine copy of Gemini CLI leave `~/.config/mise/config.toml`?

After the answers:

- The root brief states the switch, with the owner's confirmation.
- The tree holds the leaves that make the switch. Each names its acceptance
  step.

## Notes

- Bring a recommendation and its evidence to each question.
- The original request replaced one harness. The owner expanded the set
  during this interview. The running log records the change.
- Each decision record that names Gemini CLI changes as the decision record
  format of the `recording-decisions` skill directs.
- The releases of this grove ship migration notes for installed users. A
  configuration that routes a kind to Gemini CLI needs a note.

## Decisions (running log)

**The switch.** In `spine-documents-conversion-k115` on 2026-12-09 the
owner identified the replacement and the installation method.

> We need to switch to AntiGravity CLI. You will need to install it.

> Remember we use mise bootstrap for our installations.

### Evidence for the support decision

On 2026-12-13 the machine's mise bootstrap declared both packages.
[Homebrew](https://formulae.brew.sh/formula/gemini-cli) names Antigravity CLI
as the replacement and gives 2026-12-18 as the disable date for Gemini CLI.
The launcher still pins Gemini CLI 0.71.1 separately. The mise registry maps
`agy` to `aqua:google-antigravity/antigravity-cli`.

The first version and help checks stalled. On retry, `agy --version`
returned 1.5.29 and `agy --help` confirmed the launch options below.
`agy login --status` returned 1 and reported no sign-in. I also read
`agy changelog` and the hook reference embedded in the executable.
Its SHA-256 before and after the checks was
`73515a20ad4c9902aabf1bb2198099eaf1d9b5d96b700c96d16dbc166a1093a4`.
No signed-in trial ran.

**Launch and sign-in.** Google's [command reference](https://antigravity.google/docs/cli/reference/)
and the embedded help describe an interactive first prompt
(`--prompt-interactive`), model selection (`--model`), effort where the
model supports it (`--effort`) and repeated directories (`--add-dir`).
The owner [signs in through a browser](https://antigravity.google/docs/install/)
from the interactive CLI. [Headless mode](https://antigravity.google/docs/cli/headless/)
uses the cached sign-in. Without it or a terminal for sign-in, the
subscription route reports an authentication error. Print mode (`-p`)
returns the answer on standard output and diagnostics on standard error.
Check that the deciding model receives exactly the prompt on standard
input. Gemini CLI's fixed extra request in `adapters.rs` is specific to
that program.

**Skills for one launch.** Google describes [discovery in added directories](https://antigravity.google/docs/customization-discovery/?tab=cli).
A private directory added for one launch could supply rules, skills and
hooks under `.agents/`. Check discovery, trust, read access and cleanup
without installing anything into the owner's home or the project.
The CLI accepts `--settings` for one session. Google's
[settings reference](https://antigravity.google/docs/settings/?tab=cli)
says the CLI reads hooks from separate files and ignores the hooks key
in its settings. A session setting alone gives no evidence of delivery.
[Plugin skills](https://antigravity.google/docs/skills/?tab=cli) load on
demand. Check that each available skill keeps its namespace and resources.
An applied skill needs its instructions throughout the session.
[Always-on rules](https://antigravity.google/docs/rules/) can be truncated
at 24,000 bytes per file or reduced to pointers when the shared budget of
20,000 tokens runs out. Check the whole selection after compaction and in
delegates. A [plugin agent](https://antigravity.google/docs/build-plugins/)
can turn off inheritance of skills, rules and hooks.

The [seven Ravel events](../launcher/docs/specs/skill-discovery.md#hooks)
require different behaviour from [Antigravity's hooks](https://antigravity.google/docs/hooks/?tab=cli).
The last column lists what the documentation and executable leave to a trial.

| Ravel event | What Antigravity offers | What a real session must show |
|---|---|---|
| `session-start` | `SessionStart` can inject context once for a new conversation. | Check resume, clear and compaction separately. Keeping text available does not rerun a program. |
| `delegate-start` | The conversation ID and root ID distinguish a delegate from the main agent. | Check that a delegate receives its own start hook and instructions before work. A request to create a delegate cannot prove that it started. |
| `prompt` | The portable plugin format accepts `UserPromptSubmit`. The native `PreInvocation` can inject context and counts model calls from zero within a turn. | Check one action per new prompt, including identical consecutive prompts, tool calls and corrections. |
| `after-write` | `PostToolUse` reports `write_file` and `edit_file`. The tool arguments include `Path`. | Check successful paths, failed writes and whether added context reaches the model without losing the tool result. |
| `question` | `PreToolUse` can deny `ask_question` with a reason. | Check that the blocked dialog never appears, the agent receives the reason and the revised question can appear. |
| `reply` | `Stop` can continue with a reason. It reports `continuationActive` and a transcript path. | Check the visible texts in order, one correction even when it calls a tool, and a fresh allowance on the next turn. |
| `delegate-reply` | A delegate's own `Stop` would be distinguishable by its conversation ID. | Check for a genuine delegate end and its reply text, independently of the parent's turn. |

For `after-write`, the embedded reference says the hook lacks the original
result. The same binary's release notes describe a fix, and Google's hook
reference specifies the result field. Inspect the actual payload before
relying on it. Replacing the tool result alone would lose information.

**What the installed validator accepts.** I ran
`agy plugin validate --strict --json` on temporary plugin directories.
Each contained only `plugin.json` and `hooks.json`. The checksums of
the executable and each input file matched before and after validation.
I removed the fixtures. No plugin was installed or executed.

- The native format passed with `SessionStart`, `PreInvocation`,
  `PostInvocation`, `PreToolUse`, `PostToolUse` and `Stop`.
- Agent Plugins 1.1.0 passed with `SessionStart`, `UserPromptSubmit`,
  `PreToolUse`, `PostToolUse` and `Stop`. The validator says loading
  depends on both Agent Plugins feature flags. The installed changelog
  reports that `PostToolUse` in this format can add context.
- Adding `SubagentStart`, `SubagentStop` and `PostCompact` to either
  format gave exit 1. Each name received its own warning that the loader
  ignores it. This checks declarations only. It leaves open whether
  ordinary start and stop hooks run inside a delegate, and how to
  restore the instructions after compaction.

**What depends on the answer.** Ravel grants
[full skill support](../launcher/docs/specs/skill-discovery.md#full-skill-support)
for the selected skills when the adapter carries every required handler
and the harness runs hooks. The writing rules use programs on all seven
events. The pack check in `skills/scripts/pack-form.py` checks both the
refusal on Gemini CLI and the remedy. The prompt alone carries no hook.

### Evidence for the transition

The [Lua skill contract](../launcher/docs/specs/skill-discovery.md#status-and-ownership)
has not shipped. In this workspace, `launcher/crates/ravel/src/harness_entries.rs`
checks the adapter name when it reads the settings. Removing `gemini-cli`
from the list would therefore affect even an unused entry. An installed
user can also name the `gemini` program directly in a Rhai script. The
[Gemini CLI migration guide](https://antigravity.google/docs/cli/gcli-migration/)
describes different locations for workspace skills and a conversion from
extensions to plugins. Merely changing the program name would leave the
old arguments and extension in place.

The existing trial task covers delivery, compaction, delegation, trust
and both ways to block. Its fake tests exercise the trial driver.
`gemini-cli-trial-k33` still calls for the first real run. The evidence
from `gemini-cli-adapter-k27`, `gemini-cli-trial-task-k53` and
`gemini-block-probe-k135` therefore establishes no real trial result.

The configuration comparison (`launcher/scripts/rhai-parity.sh`) puts a
fake `gemini` on its private search path. The regression screen
(`skills/scripts/regression-screen/screen.py`) checks for a command
that starts another agent. Its pattern recognises `gemini` and misses
`agy`. Those checks concern programs a script can start, independently
of which adapters Ravel ships. The screen's removal of `GEMINI_API_KEY`
from the environment is still relevant because [Antigravity can use that
key](https://antigravity.google/docs/install/).

### The owner's support requirement

On 2026-12-13 the owner answered the choice between partial native support,
prompt delivery and parity with Claude Code and Codex.

> I want to completely remove Gemini CLI, in favour of Antigravity CLI. I want it to have the same level of support as Codex and Claude Code, plus one other harness that can use Kimi K3+ and other OpenRouter (?) LLMs.

**Replace Gemini CLI completely.** Its adapter, dedicated tests, fake,
trial scripts and project pin go. The pending Gemini CLI trial has no
remaining subject. The replacement is Antigravity CLI. There is no period
of support for both. The owner also wants one additional harness.

**Require parity on Antigravity CLI.** The owner chose the same level of
support as Claude Code and Codex. This requires the writing rules to work
whole, with all seven events and both blocks. A refusal protects a launch
that needs a missing hook, but cannot satisfy this requirement. The
evidence above leaves parity to be demonstrated.

**Add access to Kimi K3+ and other models.** The owner named OpenRouter
tentatively. The choice of the additional harness and the service that
can supply the requested models need evidence.

### Evidence for Kimi and other models

OpenRouter lists [Kimi K3](https://openrouter.ai/moonshotai/kimi-k3) and
[Kimi K3.1 Pro](https://openrouter.ai/moonshotai/kimi-k3.1-pro).
The working interpretation of “K3+” is K3 or later. Moonshot's
[notice for Kimi Code Plan users](https://www.kimi.com/code/docs/en/third-party-tools/opencode.html)
retires K3 and K3 256K on that plan on 2026-12-18. It sets no retirement
date for OpenRouter. K3.1 Pro is a candidate for a trial.

| Candidate | Access to models | Evidence about the writing rules |
|---|---|---|
| OpenCode | [OpenRouter is built in](https://opencode.ai/docs/providers/). The owner can select a model by its full identifier. | [Server plugins](https://opencode.ai/docs/build/plugins/server) can act on prompts, context, compaction and tool calls. The reference does not establish how to hold the end of a turn for one correction. |
| Kimi Code CLI | [The CLI supports multiple providers](https://www.kimi.com/code/docs/en/kimi-code-cli/configuration/providers.html). It infers an OpenAI-compatible protocol for OpenRouter, which needs a real check. | [Its hooks](https://www.kimi.com/code/docs/en/kimi-code-cli/customization/hooks.html) can block a tool and hold a reply once. They report delegate start and finish and compaction. The documented context output covers session start and prompts. Test whether each delegate receives its own instructions. |

Neither candidate has run a trial here. Model access alone cannot establish
that a harness runs the handlers of an applied skill.

### Five harnesses with the same support

On 2026-12-13 the owner answered the question about parity for the
additional harness and corrected the total.

> Yes, all harnesses should provide parity - which will mean five harnesses in total, one of which will be used for all of the 'other' models.

**Require parity on all five.** The same standard applies to the harness
for other models. Access to a model alone cannot meet the requirement.
Claude Code, Codex and Antigravity CLI account for three places. Gemini
CLI leaves the set. The owner has specified the count and the role of
one of the two remaining harnesses.

**Kimi Code CLI for Kimi. OpenCode for the other models.** The owner
confirmed this division on 2026-12-13.

> Yes, opencode and kimi code cli

The owner gave the names without a separate restatement of their roles.
The five supported harnesses are Claude Code, Codex, Antigravity CLI,
Kimi Code CLI and OpenCode. OpenRouter is a model service that OpenCode
can use. It does not add a sixth harness.

### Acceptance of the switch

The owner confirmed the switch and its acceptance standard on 2026-12-13.

> Yes, that is the switch I want

The owner agreed without a separate restatement. The following is the
accepted summary.

**Remove the program and cancel its trial.** Remove Gemini CLI from the
machine and its mise bootstrap declaration as well as from Ravel. Preserve
shared Google data. Abandon `gemini-cli-trial-k33` and replace it with real
trials of the new harnesses. No Gemini CLI trial result is claimed.

**Prove the same behaviour on all five.** Ordinary checks run real Ravel
against stand-ins in isolated homes. Separate trials use real harnesses
and accounts with the owner's approval for the usage. Exercise Kimi K3
or later through Kimi Code CLI and two other model families through
OpenCode, starting with OpenRouter. Other services remain possible.

Each harness must retain the selected skills through compaction and
delegation, run the handlers for all seven events, stop a rejected question
before it appears and hold a reply for one correction. An unmet requirement
stays open. The validator results above show why a simulation cannot prove
this. The [Codex trial](../launcher/docs/skill-discovery-design-evidence.md#codex-block-trial-record)
also distinguishes delivery to the model from what it does next. A model
can receive a test value and decline to repeat it.

**Placement.** I put the adapters and their offline checks together in
`harness-parity-k218`. They share the new behaviour required of each
harness, evidence about its event sources and one test of the writing
rules across the set. Those details need no place in the packaging work.
The real trials stay beside the Codex trial, after the work that can run
without a sign-in and before the book and release that need their results.
The old Gemini CLI trial is abandoned with the owner's confirmation.

**Existing trial coverage.** The fixtures in the launcher's
`claude-code-trial.sh` and `codex-trial.sh` declare handlers for six of the
seven events. The pack test supplies `after-write` with constructed input.
It cannot show what happens when a real harness writes a file.
`claude-code-events-k230` and `codex-trial-canaries-k136` own that check.
The trial tasks can reuse earlier observations that still apply.
