---
name: writing-specs
description: Write a spec, the agreed design of one area of a system, and keep the set of specs current. Use before you decide whether a design needs a spec, and before you agree test seams with a person. Use also before you write, change, merge or delete a spec.
harnesses: [any]
---

# Writing specs

This skill lets a session write a spec that a team can share and trust. A
spec describes how one area of a system works. A person agrees it before the
work is split into tasks.

The specs live in `docs/specs/`, one file for each spec, named by its slug:
`docs/specs/<slug>.md`.

The rules are in `spec-format.md`. Read that file at these moments:

- Before you decide whether a design needs a spec.
- Before you agree with a person the test seams that the work will be tested
  through. That agreement comes before the spec, and it binds also when no
  spec is written.
- Before you write, change, merge, split or delete a spec.

The file covers five subjects:

- When a spec is written, and when the design stays in the notes of the work.
- How the set of specs stays current, and which text belongs in a spec.
- The suggested shape of a spec.
- Three rules for writing one: synthesise, describe behaviour, and use the
  project's words.
- The rules for choosing test seams.

A spec cites the decision records of its area. The `recording-decisions`
skill holds their rules.
