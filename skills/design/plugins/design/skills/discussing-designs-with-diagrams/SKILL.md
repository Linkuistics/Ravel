---
name: discussing-designs-with-diagrams
description: Grove's visual design guide, read outside a Grove session. The guide covers how to choose the question, the abstraction and the notation of a design diagram. It covers how to check what the diagram means, and how to present it at a stable browser URL. Use when you lead or illustrate a design discussion with diagrams outside a Grove session. Use also when you choose a notation or a view for a design question with no task tree.
harnesses: [any]
---

# discussing-designs-with-diagrams

This skill brings Grove's visual design guide to work outside a Grove
session. The guide covers how to lead a design discussion with diagrams:

- How to choose the question, the abstraction and the notation of a diagram.
- How to check what the diagram means.
- How to present it at a stable browser URL.

Grove drives a piece of work as a tree of task files, with one session for
each task. A kind is a type of Grove session, and each kind has its own
skill.

This skill is not a kind. It needs no task tree. It runs no bootstrap, the
reading with which a Grove session opens. It does not end with the signal
that ends a Grove session. It is only the route to a guide that another skill
owns.

**Read `../grove-design/references/visual-design-discussion.md`**, resolved
relative to this skill's own directory, and follow it. That file is the whole
guide, and `grove-design`, the skill of Grove's design sessions, is its one
owner. The guide's opening says which inputs it takes outside Grove.

**Load neither `grove-design` nor the `grove` skill to get there.** Each of
them opens by loading the bootstrap of a Grove session, which work outside
Grove does not have.

**If that file is absent, the installation of the design pack is
incomplete.** The design pack is the set of design skills that an
installation delivers together, and this skill and `grove-design` are both in
it. In your reply, report the path that you tried, and report that the
installation is incomplete. Do not invoke `grove-design` in its place.
