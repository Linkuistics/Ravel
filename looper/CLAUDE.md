# Working in this repository

`AGENTS.md` is a symlink to this file, so Codex and Claude Code read the same
rules from the same bytes.

## Finish and release

Follow the finish skill and the owner's agreed scope. Preserve decisions,
verify the integrated product and commit through jj. Finishing Looper work
does not authorize a push, version bump, installation or publication.
[Release through Ravel](docs/RELEASING.md) only when requested. Resume a
partial release at the first incomplete step, preserving the original tag.

Leave a running driver, its tools and its workspace available until reap.
Use the kind skill and the exact ending command of the original launch.
A current finish records teardown before its Ravel signal. Older dispatch
and complete-channel sessions keep their own commands even after an upgrade.

## Invoke `grove-llm` directly, never through `cargo run`

Use the installed binary — `grove-llm <verb> …` — or `./target/debug/grove-llm
<verb> …`. Not `cargo run -p grove-llm --bin grove-llm -- <verb> …`.

`.cargo/config.toml` force-clears `GROVE_LAUNCH_DIR`, `RAVEL_EXIT_FILE`,
and `HARNESS_DISPATCH_EXIT_FILE` for everything cargo runs. This repository is a
**meta-grove**: its test suite runs inside a live session and inherits its
authority. Without the guard a test could impersonate that session through
Grove's epoch admission or end it through the enclosing supervisor's channel. The guard
also retains the retired `GROVE_SIGNAL_FILE` and `GROVE_RUN_SIGNAL_FILE` names
while installed v22 binaries drive this cutover.

The guard covers `cargo run` too, so verbs launched through cargo lack that
authority: a tree verb runs without session admission, `record-teardown`
reports no launch directory and records nothing, and `harness-dispatch exit`
reports no supervised run and signals nothing. Those last two no-ops exit 0.
Current `ravel end-session` refuses without its enclosing context.
Under an installed v22 launch, a cargo-launched `grove-llm complete` likewise
reports no channel and signals nothing. Invoke the binary directly, and use
the version and ending contract named by the session's launch prompt.

`.cargo/config.toml` carries the full reasoning, including why an empty value is
deliberately stronger than an inert path.
