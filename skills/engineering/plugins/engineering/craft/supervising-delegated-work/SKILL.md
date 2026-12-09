---
name: supervising-delegated-work
description: Delegate work to a subagent or a background job, keep each task visible, and keep control in the parent session. Use when you start, watch or report delegated work.
harnesses: [any]
---

<!-- Provenance: these rules come from Grove's common skill, `grove`: the
     general part of the section "Visible delegated work" of its
     references/execute.md. They moved here with their Grove words made
     general. -->

# Supervising delegated work

This skill lets a session hand work to a subagent or a background job and
still answer for it. Read it before you start delegated work. Its rules also
bind while you watch that work and when you report it.

## Keep each task visible

Keep background, delegated and spawned tasks visible. Announce the purpose of
each task. When the current harness has a nested-task UI, show the progress of
each task there. Report the outcome of each task.

If no embedded UI or pane is available, keep inline progress and a log. Do not
detach silently.

## Keep control in the parent session

Keep control of the terminal and its panes with the supervisor, the parent
session that delegated the work. A child must not inherit the terminal, the
multiplexer connection or the completion authority of its parent. The
completion authority is the right to run the commands that end the parent's
session.
