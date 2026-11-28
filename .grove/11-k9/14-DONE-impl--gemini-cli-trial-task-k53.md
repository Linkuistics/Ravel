# gemini-cli-trial-task-k53

## Goal

Write the opt-in Taskfile task that runs the trial set on the real Gemini CLI.
`gemini-cli-adapter-k27` built the adapter and proved it at the command-line
seam with a fake Gemini CLI. The root leaf `gemini-cli-trial-k33` runs this
task later, after the owner signs in.

## Context

- The spec `launcher/docs/specs/skill-discovery.md`, sections "Gemini CLI",
  "Hooks on each harness", "`ravel skills hook`" and "Actual harness trials".
- The task file of `gemini-cli-adapter-k27`. Its running log states what the
  adapter does and which facts of Gemini CLI 0.71.1 it checked against the
  installed bundle.
- The trials of Claude Code and Codex: `launcher/scripts/claude-code-trial.sh`,
  `launcher/scripts/codex-trial.sh`, their fake tests and the shared
  `launcher/scripts/harness-sandbox.sh`. Reuse their shape.
- The combined survey `launcher/docs/research/harness-delivery.md`, section
  `gemini-cli-adapter`, on sign-in for a sandbox home.

## Done when

- An opt-in Taskfile task can run the trial set on the real Gemini CLI in a
  sandbox home with the owner's sign-in. Its report stays separate from the
  simulated tests.
- A test of the task's script against a fake Gemini CLI runs in `task check`,
  as the trial tests of Claude Code and Codex do. It shows that the task runs
  the trial set.
- The trial set covers the questions that the spec leaves to the trial. They
  are the payload names of the adapter and whether `AfterAgent` fires. They
  are also the context file after a compaction and in a delegate, and the
  hooks of the Ravel extension in an untrusted folder.

## Notes

- `gemini-cli-adapter-k27` cut this leaf, because the adapter alone fills one
  session, as it did for Codex in `codex-adapter-k26`.
- Do not run the real trial here, and do not claim a real trial result. The
  root leaf `gemini-cli-trial-k33` runs it.
- A real run spends subscription usage, so no default task runs it.

## Decisions (running log)

- **Facts read from the bundle of Gemini CLI 0.71.1.** This session read the
  installed bundle as data and ran no Gemini CLI. These facts decide the
  shape of the trial:
  - The headless mode (`-p`) fires `SessionStart` with `startup` or
    `resume`, and runs tools through the scheduler that fires `AfterTool`.
    It refuses an untrusted folder with exit 55 before any hook.
  - The ACP mode (`--acp`) is JSON-RPC on standard input and output. It
    sends each prompt through the client that fires `BeforeAgent`,
    `AfterAgent` and the compression. It fires no `SessionStart`, and it
    runs each tool itself, so `AfterTool` does not fire there. It does not
    refuse an untrusted folder, and it has no command for a compaction or a
    clear.
  - `HookRegistry.processHooksFromConfig` drops the hooks of the settings in
    an untrusted folder. It loads the hooks of each active extension
    whatever the trust.
  - `PreCompress` fires at each attempt of a compaction, also when the
    history stays under the threshold. After a real compaction, the history
    holds the model reply "Got it. Thanks for the additional context!". The
    model request of `BeforeModel` shows that history.
  - `model.compressionThreshold` sets the threshold as a fraction of the
    token limit of the model. A history that ends with a model reply is
    compressed whole.
  - The file tools read only inside the workspace directories. Neither the
    delivery record nor a snapshot is inside them, and the headless mode
    denies a shell command.
  - A user agent loads from `<home>/.gemini/agents/*.md`, and the tool
    `invoke_agent` launches it. A local agent receives the extension context
    unless its definition omits it.
  - The project registry `projects.json` lives in `<home>/.gemini`. A slug
    directory in `<home>/.gemini/tmp` keeps its project across launches.
- **The trial runs three launches, two headless and one through ACP.** The
  headless `main` launch takes the task. The headless `compact` launch
  resumes that session with a threshold of 0.001, so a compaction precedes
  its turn. The ACP `untrusted` launch runs in a folder that the sandbox's
  `trustedFolders.json` marks `DO_NOT_TRUST`. Only ACP reaches an untrusted
  folder without a terminal, and only the headless mode fires `AfterTool`
  and `SessionStart`.
- **The harness program is a wrapper, as in the trials of Claude Code and
  Codex.** Ravel ends the command line with `--prompt-interactive=PROMPT`.
  The wrapper replaces that argument with `-p PROMPT -o stream-json`, or
  with `--acp` and a Python client that sends the prompt. It passes every
  other argument unchanged.
- **The trial skill uses only the handlers that Gemini CLI carries.** The
  adapter refuses `run` on `session-start` and `delegate-start` and every
  `delegate-reply` handler. So `inject` puts the session canary and the
  delegate canary into the context file. A `run` handler of `prompt`,
  `after-write` and `reply` records each hook object. The `prompt` handler
  also adds the prompt canary.
- **The sandbox `.gemini` stands in for the owner's `.gemini`.** It holds
  the link to the sign-in store and the settings with one probe hook for
  each native event. It also holds an owner extension with its own canary,
  the user agent `trial-auditor`, `trustedFolders.json`, `tmp` and
  `history`. The trial sets
  `GEMINI_CLI_HOME` to the sandbox home, so the adapter overlays that
  `.gemini`. A refresh of the token replaces the link in the session home,
  not the link in the sandbox.
- **The available skill check expects a finding.** The adapter adds no
  workspace directory for the record or the snapshots. The real trial will
  probably fail `available-skill-read`, and the spec then asks for a repair
  of the adapter or a named gap. The check records each read attempt and
  its error, so the root leaf sees the cause.
- **The task is `task harness:trial:gemini`.** Its script is
  `launcher/scripts/gemini-cli-trial.sh`, with the ACP client
  `gemini-cli-trial-client.py`. The shared `harness-sandbox.sh` gained a
  `gemini` case. It refuses an inherited `GEMINI_CLI_HOME` in the real home,
  and it links `.gemini/oauth_creds.json`. It sets `GEMINI_CLI_HOME` to the
  sandbox home. It also unsets the Gemini and Google API keys and
  `GEMINI_CLI_TRUST_WORKSPACE`. The model defaults to `auto`, so the task
  does not age with a model name. The spec section "Actual harness trials"
  describes the task.
- **The trial has 13 checks.** They cover the hook, the hook context, the
  context file, the overlay, the payload names and `AfterAgent`. They also
  cover `after-write`, the sources of `SessionStart`, the first reply, the
  compaction, the delegate, the available skill and the untrusted folder. A
  delegate check is inconclusive when the parent forwards the seal or the
  delegate canary, because the parent holds the same context file.
- **Lesson L128** records that a predicted failure belongs in the handoff
  before the measurement runs.
- **No review leaf.** The trial is an opt-in test tool and changes no
  product behaviour. The fake test fails each check through a named fault.
  The root leaf `gemini-cli-trial-k33` tests the adapter against the real
  Gemini CLI.
- **Verification.** No real Gemini CLI ran. The fake test covers an obedient
  fake and 14 faults, each of which fails its named checks. A fake that
  stays alive after the end of its ACP input also passes, and the report
  names the run. The refusals come before any launch, and no run changed the
  fake real home. The final `task check` passed, with `shellcheck`, the four
  fake tests of the harness tasks, clippy, 910 workspace tests and 506 tests
  of the build without Rhai. The digests of the scripts, `check.sh` and the
  Taskfile were the same before and after it. The spec paragraph followed
  the check, and no test reads the spec.
