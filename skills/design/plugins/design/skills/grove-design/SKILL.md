---
name: grove-design
description: The skill for a Grove `design` session. The session takes settled requirements and establishes how to build them. It delivers a spec, a set of decision records, or both, and it leads its discussions with diagrams. Use when the launch prompt names this skill, or when running a `design` session in a Grove working tree.
harnesses: [any]
---

# design

A `design` session takes the settled requirements of a piece of work and
establishes *how* to build it. It delivers a spec, a set of decision records,
or both. When it discusses the design with a person, it leads with diagrams.

**Load the `grove` skill now.** It is the common skill. It holds everything
that this kind does not own. That covers the constraints and the bootstrap,
which is what a session reads first. It also covers the procedures to do,
split, retire and commit a task.

`grove` is the bare skill name. If your harness requires a plugin namespace,
use the namespace under which `grove` is actually installed. Do not assume
one. If you cannot find or read the `grove` skill, follow the launch prompt's
rule for a missing kind skill.

Grove keeps a workstream, a grove, as a tree of task files. A leaf is one
task file, and one session does its whole work. A kind is the type of session
that a leaf runs, and each kind has its own skill. The skill of every kind
loads `grove` first. What follows belongs to `design`, and no other file
states it.

Load the `drawing-figures` skill too, in the same way. Its rules for figures
bind each diagram or other view that this session draws.

A `design` session normally runs with no human present. Like every Grove
session, it may still stop and ask a person.

Its deliverable is a spec, a set of decision records, or both. A spec is a
document that states what a part of the system must do. A decision record,
or ADR, states one decision and the reasons for it.

A `design` session can find that it is creating the leaves that implement the
design. That is the job of a `planning` session, which turns a settled design
into the tasks that deliver it. A `design` session in that position should
create a separate `planning` leaf instead.

When it is available, use the `designing-code-structure-and-interfaces` skill for the design of
software interfaces, of state and of test seams. A test seam is a place where
a test can replace one part of the system. Fit the skill's design evidence
into the spec or the decision records. Grove's artifact requirements remain
binding when the skill is absent. So the rules for a spec and for a decision
record, which the common skill sends you to, apply in either case.

## Lead the design discussion with diagrams

Use highly visual documents as the default working surface for design
discussions. A visual document leads with diagrams and explains them in
prose. Choose the question and the abstraction level first. Then choose the
notation and the renderer, the tool that draws a diagram from its source
text.

Read `references/visual-design-discussion.md`, the visual design guide of
this skill. It covers these subjects:

- The notations to choose from, and the tools that draw them.
- How to present editable diagrams at a browser URL.
- How to check what each diagram means.
- How to keep the visual document consistent with the design's decisions.

Organise the visual document by topic. Make the current discussion and the
changed diagrams visible. Link the exact view that the discussion is about.

A change list tells the person what changed, in a document or in the
conversation. It pairs each changed diagram or prose section with two things.
One is its descriptive stable link. The other is a short sentence about its
actual change. The guide defines this format.
