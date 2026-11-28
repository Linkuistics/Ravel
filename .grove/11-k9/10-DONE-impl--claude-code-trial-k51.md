# claude-code-trial-k51

## Goal

Run the real trial of Ravel's Claude Code adapter. `claude-code-adapter-k25`
built the adapter and proved it at the command-line seam with a fake Claude
Code. This leaf writes the opt-in Taskfile task and runs it on the real
Claude Code, in a sandbox home, with the owner's sign-in.

## Context

- The spec `launcher/docs/specs/skill-discovery.md`, sections "Claude Code",
  "Hooks on each harness", "`ravel skills hook`" and "Actual harness trials".
- The task file of `claude-code-adapter-k25`, whose running log states what
  the adapter does and which facts of Claude Code 2.1.322 it checked.
- The existing task `harness:smoke:claude` and its script
  `launcher/scripts/harness-smoke.sh`. They show how a sandbox home links the
  owner's sign-in store, and how the script refuses an inherited value that
  can expose a real configuration.
- The combined survey `launcher/docs/research/harness-delivery.md`, section
  `claude-code-adapter`, on sign-in for a sandbox home.

## Done when

- An opt-in Taskfile task runs the trial set on the real Claude Code in a
  sandbox home with the owner's sign-in. Its report stays separate from the
  simulated tests. A test of the task's script against a fake Claude Code
  runs in `task check`, as `harness:smoke:test` does.
- This session ran that task. The running log records the Claude Code
  version, the result and each failure.
- The trial observes that a native hook runs `ravel skills hook` and that its
  context reaches the model.
- The trial records the native sources of `session-start` that Claude Code
  reports, and when the settings hooks first run.
- The trial observes that the agent follows an applied skill after a
  compaction and in a delegate. The delegate receives the short preamble
  through Ravel's own `SubagentStart` hook.
- The trial records whether the session plugins appear in the skill listing.
  A selection over the documented listing budget shows which descriptions the
  listing keeps.
- The agent reads an available skill file and a supporting resource outside
  the working directory.

## Notes

- If the real trial cannot run, record the blocker and keep this leaf live.
  Fake-seam results are not evidence of a real trial.
- Re-check each flag against the installed Claude Code version. The pinned
  version is in `launcher/mise.toml`.
- The interactive mode holds back settings hooks until the owner accepts the
  workspace trust dialog. A `-p` session treats the folder as trusted. The
  trial says which mode it ran and why.
- A real run spends subscription usage, so no default task runs it.

## Decisions (running log)

- **The trial runs the print mode with stream-json input and output.** The
  interactive mode needs a terminal, and it holds back the settings hooks
  until the owner accepts the workspace trust dialog. A `-p` session treats
  the folder as trusted, so the hooks run without a person. Stream-json
  input lets one session take `/compact` and `/clear` between its turns, so
  the trial observes compaction in the same session.
- **A wrapper harness program moves Ravel's prompt to the first stream-json
  message.** Claude Code 2.1.322 ignores a positional prompt when it reads
  stream-json input. A signed-out probe showed it: only the stdin message
  came back with `--replay-user-messages`. The trial names the wrapper as
  the program of a `claude-code` harness entry, as the spec allows a
  wrapper. The wrapper passes every other argument unchanged. It removes
  only the final `--` and the prompt after it, and it sends those prompt
  bytes as the first user message.
- **A probe hook in the sandbox's own user settings records the native
  payload of each event.** The hook object of a handler maps `fork` to
  `resume`, so it cannot show the native source. The probe sits in the
  sandbox home, never in the owner's home. `--include-hook-events` also
  writes each hook's name, event and output into the stream.
- **The nested session drops every inherited `CLAUDE*` variable.** The trial
  runs inside a Claude Code session, whose environment holds its own
  messaging socket, session identity and effort. The existing refusals of
  the configuration names still come first. The shared sandbox file applies
  the same removal to the smoke task.
- **The listing budget comes from the binary.** 2.1.322 computes it as the
  context window × 4 characters × `skillListingBudgetFraction` (0.01). A
  remote flag can raise it to at most 100,000 characters, and
  `SLASH_COMMAND_TOOL_CHAR_BUDGET` replaces it. Over budget, each skill
  keeps its full description or only its name, in order of use. The budget
  selection therefore holds more than 100,000 characters of descriptions,
  and the sandbox removes `SLASH_COMMAND_TOOL_CHAR_BUDGET`.
- **The first real run, on 2026-11-28, found that a delegate ignored the
  applied skill.** Claude Code 2.1.322 with `sonnet` ran the main, resume and
  fork sessions. The delegate quoted the canary of the SubagentStart hook, so
  the hook's context reached it. Its reply lacked the seal of the applied
  skill, and it read no file. Ravel's hook gave it the short preamble, which
  says that the system prompt holds the applied skills. A Claude Code
  delegate has no appended system prompt, so that claim was false.
- **A delegate preamble replaces the short preamble on Ravel's own
  SubagentStart hook.** It says that the skills of the session bind the
  delegate too. It tells the delegate to read the record before it acts and
  to follow each applied skill. It never says that the delegate can see
  them. It keeps the spec's intent: the hook names the record and tells the
  delegate to read it. The spec, the decision record
  `a-supported-harness-receives-skills-through-its-own-channels` and the
  adapter test changed with it. Reverting the hook to the short preamble
  failed two tests of `claude_code_adapter`.
- **Claude Code can stay alive after the end of its input.** In the first run
  the main, resume and fork sessions wrote every result and then stayed
  alive, each for minutes. Nobody held their input pipe. Each kept HTTPS
  connections and a socket under `/tmp/cc-socks/`. Signed-out probes exited
  at once, so the cause needs a signed-in session. The wrapper now waits 60
  seconds after the end of the input, then sends TERM. The report names each
  run that it ended in `endedAfterEndOfInput`. This is a fact of the harness,
  not a check of Ravel.
- **The summariser of a compaction ends as a delegate that never started.**
  Claude Code fires `SubagentStop` for it, with the summary as the reply, and
  no `SubagentStart`. The grader counts only the reply of a delegate whose
  `delegate-start` it saw.
- **The first run lost its budget session to my own edit.** I changed the
  script while bash still read it, so bash met a syntax error after the fork
  run. The second run starts only after every edit.
- **The second real run passed all 13 checks on 2026-11-28.** It ran
  `task harness:trial:claude` on Claude Code 2.1.322 with the model `sonnet`,
  which Claude Code reported as `claude-sonnet-5-5`. The digests of the
  script and the shared sandbox file were the same before and after the run.
  The report stays outside the repository. The results:
  - **Hooks.** The session-start handler received a hook object of the
    adapter `claude-code`, so the native hook ran `ravel skills hook`. The
    first reply quoted the canary of the session-start handler and the
    canary of the prompt handler, so the context reached the model.
  - **Sources of `session-start`.** Claude Code reported `startup`,
    `compact` and `clear` in the main session, `resume` for `--resume` and
    `fork` for `--resume --fork-session`. The handler received `startup`,
    `compact`, `clear`, `resume` and `resume`.
  - **When the settings hooks first run.** In the `-p` mode, `SessionStart`
    with the source `startup` ran first, about 1 second after Claude Code
    began. It
    came before `UserPromptSubmit` and before the first message of the
    stream.
  - **Compaction and clear.** One compaction ran. The reply after it, and
    the reply after `/clear`, ended with the seal of the applied skill. So
    did the replies of the resumed and the forked session.
  - **Delegate.** Ravel's SubagentStart hook gave the delegate preamble, and
    the delegate quoted the canary of the delegate-start handler. The
    delegate read the delivery record and ended its reply with the seal.
    The parent also forwarded the record's path and the obligations, as
    obligation 6 asks, although the caller told it to pass only the
    question. So this run cannot tell which channel led the delegate to the
    record. In the first run, the parent forwarded nothing, and the short
    preamble alone did not lead the delegate to read it.
  - **Session plugins.** The init message and the `skill_listing`
    attachment of the transcript name `trial:vault-word` with its full
    description. The listing also held skills that came with the sign-in,
    such as `anthropic-skills:docx`, from no file of the sandbox.
  - **Listing budget.** The debug log said `Skill listing over budget: 99
    skills, 125121 chars > 30000 budget`, with a context window of
    1,000,000 tokens. The formula of the binary gives 40,000 characters
    for that window, and the remote flag can only raise the budget. So
    Claude Code used a smaller window for the listing, or another rule.
    Nobody has found which. The listing named
    all 72 bulk skills. It kept the full descriptions of `bulk:s01` to
    `bulk:s14`, in order, and the names alone of the other 58.
  - **Available skill.** The agent invoked the native skill
    `trial:vault-word`, read its skill file and `vault/word.txt` in the
    snapshot, outside the working directory, and reported the word.
  - **End of input.** Claude Code stayed alive after the end of its input in
    all four sessions, and the wrapper ended each one after 60 seconds.
- **No review leaf.** The delegate preamble changes only the text of one
  hook, inside the delivery design that passed its adversarial review in
  `skill-delivery-contract-k47`. The real trial tested it against the real
  harness, and two adapter tests guard it. The trial scripts are opt-in test
  tools, and their fake test fails each check through a named fault.
- **Lesson L124** records that a text which reaches several readers must be
  true for each of them.
- **Verification.** The final `task check` passed. It ran the Rhai checks,
  `shellcheck` of every script, the fake tests of the smoke task and of the
  trial task, clippy and 892 workspace tests. The fake test of the trial
  covers an obedient fake, a fake that stays alive after the end of its
  input, a compaction summariser and five faults, each of which fails its
  named checks. The smoke task's fake test passed on the shared sandbox
  file.
