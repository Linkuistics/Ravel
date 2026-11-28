# gemini-cli-adapter-k27

## Goal

Build Ravel's adapter for Gemini CLI. It delivers the selected skills natively
and applies their launch-time hooks, as the spec `skill-discovery` states.

## Context

- The reworked spec `launcher/docs/specs/skill-discovery.md`.
- The combined survey `launcher/docs/research/harness-delivery.md`, section on the
  adapter implementations.
- The adapters of `claude-code-adapter-k25` and `codex-adapter-k26` show the
  shared shape.

## Done when

- A Gemini CLI launch receives the applied and available skills natively,
  scoped to that launch. The user's home configuration is not changed.
- Hooks that a skill declares run on Gemini CLI, or the preview names the gap
  with its explicit alternative or actionable refusal.
- `GEMINI_CLI_HOME` names the session home, and its `.gemini` directory is the
  overlay of `~/.gemini`. A fake that reads
  `$GEMINI_CLI_HOME/.gemini/settings.json` finds the fixture settings.
- A session that applies the converted writing rules refuses as
  `skill_hook_unsupported`, and the remedy names Claude Code or Codex.
- The preview names the gaps of an agent without extension context, of
  hooks that the owner turned off and of `~/.agents`.
- A fake Gemini CLI at the command-line seam records the arguments, the
  environment, the input and the readable files. Tests show the delivery and
  the hooks through the launch boundary in an isolated home.
- The opt-in trial task belongs to the sibling `gemini-cli-trial-task-k53`,
  as the running log records.

## Notes

- Gemini CLI is not installed on the owner's machine. This leaf does not need
  it.
- The root leaf `gemini-cli-trial-k33` runs the real trial. Do not run it here,
  and do not claim a real trial result.

## Decisions (running log)

- **The trial task moves to the sibling `gemini-cli-trial-task-k53`.** The
  adapter alone fills one session, as it did for Codex. The Codex trial task
  needed about 1,300 lines of script, client and fake test. The sibling sits
  flat under this node, before `pack-form-k28`. It shares this node's context
  and adds no subgoal. It carries the trial criterion of this leaf. The root
  leaf `gemini-cli-trial-k33` still runs the task.
- **Facts checked against Gemini CLI 0.71.1.** The installed bundle of the
  pinned copy, read as data, states these facts. Nothing ran Gemini CLI.
  - `homedir()` returns `GEMINI_CLI_HOME` when it is set, and Gemini CLI
    reads its state from `.gemini` inside it.
  - An extension loads from each entry of `<home>/.gemini/extensions` that
    `stat` shows as a directory, so a link loads. The manifest needs `name`
    and `version`, and the context file defaults to `GEMINI.md`.
  - The hooks of an extension come from `hooks/hooks.json`. They load only
    when `hooksConfig.enabled` holds, and folder trust never gates them.
    `trusted_hooks.json` concerns project hooks only.
  - Gemini CLI runs a command hook with `bash -c` and no login profile. The
    timeout is in milliseconds, with 60,000 as the default.
  - Gemini CLI replaces `${NAME}` in the hooks of an extension and
    `$GEMINI_CWD` and its siblings in each command, even inside quotes.
  - An empty standard output gives no hook output, and Gemini CLI then
    parses standard error. `ravel skills hook` writes nothing there.
  - `additionalContext` of `BeforeAgent` and `AfterTool` reaches the model
    with `<` and `>` escaped.
  - The write tools are `write_file` and `replace`, each with `file_path`.
    `AfterAgent` reports the reply as `prompt_response`.
  - An option `-e`, `admin.extensions.enabled` false or a nonempty
    `security.allowedExtensions` keeps a generated extension out.
- **The context file holds the inject text after the whole preamble.** The
  spec put the `inject` text of `session-start` and `delegate-start` into
  the context file. The file holds each text in the order of `applied`,
  between a line that names the skill and the event and a numbered end line.
  So each text reaches the session and every delegate alike, and the new gap
  `inject_every_agent` names that.
- **Gemini CLI gets no own delegate hook.** No delegate event exists, and
  Gemini CLI sends the context file to each delegate. An applied skill
  without a handler of a turn event therefore gives a `hooks.json` with no
  hook.
- **The extension lives in the session home, not in the record directory.**
  Its hooks name the record and the path of `ravel`, so they cannot sit in a
  directory named by the digest of its files. The manifest and the context
  file stay beside them, so the extension is one real directory.
- **The delivery plans the session home, and the launch creates it.** The
  plan lists the owner's `.gemini` and refuses an entry `ravel-skills`
  there. The preview therefore refuses alike, as the spec asks. The launch
  creates the home beside the result channel and removes it after the reap.
  A failure to create it stops as `session_home_unavailable`, stage `exec`,
  exit 5, like `session_channel_unavailable`.
- **An inherited `GEMINI_CLI_HOME` names the owner's `.gemini`.** Gemini CLI
  reads its state from there, so the overlay links that directory. The
  managed process receives the session home in its place. The spec said
  `~/.gemini`, and it now states the rule.
- **A `$` in the path of `ravel` or of the record refuses.** Gemini CLI would
  substitute inside the command. The refusal is `skill_delivery_unavailable`,
  and the spec's failure row names the case.
- **Four gaps joined the spec beyond its Gemini CLI rows.** They are
  `extension_not_loaded`, `inject_every_agent`, `hook_context_data` with the
  escaping and `resume_outside_ravel`. Each describes a behaviour that the
  bundle shows. `hooks_turned_off` and `hook_context_data` apply only when an
  applied skill has a handler of a turn event.
- **The refusal of an uncarried handler names Claude Code and Codex.** Its
  message says which handlers the adapter `gemini-cli` carries and why. Its
  remedy names `claude-code` for Claude Code and `codex` for Codex.
- **Lesson L127** records that a shared field name hides a unit, as the
  `timeout` of a hook does.
- **No review leaf.** This leaf implements the delivery design that passed
  its adversarial review in `skill-delivery-contract-k47`. The root leaf
  `gemini-cli-trial-k33` tests the adapter against the real harness. No
  release holds the interface yet.
- **Verification.** `gemini_cli_adapter` holds 3 cases at the command-line
  seam, with a fake `gemini` in an isolated home. The fake records its
  arguments, its environment and what it reads through `GEMINI_CLI_HOME`.
  The test runs each command of the copied `hooks.json` through `bash -c`,
  as Gemini CLI does. The first case checks the command line, the short
  preamble, the overlay, the fixture settings, the context file, the hooks
  and their outputs. It also checks the hook objects, the notice, the
  unchanged `.gemini` of the owner, the removed session home and the
  preview. The second refuses the writing rules and names Claude Code and
  Codex. The third covers an absent `.gemini`, an inherited
  `GEMINI_CLI_HOME`, a conflicting extension and the empty selection. Unit
  cases cover the channel, the hooks, the gaps, the payload, the overlay and
  its removal. Six deliberate mutations each failed their named tests. They
  were no `GEMINI_CLI_HOME`, a timeout in seconds, `run` carried at the start
  events, no inject text, the reply field of Claude Code and a kept session
  home. One earlier case of `skills_selection` changed, because Gemini CLI
  now delivers natively. Direct `cargo nextest` runs in this session failed
  three `partial_acquisition_cleanup_nofault` cases with "Operation not
  permitted" when the fixture stopped a process group. The parent commit
  failed them the same way in a scratch copy. The final `task check`
  passed, with 910 workspace tests, the isolation checks and 506 tests of
  the build without Rhai, those three cases included. The source digests
  were equal before and after it.
