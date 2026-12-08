## What one commit contains

This file tells a session how to commit its finished task. Grove keeps a
workstream as a tree of task files under `.grove/`. A leaf is one task file,
and one session does its work. A node is a directory of leaves that share a
goal.

One task is **one focused commit**. That commit holds the artifact, whatever the
grow verbs wrote, and the `DONE` rename that retires the leaf. A grow verb is a
`grove-llm` command that adds a leaf or a node, such as `leaf-add`. It holds them
together with anything the cascade above promoted or added. That is the close
cascade of `references/retire.md`, which closes each node that the retirement
leaves with no live leaf.

Every item in that list exists once the retirement procedure of
`references/retire.md` ends. That procedure is more than the command
`leaf-retire`, which renames one file. It also names the provider evidence and
closes nodes. That is why retirement comes before the commit: the message
cannot name a node you have not yet closed. A change that another skill needs
first, such as the conversion of a document, goes into its own commit before
the commit of the task.

## Where the boundary falls

That commit is also the boundary that the *next* session opens on. Grove
uses jj (Jujutsu) for version control, and in jj the working copy *is* a
commit, named `@`. The edits of this session are already in `@`. So
`jj describe -m` records the task but leaves that change open. Then jj
snapshots the first edit of the next session into *this* task's commit.

**Seal it**: run `jj new` after describing, once the rename has landed, so the
next session opens on its own empty change. `jj commit -m` does exactly those
two steps. Sealing is the last act of the boundary, for the same reason that
retirement comes before it. A `jj new` taken early puts every later edit into
the *next* task's change. Examples are the rename, a promoted ADR and a
`leaf-add`.

An unsealed change is costly to separate later. `jj split <fileset>` cannot
separate a file that both tasks touched, and then the operation log is the only
way back.

Nothing needs staging first. A tree verb moves files with `rename(2)`, and it
records nothing of its own. jj snapshots the whole working copy. So a `DONE`
mark, a `leaf-insert` shift and a `leaf-decompose` are all already in `@` when
you describe it.

**The boundary above is the whole of what a grove session
needs, and it binds on its own.** Beyond it, the `using-jujutsu` skill adds depth on jj,
and it does not complete this rule. So a checkout without that skill commits
correctly from this file alone.

Grove drives jj, and it refuses a working tree that is not jj-enabled. So the
session has no version control system to choose. The driver is the `grove`
program that launched the session. It states the version control of this
working tree and its resolved root, and that statement is definitive.

## Why the handle, and not the position

Each leaf and node has a handle, `<slug>-k<key>`. The slug is a short name, and
the key is a number. Positions and paths move when a tree verb renumbers or
reorders the tree. A `leaf-insert` shifts every later sibling, and a
`leaf-decompose` turns the path of a leaf into a directory. But the handle is
permanent. Grove assigns it once and never reuses it.

So a commit message that names the work
item by its handle stays meaningful after a restructure. A message that names
`04-impl--extract` names a coordinate that may already belong to something else.
Grove's design of the task tree states the same rule (task-tree-scheme §5).
Name each node the cascade closed the same way, alongside
the leaf's own.

**Do not compensate for the bare stem with a subject convention.** A `review:`
or `impl:` prefix would restate the kind that the filename of the leaf already
carries, and nothing validates that prefix. That filename survives in the diff
forever, for two reasons. Retirement before the commit puts the `DONE` rename
in the task's own commit. The teardown at the end of the grove removes
`.grove/` from the tip, not from history. So the diff names the kind either
way.
