---
name: grove-impl
description: The `impl` session kind — produce code, docs, or tests that ship, verifying framework decisions against the source rather than memory. Use when a grove mandate names this skill, or when running an `impl` session in a grove working tree.
harnesses: [any]
---

<!-- adapted (paraphrased into grove's voice, not bundled verbatim) from
     addyosmani/agent-skills@13e43f23 (skills/source-driven-development)
     — MIT licensed; see LICENSES/addyosmani-agent-skills.LICENSE. -->

# impl

An `impl` session produces code, documents or tests that ship. It verifies
each framework decision against the official source, not against memory.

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
of this skill belongs to the `impl` kind, and no other skill states it.

An `impl` session normally runs without a human. Like every Grove session, it
may still stop and ask a person, as the `grove` skill allows. Its deliverable
is an artifact that ships.

## Verify a framework decision against the source, not your memory

Sometimes correctness depends on the **version** of a framework or library.
Then training data is not evidence. An API that you remember may have been
deprecated two releases ago. Logic that does not depend on a version, renames
and plumbing are exempt. For the rest, follow these steps:

- **Read the manifest first.** That is the file that pins the version, such
  as `Cargo.toml`, `package.json`, `pyproject.toml` or `go.mod`. The version
  decides which pattern is correct, so a guess defeats the purpose of this
  step.
- **Fetch the official source.** That is the project's own documentation or
  changelog for that version. Use Context7, a documentation service that you
  query with `resolve-library-id` and then `query-docs`. Or use your harness's
  web-fetch tool. Official documentation outranks Stack Overflow, blog posts
  and training data. This step reads a page and runs no program, so it keeps
  the second constraint of the `grove` skill: read, do not run.
- **Cite at the decision site.** Put a one-line comment with the source URL
  beside the non-obvious call. The next reader can then verify it without
  you. A citation that lives only in the chat is lost with the chat. A
  citation in the code stays with the code, and a reader needs neither this
  session nor Grove to find it.
- **Flag what you could not verify.** Write a note such as "No official
  source found. Based on training data, verify before relying on it". That
  note beats false confidence. The absence of a source is itself a finding.

**When the decision is also hard to reverse, cite the source *and* have a fresh
context try to break it.** That case is one of the occasions for the leaf-wide
review allowance in `references/execute.md`. The citation says what the API
is. The attempt to break the decision says whether the call that builds on the
API survives.
