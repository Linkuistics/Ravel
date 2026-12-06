---
name: grove-prototype
description: The skill for a Grove `prototype` session. The session builds a cheap, deliberately throwaway artifact for a person to react to. The person's reaction is the deliverable. Use when the launch prompt names this skill, or when running a `prototype` session in a Grove working tree.
harnesses: [any]
---

# prototype

A `prototype` session builds a cheap, throwaway artifact for a person to react
to. The person's reaction is the deliverable, not the artifact.

**Load the `grove` skill now.** `grove` is the bare skill name. If your
harness requires a plugin namespace, use the namespace under which `grove` is
actually installed. Do not assume one. If you cannot find or read the `grove`
skill, follow the launch prompt's rule for a missing kind skill.

Grove keeps a workstream, a grove, as a tree of task files. A leaf is one task
file, and one session does its whole work. A kind is the type of session that
a leaf runs, and each kind has its own skill.

The `grove` skill is the common skill: the skill of every kind loads it first.
It holds everything that this kind does not own: the constraints, the
bootstrap, and the execute, decompose, retire and commit procedures. The rest
of this skill belongs to the `prototype` kind, and no other skill states it.

A `prototype` session normally runs with a human, who reacts to the artifact.

The session builds a cheap, deliberately throwaway artifact for the human to
react to, not to ship. The reaction that it provokes *is* the deliverable. So
the survival of the code is not the point, and **polish is a defect**. Effort
that makes the artifact presentable is effort that does not put it in front of
the human. The leaf exists to collect that human's reaction.
