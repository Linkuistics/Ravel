---
name: grove-planning
description: The skill for a Grove `planning` session. The session turns a settled design into the task tree that delivers it. It finds the smallest stages that each leave the product working before it creates any task. Use when the launch prompt names this skill, or when running a `planning` session in a Grove working tree.
harnesses: [any]
---

<!-- adapted (paraphrased into grove's voice, not bundled verbatim) from
     mattpocock/skills@d574778f94cf620fcc8ce741584093bc650a61d3
     (skills/engineering/to-tickets/SKILL.md, vertical-slice-rules)
     — MIT licensed; see LICENSES/mattpocock-skills.LICENSE. -->

# planning

A `planning` session takes a settled design and turns it into the task tree
that delivers it. First it bounds the useful result. Then it finds the
smallest stages that each leave the product working. Only then does it cut
those stages into tasks of one session each.

**Load the `grove` skill now.** It is the common skill. It holds everything
that this kind does not own: the constraints, the bootstrap, and the execute,
decompose, retire and commit procedures.

`grove` is the bare skill name. If your
harness requires a plugin namespace, use the namespace under which `grove` is
actually installed. Do not assume one. If you cannot find or read the `grove`
skill, follow the launch prompt's rule for a missing kind skill.

Grove keeps a workstream, a grove, as a tree of task files. A leaf is one task
file, and one session does its whole work. A node is a directory of leaves that
share a goal, and its brief is the file that states that goal and its context.
A kind is the type of session that a leaf runs, and each kind has its own
skill. The skill of every kind loads `grove` first. What follows belongs to
`planning`, and no other skill states it.

A `planning` session normally runs with no human present. Like every Grove
session, it may still stop and ask a person. Its deliverable is a tree that
serves a bounded delivery. It is the only kind that grows the tree from a
design. It writes the leaves and the node briefs of a whole stage of the work.
Other kinds add a leaf when their own work surfaces one.

## Bound the first useful outcome

State the useful result that this grove will deliver, and the acceptance that
will show that it works. Match that bar to the requested outcome and its
material risks. Do not turn every imaginable refinement into a completion
condition. Necessary safety checks and obligations that the human already
agreed stay binding. When that bar is met and required work is settled, stop
expanding the grove. Then use its normal finish procedure.

Keep future improvements for a later grove or for the project's backlog. A
possible next increment is not automatically a leaf here.

The existing brief can commit to a broader result. Then keep its acceptance
and its live remainder until the human explicitly agrees to a scope change. A
smaller first delivery must never erase the rest in silence.
`grove/references/decompose.md` owns the test that admits further work. It
also owns the response to repeated handoffs that leave acceptance unchanged.

## Find the working increments before cutting any leaf

A working increment is a stage of the work that leaves the product working, and
delivers behaviour that a check can show.

Before you slice a design into leaves, search actively for the **smallest
independently useful working increments**. Then order them by dependency.
Create a separate grove for every obvious stage that leaves the product
working. Such a stage delivers useful behaviour, and a check can show that it
works. Its successor can build on that behaviour. Changes that **cannot
independently leave the product working** stay in the same increment, even
when their code edits lie in different modules.

The boundary is product behaviour, not the location of the code or the scope
of one design document. Schema expansion, caller migration, lifecycle
cutover, cleanup, methodology and documentation often form groves in
dependency order, when every handoff leaves the checks passing. A new schema
and the only reader that makes it usable do not form two groves. Neither half
is a working increment on its own.

Apply this search to a design from the `decomposition-design` skill as to any
other design. The search binds whether or not that skill is installed.

Only then cut the current increment into leaves of one session each. Tie each
prerequisite to the next working behaviour and its finite handoff. For each
prerequisite leaf, name the working behaviour that it completes or directly
unblocks. Also name the present obstacle, and the finite handoff that lets the
dependent leaf proceed. `grove/references/decompose.md` asks for this
connection before the tree grows. Before you create the leaves, apply the
placement test in `grove/references/decompose.md`:

- Work that fits one leaf stays inline.
- Separate sessions that share the existing scope become ordered siblings.
- A new node needs a distinct subgoal, a joint completion condition and
  shared context.

Record why each proposed node earns another level. Then assess the reading
burden: the briefs that a session reads on its way from the root of the tree
to its leaf. Dependency order alone belongs in the positions of the siblings.
Write the ordered task files, and only the node briefs that this test
justifies. `brief-format.md` in the `grove` skill gives their format.
