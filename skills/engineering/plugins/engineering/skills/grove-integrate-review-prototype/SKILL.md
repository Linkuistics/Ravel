---
name: grove-integrate-review-prototype
description: The skill for a Grove `integrate-review-prototype` session. The session checks each finding of one `review-prototype` session, and it applies the findings that are real. Use when the launch prompt names this skill, or when running an `integrate-review-prototype` session in a Grove working tree.
harnesses: [any]
---

# integrate-review-prototype

An `integrate-review-prototype` session checks each finding of one
`review-prototype` session, and it applies the findings that are real.

**Load the `grove` skill now**, and read `references/integrate-review.md`
in it. `grove` is the bare skill name. If your harness requires a plugin
namespace, use the namespace under which `grove` is actually installed. Do not
assume one. If you cannot find or read the `grove` skill, follow the launch
prompt's rule for a missing kind skill.

A kind is a type of Grove session, and each kind has its own skill. The five
`integrate-review-*` kinds are one family with one procedure, and
`references/integrate-review.md` states it. Each of them sorts the findings
of one review and applies the real ones. The file gives the goal and the
shared triage. It says where the session reads the findings, what each of the
five may change and what is too large for this session. This skill states none
of it a second time.

The `grove` skill, the common skill that every kind loads, holds everything
else: the constraints, the bootstrap, and the execute, decompose, retire and
commit procedures.

The review that you integrate is a `review-prototype` leaf, one task file of
Grove's task tree. Your task body names that leaf by its handle. A handle is
the stable name of a task, such as `plan-k1`, and it does not change when the
tree moves the file.
