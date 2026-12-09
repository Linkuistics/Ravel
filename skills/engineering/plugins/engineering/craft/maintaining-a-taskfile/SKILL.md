---
name: maintaining-a-taskfile
description: Run a project's repeatable development work through its Taskfile, and add each reusable task that the work reveals. Use when you start or continue work in a project, or before setup, build, test or release commands.
harnesses: [any]
---

<!-- Provenance: these rules come from Grove's common skill, `grove`: the
     section "Reusable development tasks" of its references/execute.md. They
     moved here with their Grove words made general. The sentence on the
     owner's `machine-environment` skill is the text that the owner approved
     in Grove's looper sitting of 9 December 2026. -->

# Maintaining a Taskfile

This skill lets a session run a project's repeatable work the same way each
time. Read it when you start or continue work in a project, before your first
setup, build, test or release command.

## Use the documented environment

Use the repository and machine owner's documented environment to invoke
reusable tasks. When the owner's `machine-environment` skill is installed, use
it before setup or development commands. It chooses the tools and says who
owns the machine's configuration. Its personal paths apply when the documented
local setup is present.
Elsewhere, follow the repository and machine owner's environment contract. The
local task and environment rules below bind when the skill is absent.

## Use and extend the Taskfile

A Taskfile is the file `Taskfile.yml` of the Task runner, which names the
repeatable commands of a project. Check for a project Taskfile in **every new
or existing project**. If the project has none, always suggest adding a
repository-root `Taskfile.yml`. If one exists, use and extend it. Keep a
settled project choice instead of repeating the suggestion each session.

**The Taskfile is the entry point for deterministic reusable development work**:
setup, formatting, linting, tests, builds, checks, releases, and other repeatable
project workflows. Capture as many concrete reusable tasks as the work reveals.
Grow the file from actual needs, and do not invent speculative tasks. Wrap
existing scripts and tools where they already own the mechanics.

Use the tasks on subsequent runs instead of having an LLM reconstruct command
sequences each time. Check new or changed tasks before you rely on them. Keep
explicit each step that needs human or LLM judgment. A deterministic recipe may
invoke a configured LLM step, supply its inputs, and check its outputs. It must
not pretend that the judgment itself is deterministic.

The Taskfile belongs to the project. It stays after the work that added a task
ends.
