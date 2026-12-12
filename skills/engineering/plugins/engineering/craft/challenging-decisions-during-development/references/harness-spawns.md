# Starting the reviewer on each harness

This file tells you how to start the fresh-context reviewer of step 3 on
each harness. A harness is the program that runs the agent, such as Claude
Code, Codex or pi.

If the harness has a subagent tool, start a fresh subagent with it, and give
it the adversarial prompt. Pass ARTIFACT and CONTRACT only. Claude Code has
such a tool. pi has none, unless you install a package that adds one.

Without a subagent tool, start a new headless run of the harness with the
same prompt. Pass the prompt through a file, and run the harness read-only.
If you cannot do both, treat the harness as one that forbids the spawn, and
schedule the fresh-context read where it can happen.

A cross-model read stays optional. A model of a different family that
reviews the author's output catches failure modes that self-review cannot
catch. For such a read, start a second harness headless on another model,
with the same prompt. Keep the four safety properties of `SKILL.md`, step 3.
Take the exact command, the model and the flags from your installed tool and
your own configuration. They differ across tools, versions and machines.
