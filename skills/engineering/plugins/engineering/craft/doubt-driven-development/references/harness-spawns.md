# Starting the reviewer on each harness

This file gives the commands that start the fresh-context reviewer of step 3,
from each harness. A harness is the program that runs the agent, such as
Claude Code, Codex or pi. Codex and pi are coding agents with a command line.

The discipline (ARTIFACT and CONTRACT, never the CLAIM) is the same on every
harness. Only the mechanics of the spawn differ. Cross-model review is
preferred. A model of a different family that reviews the author's output
catches failure modes that self-review cannot catch.

Each command below starts a cross-model read, so the four safety properties
of `SKILL.md`, step 3, apply to each run. Offer the read, and get approval for
the exact command before each run. First write the adversarial prompt, with
ARTIFACT and CONTRACT, to a temporary file. The commands call it
`/tmp/review-prompt.md`. Each command reads the prompt from that file and
gives the reviewer no tool that edits files or runs commands.

**Warning:** Do not put the prompt, ARTIFACT or CONTRACT in a quoted argument.
The shell can run text from the artifact before the reviewer starts.

The flags match pi 0.84.2 and codex-cli 0.172.0. Check them against your
installed tool, because flags differ across versions.

## From a Codex session → the K3 model (Kimi Code subscription)

Spawn pi headless in the worktree. The `--tools` list lets it read files, and
it cannot edit files or run commands:

    pi -p --model kimi-coding/k3 --tools read,grep,find,ls @/tmp/review-prompt.md "Follow the instructions in the attached file."

pi persists the session. So you can resume a finding worth interrogating,
interactively, afterwards (`pi --resume`).

## From a pi session → the GPT-5.6-sol model (OpenAI subscription)

The codex binary is the only sanctioned consumer of the OpenAI subscription.
Spawn it headless. The `-` reads the prompt from standard input:

    codex exec --profile sol-xhigh --sandbox read-only - < /tmp/review-prompt.md

## From a Claude Code session

Use a fresh subagent through the harness's built-in subagent tool, or either
spawn above for a cross-model read.

The model IDs and profiles here match the configuration of the Grove trial:
`~/.zshenv`, `~/.codex/sol-xhigh.config.toml` and
`~/.codex/sol-high.config.toml`. If those move, update this file.
