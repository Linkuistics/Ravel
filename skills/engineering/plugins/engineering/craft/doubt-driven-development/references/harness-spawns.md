# Materialising the reviewer, per harness

The discipline (ARTIFACT and CONTRACT, never the CLAIM) is the same on every
harness. Only the mechanics of the spawn differ. Cross-model review is
preferred. A model of a different family that reviews the author's output
catches failure modes that self-review cannot catch.

## From a codex session → K3 (Kimi Code subscription)

Spawn pi headless in the worktree. It can read files and run commands:

    pi -p --model kimi-coding/k3 "<adversarial review prompt>"

pi persists the session. So you can resume a finding worth interrogating,
interactively, afterwards (`pi --resume`).

## From a pi session → GPT-5.6-sol (OpenAI subscription)

The codex binary is the only sanctioned consumer of the OpenAI subscription.
Spawn it headless:

    codex exec --profile sol-xhigh "<adversarial review prompt>"

## From a Claude Code session

Use a fresh Task subagent (built in), or either spawn above for a cross-model
read.

The model IDs and profiles here match the configuration of the Grove trial:
`~/.zshenv`, `~/.codex/sol-xhigh.config.toml` and
`~/.codex/sol-high.config.toml`. If those move, update this file.
