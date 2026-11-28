# codex-adapter-k26

## Goal

Build Ravel's adapter for Codex. It delivers the selected skills
natively and applies their launch-time hooks, as the spec `skill-discovery`
states.

## Context

- The reworked spec `launcher/docs/specs/skill-discovery.md`.
- The combined survey `launcher/docs/research/harness-delivery.md`, section on the
  adapter implementations.
- The existing Taskfile task `harness:smoke:codex`.

## Done when

- A Codex launch receives the applied and available skills natively,
  scoped to that launch. The user's home configuration is not changed.
- Hooks that a skill declares run on Codex, such as those of the writing
  rules.
- A fake Codex at the command-line seam records the arguments, the
  environment, the input and the readable files. Tests show the delivery and
  the hooks through the launch boundary in an isolated home.
- The trust record follows the normalised identity of the spec. A unit case
  pins one hash that Codex itself reported through `hooks/list`, with the
  Codex version.
- Ravel's own `SubagentStart` hook gives each delegate the short preamble.
  `clear` reaches `session-start`, and a native `fork` gives `resume`.
- The preview names the native delivery mode and each remaining limitation.
- The real trial belongs to the sibling `codex-trial-k52`, as the running log
  records.

## Notes

- Re-check each flag against the installed Codex version. The survey's
  sources age.

## Decisions (running log)

- **The real trial moves to the sibling `codex-trial-k52`.** The adapter
  alone fills one session, as it did for Claude Code. The trial of Claude
  Code needed about 950 lines of script and its fake test, and two real
  runs. The sibling sits flat under this node, before `gemini-cli-adapter-k27`.
  It shares this node's context and adds no subgoal. It carries every trial
  criterion of this leaf. These are the opt-in task, the run, the delegate
  with a configured role and the read outside the working directory.
- **Facts checked against Codex 0.172.0.** The source at `rust-v0.172.0`,
  fetched as data, and the pinned binary agree on these facts:
  - A command hook takes `command` as one string. Codex runs it through the
    owner's `$SHELL -lc`, or `/bin/sh -lc` without `SHELL`
    (`hooks/src/engine/command_runner.rs`).
  - The trust identity names the timeout member `timeout`, not
    `timeout_sec`. The serde name of the handler decides it
    (`protocol/src/hooks.rs`). The spec said `timeout_sec`, and it now says
    `timeout`.
  - `apply_patch` reaches `PostToolUse` with the patch text in
    `tool_input.command` (`core/src/tools/handlers/apply_patch.rs`).
  - An empty standard output is valid for every event, also for `Stop`.
  - The session-flag layer counts its own matcher groups, so each key of the
    adapter ends in `:0:0` beside any hook of the owner.
- **Codex reported two hashes through `hooks/list`, and a unit case pins
  them.** The first is a `PostToolUse` declaration with the matcher
  `apply_patch`. The second is a `SessionStart` declaration whose command
  holds a space and a quote, in the quoting of the adapter. With its
  `hooks.state` entry, Codex reported the second as `trusted`. Without the
  entry, an earlier probe reported `untrusted`.
- **A hook command quotes each unsafe word in single quotes, with `'` and
  `\` outside them behind a backslash.** That form means the same word in
  sh, bash, zsh and fish. Fish reads `\\` and `\'` as escapes inside single
  quotes, so the common `'\''` form alone breaks on a backslash there. A
  unit case runs the quoted line back through `/bin/sh`.
- **The short preamble names the channels of its own harness.** The text of
  Claude Code says that the system prompt holds the skills and that the
  available skills are native skills. Both claims are false on Codex, as
  lesson L124 warns. The Codex text says that the developer message holds
  the applied skills, the catalogue, the bare-name map and the obligations.
- **The routing notice shows the developer message as `<skill-text>`.** The
  spec already named that placeholder. `SkillDelivery` and `Texts` carry the
  shown options beside the real ones, so the notice and the preview show
  the placeholder.
- **The bound of the developer message is the argument limit of the
  platform.** Linux bounds one argument at 131,072 bytes with its
  terminating byte. Other systems bound the arguments and the environment
  together at `ARG_MAX`, so the bound is what the environment of Ravel
  leaves. A breach refuses as `skill_limit_exceeded` before the launch.
- **The real Codex accepted a whole command line of the adapter.** A scratch
  launch of the built `ravel` recorded its arguments with a fake `codex`.
  The real app-server then received every `-c` option of that launch. It
  listed six hooks, each `trusted` and enabled, with no warning and no
  error. Its effective `developer_instructions` equalled the preamble of
  the record byte for byte, with a quote and a backslash in the skill body.
- **A login profile that writes to standard output is a gap of its own.**
  Codex runs each hook command with `-lc`, so the login profile of the
  owner's shell runs first. Its output would precede the JSON of the hook.
  The notice names the gap `login_shell_output`, and the spec and the
  decision record state it. Claude Code runs the program with no shell, so
  it has no such gap.
- **The trial task, not the smoke task, proves the trust hash.** The spec
  said that the opt-in Codex smoke task proves the hash after an upgrade.
  That task makes one model call and declares no hook, so it proves
  nothing about the hash. The spec, the gap and the unit case now name the
  Codex trial task, which `codex-trial-k52` writes. The app-server request
  `hooks/list` gives the same proof without a model call.
- **Four earlier cases moved from Codex to Gemini CLI.** They used Codex as
  the example of a harness route that delivers through the prompt. Gemini
  CLI is that example until `gemini-cli-adapter-k27` lands. The refusal
  cases use a command route or a `delegate-reply` handler, which Gemini CLI
  never carries, so that leaf does not break them. Codex joins Claude Code
  as the control that carries every handler.
- **Lesson L125** records that a serialised field takes its name on the
  wire, not its name in the source.
- **No review leaf.** This leaf implements the delivery design that passed
  its adversarial review in `skill-delivery-contract-k47`. The real Codex
  accepted the whole command line of the adapter, and `codex-trial-k52`
  tests it against the real harness next. The interface of
  `ravel skills hook` becomes hard to change only at a release, and no
  release holds it yet.
- **Verification.** `codex_adapter` holds 3 cases at the command-line seam,
  with a fake `codex` in an isolated home. The fake takes the command of each
  declared hook from its `-c` argument and runs it through `/bin/sh`, as
  Codex does. The first case checks the options, the developer message, the
  trust record and the prompt. It also checks the six hook outputs, each hook
  object, the notice, the home and the preview. The second covers one record on every
  route, Ravel's own hook alone and the empty selection. The third covers
  the argument bound and its control. Native and hook unit cases cover the
  pinned hashes, the quoting, the options, the gaps, the short preamble and
  the patch paths. Six deliberate mutations each failed their named tests.
  They were the member `timeout_sec`, a hook that ignores `codex` and no
  placeholder. They were also no own `SubagentStart` hook, the Claude Code
  short preamble on Codex and no patch paths. The first try of the first mutation changed the settings of
  Claude Code, which also hold `"timeout": seconds`. A narrower mutation
  then failed the hash case. The first `task check` failed one Rhai timing
  case. It was `a_native_call_that_does_not_yield_stops_at_the_deadline`. Its
  control ran slowly under the load of the whole suite, and the case passed
  three times alone. The final `task check` passed, with 901 workspace
  tests, the isolation check and 497 tests of the build without Rhai. The
  source digests were equal before and after it.
