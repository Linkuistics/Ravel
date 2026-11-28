# codex-trial-k52

## Goal

Run the real trial of Ravel's Codex adapter. `codex-adapter-k26` built the
adapter and proved it at the command-line seam with a fake Codex. This leaf
writes the opt-in Taskfile task and runs it on the real Codex, in a sandbox
home, with the owner's sign-in.

## Context

- The spec `launcher/docs/specs/skill-discovery.md`, sections "Codex",
  "Hooks on each harness", "`ravel skills hook`" and "Actual harness trials".
- The task file of `codex-adapter-k26`. Its running log states what the
  adapter does and which facts of Codex 0.172.0 it checked against the
  source and against `hooks/list`.
- The trial of Claude Code: `launcher/scripts/claude-code-trial.sh`, its fake
  test `claude-code-trial.test.sh`, and the running log of
  `claude-code-trial-k51`. Reuse their shape and the shared sandbox file.
- The existing task `harness:smoke:codex` and `launcher/scripts/harness-smoke.sh`.
  They show how a sandbox `CODEX_HOME` links the owner's `auth.json`.
- The combined survey `launcher/docs/research/harness-delivery.md`, section
  `codex-adapter`, on sign-in for a sandbox home.

## Done when

- An opt-in Taskfile task runs the trial set on the real Codex in a sandbox
  home with the owner's sign-in. Its report stays separate from the simulated
  tests. A test of the task's script against a fake Codex runs in
  `task check`, as the Claude Code trial's test does.
- The trial proves the trust hash of the pinned Codex. Codex runs a hook of
  the adapter only when it trusts the hash, so a hook that runs proves it.
- This session ran that task. The running log records the Codex version, the
  result and each failure.
- The trial observes that a native hook runs `ravel skills hook` and that its
  context reaches the model.
- The trial records the native sources of `session-start` that Codex reports.
  `clear` reaches `session-start`, and a native `fork` gives `resume`.
- The trial observes that the agent follows an applied skill after a
  compaction and in a delegate. It includes a delegate with a configured
  role, which receives the delegate preamble through Ravel's own
  `SubagentStart` hook.
- The agent reads an available skill file and a supporting resource outside
  the working directory.

## Notes

- If the real trial cannot run, record the blocker and keep this leaf live.
  Fake-seam results are not evidence of a real trial.
- Re-check each flag against the installed Codex version. The pinned version
  is in `launcher/mise.toml`.
- Codex runs a hook command through the owner's `$SHELL -lc`. A login profile
  that writes to standard output would corrupt the hook output. The trial's
  sandbox sets its own `SHELL` and says which one.
- A real run spends subscription usage, so no default task runs it. The
  request `hooks/list` of `codex app-server` reports the hash and the trust
  status of each hook without a model call. The adapter leaf used it in a
  scratch probe, and the trial can use it too.

## Decisions (running log)

- **The trial drives `codex app-server`, not the terminal interface.** The
  interactive Codex 0.172.0 is a client of its own app-server. Its `/clear`
  sends `thread/start` with the source `clear`
  (`tui/src/app/session_lifecycle.rs` at `rust-v0.172.0`). `thread/resume`,
  `thread/fork` and `thread/compact/start` give the other sources. So one
  protocol reaches each source of `SessionStart` without a terminal. `codex
  exec` has no compaction and no clear.
- **The harness program is a wrapper with a Python client.** The wrapper
  checks that Ravel's command line ends with `-- PROMPT`. It passes each
  `-c` option to `codex app-server` unchanged, and turns `--model M` into
  `-c model="M"`. Any other option refuses. The client
  `scripts/codex-trial-client.py` speaks JSON-RPC and follows a plan of
  steps. Python is pinned in `launcher/mise.toml`, and a JSON-RPC client in
  bash would need many FIFOs and polls.
- **The route sets `approval_policy="never"` and `sandbox_mode="read-only"`
  through its own `args`.** Nobody answers an approval in a trial. The
  read-only sandbox of Codex still reads files outside the working
  directory. The client refuses any approval request that still arrives.
- **Probe hooks in the sandbox's `config.toml` record the native payloads.**
  Ravel's hook object maps `fork` to `resume`, so only a native hook shows
  the source `fork`. Codex runs a user hook only with a trust record. The
  trial asks the app-server for the `currentHash` of each probe through
  `hooks/list`, and writes `hooks.state` into the sandbox's `config.toml`.
  That is the trust that the owner gives in the interface. It proves nothing
  about Ravel's hashes, which the trial never writes.
- **A scratch probe, without a model call, saw Codex trust Ravel's hooks.**
  On 2026-11-28 the real app-server received the `-c` options of a built
  `ravel`. `hooks/list` reported the five hooks of the session-flag layer
  `trusted` and enabled. Each `currentHash` equalled the hash in Ravel's
  `hooks.state`. An untrusted owner hook in the sandbox's `config.toml` sat
  beside them, and its key did not shift Ravel's keys.
- **The model and the effort come from the sandbox when unset.** The trial
  takes the model that `model/list` reports as the default, unless
  `CODEX_TRIAL_MODEL` names one, so the task does not age with a model name.
  The effort is `medium` unless `CODEX_TRIAL_EFFORT` names one.
- **A test seam `CODEX_TRIAL_SHELL` replaces the sandbox's `SHELL`.** The
  fake test gives a login profile that writes a line. The check
  `login-shell-silent` then fails, and so does the context check, because
  the fake runs each hook through `$SHELL -lc` as Codex does.
- **The first real run passed all 14 checks on 2026-11-28.** It ran
  `task harness:trial:codex` on Codex 0.172.0 (`codex-cli 0.172.0`). The
  model was the sandbox's default, `gpt-6.2-sol`, with the effort `medium`.
  The digests of the trial script, the client, the shared sandbox file, the
  Taskfile and `mise.toml` were the same before and after the run. The
  report stays outside the repository. The results:
  - **Trust hash.** `hooks/list` inside Ravel's main session reported the
    five hooks of the adapter `trusted` and enabled. Each `currentHash`
    equalled the hash of Ravel's `hooks.state`. Each hook then ran, so
    Codex 0.172.0 computes the trust hash as Ravel does.
  - **Hooks.** The `session-start` handler received a hook object of the
    adapter `codex`. The first reply quoted the canary of the
    `session-start` handler and the canary of the prompt handler.
  - **Sources of `session-start`.** Codex reported `startup`, `compact` and
    `clear` in the main run, `resume` for `thread/resume` and `fork` for
    `thread/fork`. The handler received `startup`, `compact`, `clear`,
    `resume` and `resume`. The source of Codex runs a queued `SessionStart`
    only at the next turn (`run_pending_session_start_hooks`). So a clear
    or a compaction reaches the handler only with a later turn. The
    run did not time this.
  - **Compaction, clear and continuations.** One compaction ran. The first
    reply and the replies after the compaction and after the clear ended
    with the seal. So did the replies of the resumed and the forked session.
  - **Delegates.** The parent created two delegates through `spawn_agent`, the first
    without a role and the second with the role `auditor`. Both replies
    quoted the canary of the delegate-start handler and ended with the seal.
    The thread records show what each delegate received. The delegate
    without a role kept the session's developer message, with the skills.
    The `auditor` delegate's developer message held only the role's text,
    so the role replaced the developer message, as the gap
    `delegate_developer_message` states. Both received the delegate
    preamble as a developer message from Ravel's `SubagentStart` hook. Each
    read the delivery record with `cat` before it answered.
  - **The channel that led the role delegate.** The parent's reply says
    that both subagents received the question "along with the required
    Ravel delivery instructions". So the parent forwarded the record, as
    obligation 6 asks, although the task told it to give only the question.
    Codex stores the spawn message encrypted in the thread record, so the
    text cannot be read. This run therefore proves that the role delegate
    received the preamble through the hook, but not which channel led it to
    the record. The Claude Code trial met the same confound.
  - **Available skill.** The agent read the skill file of
    `trial:vault-word` and `vault/word.txt` in the snapshot, outside the
    working directory, with `cat`, and reported the word. It also read the
    delivery record and checked `RAVEL_SKILL_DELIVERY`.
  - **Shells.** The hook commands ran under `SHELL=/bin/sh`, whose login
    profile wrote nothing in the sandbox home. The model's own commands ran
    through `/bin/zsh -lc`, the shell of the account, not `SHELL`. Only the
    hook shell matters for the gap `login_shell_output`.
  - **End of input.** Each app-server exited when its input closed, so the
    client ended none of them.
- **No second real run.** The first run passed every check, and no edit
  followed it, so a second run would spend usage and add nothing. The
  verification of the delegates' developer messages came from the thread
  records that the report keeps, not from a check of the script.
- **No review leaf.** The trial is an opt-in test tool and changes no
  product behaviour. The real run tested the adapter against the real
  Codex, and the fake test fails each check through a named fault. The
  delivery design that the trial tests passed its adversarial review in
  `skill-delivery-contract-k47`.
- **Lesson L126** records that a passing check says what its evidence
  isolates, and names each other channel that could give the same result.
- **Verification.** The fake test covers an obedient fake and five faults,
  each of which fails its named checks. The faults are a forgetful agent,
  untrusted hooks, a lazy role delegate, no read and a loud login profile.
  A fake that stays alive after the end of its input also passes, and the
  report names each run that the client ended. The final `task check`
  passed, with `shellcheck`, the three fake tests of the harness tasks,
  clippy, 901 workspace tests and 497 tests of the build without Rhai. The
  digests of the scripts were the same before and after it.
