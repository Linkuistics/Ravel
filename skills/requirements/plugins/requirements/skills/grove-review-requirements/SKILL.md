---
name: grove-review-requirements
description: The `review-requirements` session kind — a fresh-context, inspection-only adversarial read of one requirements artifact, producing findings and no fixes. Use when a grove mandate names this skill, or when running a `review-requirements` session in a grove working tree.
harnesses: [any]
---

# review-requirements

**Load the `grove` skill now**, and read `references/review.md` in it.
`grove` is the bare skill name. If your harness requires a plugin namespace, use
the namespace under which `grove` is actually installed. Do not assume one. If
you cannot find or read the `grove` skill, follow the launch prompt's rule for a
missing kind skill.

A kind is a type of Grove session, and each kind has its own skill. The five
`review-*` kinds are one family with one procedure, and `references/review.md`
states it. Each of them reads one artifact in a fresh context, inspects it
only, and reports findings without fixes. The file gives the goal, the
deliverable, what a review may not do and what each of the five reads looks
for. This skill states none of it a second time.

The `grove` skill, the common skill that every kind loads, holds everything
else: the constraints, the bootstrap, and the execute, decompose, retire and
commit procedures.

Your artifact is the requirements artifact: the text in which the
`requirements` leaf beside this review recorded what should be built. A leaf
is one task file of Grove's task tree, and a review leaf sits next to the leaf
that it reviews.
