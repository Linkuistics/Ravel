# Starting the reviewer on each harness

This file gives the commands that start the fresh-context reviewer of step 3,
from each harness. A harness is the program that runs the agent, such as
Claude Code, Codex or pi. Codex and pi are coding agents with a command line.

The discipline (ARTIFACT and CONTRACT, never the CLAIM) is the same on every
harness. Only the mechanics of the spawn differ. Cross-model review is
preferred. A model of a different family that reviews the author's output
catches failure modes that self-review cannot catch.

## From a Codex session → the K3 model (Kimi Code subscription)

Spawn pi headless in the worktree. It can read files and run commands:

    pi -p --model kimi-coding/k3 "<adversarial review prompt>"

pi persists the session. So you can resume a finding worth interrogating,
interactively, afterwards (`pi --resume`).

## From a pi session → the GPT-5.6-sol model (OpenAI subscription)

The codex binary is the only sanctioned consumer of the OpenAI subscription.
Spawn it headless:

    codex exec --profile sol-xhigh "<adversarial review prompt>"

## From a Claude Code session

Use a fresh subagent through the harness's built-in subagent tool, or either
spawn above for a cross-model read.

The model IDs and profiles here match the configuration of the Grove trial:
`~/.zshenv`, `~/.codex/sol-xhigh.config.toml` and
`~/.codex/sol-high.config.toml`. If those move, update this file.
