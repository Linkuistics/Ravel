---
name: grove-research-a
description: The skill for a Grove `research-a` session. The session surveys the literature and the prior art on one question. Its survey cites its sources and looks for breadth. A `research-b` session can make a second survey of the same question. Use when the launch prompt names this skill, or when running a `research-a` session in a Grove working tree.
harnesses: [any]
---

# research-a

A `research-a` session surveys the literature and the prior art on one
question. Its survey cites its sources, and it looks for breadth.

**Load the `grove` skill now.** Then load the `surveying-literature-and-prior-art` skill. These
are bare skill names. If your harness requires a plugin namespace, use the
namespace under which each skill is actually installed. Do not assume one. If
you cannot find or read a skill named here, follow the launch prompt's rule for
a missing kind skill.

Grove keeps a workstream, a grove, as a tree of task files. A leaf is one task
file, and one session does its whole work. A kind is the type of session that
a leaf runs, and each kind has its own skill.

`research-a` and `research-b` are one family of kinds with one procedure, and
the `surveying-literature-and-prior-art` skill states it. That skill holds the goal, what each
survey must contain, how the two surveys of a pair relate, and which file each
kind writes. This skill states none of it a second time.

The `grove` skill is the common skill: the skill of every kind loads it first.
It holds everything else: the constraints, the bootstrap, and the execute,
decompose, retire and commit procedures.

You are the **a** half. When the tree holds a pair for your question, the
other leaf of the pair is `research-b`.
