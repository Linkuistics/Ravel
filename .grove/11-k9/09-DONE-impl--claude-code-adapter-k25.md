# claude-code-adapter-k25

## Goal

Build Ravel's adapter for Claude Code. It delivers the selected skills
natively and applies their launch-time hooks, as the spec `skill-discovery`
states.

## Context

- The reworked spec `launcher/docs/specs/skill-discovery.md`.
- The combined survey `launcher/docs/research/harness-delivery.md`, section on the
  adapter implementations.
- The existing Taskfile task `harness:smoke:claude`.

## Done when

- A Claude Code launch receives the applied and available skills natively,
  scoped to that launch. The user's home configuration is not changed.
- Hooks that a skill declares run on Claude Code, such as those of the writing
  rules.
- A fake Claude Code at the command-line seam records the arguments, the
  environment, the input and the readable files. Tests show the delivery and
  the hooks through the launch boundary in an isolated home.
- Ravel's own `SubagentStart` hook gives each delegate the short preamble.
  The system file sends the agent to the catalogue of the record when the
  listing drops a description. `session-start` receives a native `fork` as
  `resume`.
- The preview names the native delivery mode and each remaining limitation.
- The real trial belongs to the sibling `claude-code-trial-k51`, as the
  running log records.

## Notes

- Re-check each flag against the installed Claude Code version. The survey's
  sources age.

## Decisions (running log)

- **The real trial moves to the sibling `claude-code-trial-k51`.** The
  adapter alone fills one session. It needs generated files beside the
  record, the command line, the hook command and the hook check. It also
  needs the notice, the preview, the inspection, the fake-seam tests and the
  spec. The adapter can be
  verified at the command-line seam on its own. The trial needs a sandbox
  home with the owner's sign-in and a scripted session of the real harness,
  so it is a separate slice. The sibling sits flat under this node, before
  `codex-adapter-k26`, because it shares this node's context and adds no
  subgoal. It carries every trial criterion of this leaf.
- **Facts checked against Claude Code 2.1.322.** The pinned binary holds the
  exec form of a command hook (`command` with `args`, no shell). It holds
  `additionalContext` in the output of `SubagentStart`. Its `SessionStart`
  input has the sources `startup`, `resume`, `clear`, `compact` and `fork`,
  and an optional `model`. `Stop` and `SubagentStop` carry
  `last_assistant_message`. The official pages
  https://code.claude.com/docs/en/hooks,
  https://code.claude.com/docs/en/cli-reference and
  https://code.claude.com/docs/en/plugins-reference agree on five facts:
  - `--settings` takes inline JSON.
  - `--plugin-dir` takes a folder of plugins from 2.1.265.
  - `--append-system-prompt-file` works in the interactive mode.
  - A hook `timeout` is in seconds.
  - A missing matcher matches every occurrence.
- **Every delivery publishes the Claude Code files beside its record.** The
  directory of a record holds `delivery.json`, `claude-code/system.md` and
  one session plugin for each namespace of an available skill. The files
  depend on the record alone, so one skill selection over the same snapshots
  gives one directory on every route. The spec promises that path. The
  directory takes its name from the digest of all its files, not of the
  record alone. A later adapter that adds a file then gets a new directory,
  and an older directory stays valid for its own files. The check of an
  existing winner reads the whole tree back, as for a snapshot.
- **The settings JSON travels in the argument, and the system file names no
  record.** The settings name the record, so they cannot be a file of the
  record's directory. The system file and the native skill files name no
  path of the record, because the directory takes its name from them.
- **A native skill file holds the description as a JSON string.** A JSON
  string is a YAML 1.2 double-quoted scalar, so a quote or a colon in a
  description cannot break the front matter.
- **`--plugin-dir` appears only with an available skill.** The system file
  and the settings always appear, because Ravel's own `SubagentStart` hook
  always exists.
- **A hook declaration names the canonical path of `current_exe` on every
  platform.** The worker launch uses `/proc/self/exe` on Linux, but a hook
  runs in a process of the harness, where that name means the harness.
- **The hook object reads `model` from the payload of Claude Code.** The
  pinned binary sends an optional `model` with `SessionStart`. The spec
  table said `null` for Claude Code. It now names `model` on
  `SessionStart` when Claude Code reports it.
- **A hook command line that does not parse ends with status 0 and no
  output.** Claude Code treats exit status 2 of some hooks as a block, such
  as a refused prompt. A hook never blocks, so `main` checks for
  `skills hook` before it reports a parse failure.
- **A handler runs in its own process group.** A timeout kills the group,
  so a descendant of the handler cannot outlive the hook. The output must
  also arrive within the timeout, because a descendant can hold the pipe
  open after the handler exits. A handler's standard error goes nowhere.
- **The gaps of Claude Code have eight codes.** `hooks_turned_off`,
  `native_skill_shadowing`, `workspace_trust_hooks` and
  `resume_outside_ravel` always apply. `native_plugin_replaced` and
  `skill_listing_budget` apply with an available skill. The budget gap
  states the characters of the delivered descriptions, as the gap table
  asks. `native_plugin_hooks_twice` applies with a hook, and
  `after_write_shell` with an `after-write` handler.
- **Full skill support appears inside `delivery` in the preview JSON.** The
  owner agreed the six top-level members of the preview, so the line goes
  into the member that it describes. The text shows it in the Limitations
  section, as the spec states. Inspection adds `fullSkillSupport` to each
  route.
- **Static inspection refuses no hook on a route that a function
  computes.** The function can return a route to Claude Code, which carries
  every handler. Such a route shows no channel and no limitation.
- **Verification.** `claude_code_adapter` holds 4 cases at the command-line
  seam, with a fake `claude` in an isolated home. The first case checks the
  options, the system file, the session plugins, the settings and the
  prompt. In it, the fake runs each declared hook with a recorded payload of
  Claude Code, and each handler records the hook object that it receives.
  The other cases cover one record on every route and the empty selection.
  They also cover the join order, the failing, slow and noisy handlers, the
  sources and the inputs that add nothing. Six earlier cases moved to the
  Codex route, or now expect the native delivery. Four deliberate mutations
  each failed their named test. They removed Ravel's own `SubagentStart`
  hook, mapped `fork` to `null`, put the delivery options after the route's
  arguments and let Claude Code carry no handler. The first mutation
  survived at first, because the fixture declared its own
  `delegate-start`. A new assertion of the seam then caught it. The final
  `task check` passed, with 892 tests, the isolation check and the build
  without Rhai.
- **No review leaf.** This leaf implements the delivery design that passed
  its adversarial review in `skill-delivery-contract-k47`. The real trial
  in `claude-code-trial-k51` tests the adapter against the real harness
  next. The interface of `ravel skills hook` becomes hard to change only at
  a release, and no release holds it yet.
- **Lesson L123** records that a new fact of an agreed report goes inside
  the member that it describes.
