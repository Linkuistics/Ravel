---
name: grove-design
description: The `design` session kind — given requirements, establish how, and deliver a spec, an ADR set, or both. Use when a grove mandate names this skill, or when running a `design` session in a grove working tree.
harnesses: [any]
---

# design

**Load the `grove` skill now.** It is the shared spine. It holds everything
that this kind does not own: the constraints, the bootstrap, and the execute,
decompose, retire and commit procedures.

`grove` is the bare skill name. If your harness requires a plugin namespace,
use the namespace under which `grove` is actually installed. Do not assume
one. If you cannot find or read the `grove` skill, follow the launch prompt's
rule for a missing kind skill. What follows belongs to `design`, and no other
file states it.

Load the `drawing-figures` skill too, in the same way. Its rules bind each
view of this session.

**design** (AFK): given requirements, establish *how*. The deliverable is a
spec, an ADR set, or both. A `design` session can find that it is cutting
*implementation* leaves. Such a session is doing the job of planning. It
should create a separate `planning` leaf instead.

When it is available, use the `codebase-design` skill for software
interfaces, state or test seams. Fit its design evidence into the spec or the
ADRs. Grove's artifact requirements remain binding when the skill is absent.

## Visual design discussion

Use highly visual documents as the default working surface for design
discussions. Choose the question and the abstraction level first. Then choose
the notation and the renderer.

Read `references/visual-design-discussion.md`. It covers these subjects:

- The notation palette.
- How to present editable diagrams at a browser URL.
- How to keep the visual document consistent with the design's decisions.

Organise the visual document by topic. Make the current discussion and the
changed diagrams visible. Link the exact view that the discussion is about.

A change list in a document or in the conversation pairs each changed diagram
or prose section with two things. One is its descriptive stable link. The
other is a short sentence about its actual change. The guide defines this
format.
