---
name: grove-review-design
description: The `review-design` session kind — a fresh-context, inspection-only adversarial read of one design artifact — a spec, an ADR set, or both, producing findings and no fixes. Use when a grove mandate names this skill, or when running a `review-design` session in a grove working tree.
harnesses: [any]
---

# review-design

**Load the `grove` skill now**, and read `references/review.md` in it.
`grove` is the bare skill name. If your harness requires a plugin namespace, use
the namespace under which `grove` is actually installed. Do not assume one. If
you cannot find or read the `grove` skill, follow the launch prompt's rule for a
missing kind skill.

The five `review-*` kinds are one family with one procedure, and that file
states it. It gives the goal, the deliverable, what a review may not do and
what each of the five reads looks for. This skill states none of it a second
time. The spine holds everything else: the constraints, the bootstrap, and the
execute, decompose, retire and commit procedures.

Your artifact is the design artifact: a spec, an ADR set, or both. The
`design` leaf that this review sits beside produced it.
