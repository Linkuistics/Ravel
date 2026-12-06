---
name: grove-review-prototype
description: The skill for a Grove `review-prototype` session. The session reads one prototype without the conversation that produced it, and challenges it. It inspects without changing anything, and it reports findings without fixes. Use when the launch prompt names this skill, or when running a `review-prototype` session in a Grove working tree.
harnesses: [any]
---

# review-prototype

A `review-prototype` session reads one prototype in a fresh context, without the
conversation that produced it, and challenges it. It inspects without
changing anything, and it reports findings without fixes.
`references/review.md` names what it reads and what it asks of a prototype.

**Load the `grove` skill now**, and read `references/review.md` in it.
`grove` is the bare skill name. If your harness requires a plugin namespace, use
the namespace under which `grove` is actually installed. Do not assume one. If
you cannot find or read the `grove` skill, follow the launch prompt's rule for a
missing kind skill.

A kind is a type of Grove session, and each kind has its own skill. The five
`review-*` kinds are one family with one procedure, and `references/review.md`
states it. The file gives the goal, the deliverable, what a review may not do
and what each of the five reads looks for. This skill states none of it a
second time.

The `grove` skill, the common skill that every kind loads, holds everything
else: the constraints, the bootstrap, and the execute, decompose, retire and
commit procedures.

Your artifact is the prototype that the `prototype` leaf beside this review
produced. A leaf is one task file of Grove's task tree, and a review leaf sits
next to the leaf that it reviews.
