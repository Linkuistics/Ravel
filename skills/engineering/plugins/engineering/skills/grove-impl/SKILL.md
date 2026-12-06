---
name: grove-impl
description: The `impl` session kind — produce code, docs, or tests that ship, verifying framework decisions against the source rather than memory. Use when a grove mandate names this skill, or when running an `impl` session in a grove working tree.
harnesses: [any]
---

<!-- adapted (paraphrased into grove's voice, not bundled verbatim) from
     addyosmani/agent-skills@13e43f23 (skills/source-driven-development)
     — MIT licensed; see LICENSES/addyosmani-agent-skills.LICENSE. -->

# impl

**Load the `grove` skill now.** It is the shared spine. It holds everything
that this kind does not own: the constraints, the bootstrap, and the execute,
decompose, retire and commit procedures. `grove` is the bare skill name. If your
harness requires a plugin namespace, use the namespace under which `grove` is
actually installed. Do not assume one.

If you cannot find or read the `grove` skill, follow the launch prompt's rule
for a missing kind skill. What follows belongs to `impl`, and no other skill
states it.

**impl** (AFK) produces code, docs or tests. The deliverable is an artifact
that ships.

## Verify a framework decision against the source, not your memory

Sometimes correctness depends on the **version** of a framework or library.
Then training data is not evidence. An API that you remember may have been
deprecated two releases ago. Version-invariant logic, renames and plumbing are
exempt. For the rest, follow these steps:

- **Read the manifest first.** That is `Cargo.toml`, `package.json`,
  `pyproject.toml`, `go.mod` or whatever pins the version. The version decides
  which pattern is correct, so a guess defeats the exercise.
- **Fetch the official source.** That is the project's own docs or changelog
  for that version. Use Context7 (`resolve-library-id` → `query-docs`) or your
  harness's web-fetch tool. Official docs outrank Stack Overflow, blog posts
  and training data. This step reads and runs nothing, so it satisfies
  constraint 2.
- **Cite at the decision site.** Put a one-line comment with the source URL
  beside the non-obvious call. The next reader can then verify it without
  you. A citation that lives only in the chat is lost. A citation in the code
  is walk-away-able.
- **Flag what you could not verify.** "No official source found. Based on
  training data, verify before relying on it" beats false confidence. The
  absence is itself a finding.

**When the decision is also hard to reverse, cite the source *and* have a fresh
context try to break it.** That case is one of the occasions for the leaf-wide
review allowance in `references/execute.md`. The citation says what the API
is. The doubt pass says whether the call that builds on it survives an
adversarial read.
