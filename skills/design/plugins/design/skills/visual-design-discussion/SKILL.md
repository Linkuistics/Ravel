---
name: visual-design-discussion
description: Grove's visual design guide, read outside a Grove session. The guide covers how to choose the question, the abstraction and the notation of a design diagram. It covers how to check what the diagram means, and how to present it at a stable browser URL. Use when you lead or illustrate a design discussion with diagrams outside a Grove session. Use also when you choose a notation or a view for a design question with no task tree.
harnesses: [any]
---

# visual-design-discussion

This skill is not a Grove session kind. It needs no task tree, runs no
bootstrap and signals nothing. It is only the route to a guide that another
skill owns.

**Read `../grove-design/references/visual-design-discussion.md`**, resolved
relative to this skill's own directory, and follow it. That file is the whole
guide, and `grove-design` is its one owner. Its opening says which inputs it
takes outside Grove.

**Load neither `grove-design` nor the `grove` skill to get there.** Each opens
by loading a session's bootstrap, which work outside Grove does not have.

**If that file is absent, the installation of the design pack is
incomplete.** Report the path that you tried, and report that the installation
is incomplete. Do not invoke `grove-design` in its place.
