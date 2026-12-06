# Proposals for the engineering skills

This file lists the changes to the engineering skills that need the owner's
decision. The cleanup of each skill makes the edits that keep the meaning. A
change of what an agent must do, must not do or may do is substantive. The
cleanup lists such a change here, and it does not apply it. The owner decides
every proposal of this folder in one sitting, `engineering-decisions-k92`. A
later step, `engineering-changes-k93`, applies the approved proposals and
nothing else.

Each proposal gives four things:

- **Original text:** the text as it stands, with its file.
- **Proposed text:** the replacement, or the new text.
- **Reason:** why the change helps.
- **Axis:** the aim of the review that the change serves. The review has
  three aims. The text is clear for a person. The skill is effective for the
  model. The skill is good for its purpose.

Some proposals also state a **cost** or the **alternatives**. A path without a
folder is relative to `plugins/engineering/`. Each original text quotes the
text after the cleanup of the leaf that wrote the proposal. The record of
each skill states the rules of the snapshot text at commit `9d1911bf`.

Three cleanup leaves write to this file, in this order: `coding-styles-k89`,
`doubt-driven-k90` and `project-tools-k91`. Each leaf adds its own sections.

## The six kind skills

The cleanup of `coding-styles-k89` wrote the proposals in this section and
the next two.

### A plain description for each kind skill

**Original text.** The descriptions in the front matter of the six
`SKILL.md` files in `skills/`. The cleanup did not change them.

```text
grove-impl: The `impl` session kind — produce code, docs, or tests that ship, verifying framework decisions against the source rather than memory. Use when a grove mandate names this skill, or when running an `impl` session in a grove working tree.

grove-prototype: The `prototype` session kind — build a cheap, deliberately throwaway artifact whose deliverable is the human reaction it provokes. Use when a grove mandate names this skill, or when running a `prototype` session in a grove working tree.

grove-review-impl: The `review-impl` session kind — a fresh-context, inspection-only adversarial read of one implementation, producing findings and no fixes. Use when a grove mandate names this skill, or when running a `review-impl` session in a grove working tree.

grove-review-prototype: The `review-prototype` session kind — a fresh-context, inspection-only adversarial read of one prototype, producing findings and no fixes. Use when a grove mandate names this skill, or when running a `review-prototype` session in a grove working tree.

grove-integrate-review-impl: The `integrate-review-impl` session kind — triage one `review-impl` leaf's findings and apply the real ones. Use when a grove mandate names this skill, or when running an `integrate-review-impl` session in a grove working tree.

grove-integrate-review-prototype: The `integrate-review-prototype` session kind — triage one `review-prototype` leaf's findings and apply the real ones. Use when a grove mandate names this skill, or when running an `integrate-review-prototype` session in a grove working tree.
```

**Proposed text.**

```text
grove-impl: The skill for a Grove `impl` session. The session produces code, documents or tests that ship. It verifies each framework decision that depends on a version against the official source, not against memory. Use when the launch prompt names this skill, or when running an `impl` session in a Grove working tree.

grove-prototype: The skill for a Grove `prototype` session. The session builds a cheap, deliberately throwaway artifact for a person to react to. The person's reaction is the deliverable. Use when the launch prompt names this skill, or when running a `prototype` session in a Grove working tree.

grove-review-impl: The skill for a Grove `review-impl` session. The session reads one implementation in a fresh context and tries to break it. It inspects without changing anything, and it reports findings without fixes. Use when the launch prompt names this skill, or when running a `review-impl` session in a Grove working tree.

grove-review-prototype: The skill for a Grove `review-prototype` session. The session reads one prototype in a fresh context and challenges it. It inspects without changing anything, and it reports findings without fixes. Use when the launch prompt names this skill, or when running a `review-prototype` session in a Grove working tree.

grove-integrate-review-impl: The skill for a Grove `integrate-review-impl` session. The session checks each finding of one `review-impl` session, and it applies the findings that are real. Use when the launch prompt names this skill, or when running an `integrate-review-impl` session in a Grove working tree.

grove-integrate-review-prototype: The skill for a Grove `integrate-review-prototype` session. The session checks each finding of one `review-prototype` session, and it applies the findings that are real. Use when the launch prompt names this skill, or when running an `integrate-review-prototype` session in a Grove working tree.
```

**Reason.** A harness shows the description when it lists the skills, and a
person reads it to decide whether a skill applies. The originals use words
that only Grove's texts explain: "session kind", "triage", "a fresh-context,
inspection-only adversarial read" and "a grove mandate". The proposed
descriptions say what the session does in plain words. They name the launch
prompt, as the approved descriptions of the research skills do. Question 9 of
`review-method-k29` counts a changed description as substantive, so the owner
decides it.

**Axis.** Clear for a person.

## The six coding styles

### Each description says that the repository's own configuration wins

**Original text.** The descriptions in the front matter of the six
`SKILL.md` files in `craft/`. The cleanup did not change them.

```text
coding-style-bash: Bash coding standards — strict mode, shellcheck/shfmt, quoting, local-scoped functions, bats-core testing. Use when writing or refactoring Bash scripts.

coding-style-elixir: Elixir coding standards — mix format, Credo, OTP supervision, tagged-tuple error handling, ExUnit, Phoenix. Use when writing or refactoring Elixir code.

coding-style-python: Python coding standards — Ruff, pyright strict, type hints, asyncio, uv, pytest. Use when writing or refactoring Python code.

coding-style-rust: Rust coding standards — rustfmt settings, thiserror/anyhow error handling, Tokio async, test-first testing, workspace dependencies. Use when writing or refactoring Rust code.

coding-style-swift: Swift coding standards — swift-format, typed throws, structured concurrency, SwiftPM, swift-testing. Use when writing or refactoring Swift code.

coding-style-typescript: TypeScript coding standards — Biome, strict tsconfig, no any, Result types, async hygiene, vitest. Use when writing or refactoring TypeScript code.
```

**Proposed text.**

```text
coding-style-bash: The default coding style for Bash scripts, for a repository that has not chosen its own. It covers strict mode, ShellCheck and shfmt, quoting, functions with local variables, and bats-core tests. The repository's own configuration wins. Use when writing or refactoring Bash scripts.

coding-style-elixir: The default coding style for Elixir code, for a repository that has not chosen its own. It covers mix format, Credo, OTP supervision, error handling with tagged tuples, ExUnit and Phoenix. The repository's own configuration wins. Use when writing or refactoring Elixir code.

coding-style-python: The default coding style for Python code, for a repository that has not chosen its own. It covers Ruff, pyright in strict mode, type hints, asyncio, uv and pytest. The repository's own configuration wins. Use when writing or refactoring Python code.

coding-style-rust: The default coding style for Rust code, for a repository that has not chosen its own. It covers rustfmt settings, error handling with thiserror and anyhow, Tokio for async code, tests first and workspace dependencies. The repository's own configuration wins. Use when writing or refactoring Rust code.

coding-style-swift: The default coding style for Swift code, for a repository that has not chosen its own. It covers swift-format, typed throws, structured concurrency, SwiftPM and swift-testing. The repository's own configuration wins. Use when writing or refactoring Swift code.

coding-style-typescript: The default coding style for TypeScript code, for a repository that has not chosen its own. It covers Biome, a strict tsconfig, no `any`, Result types, careful async code and vitest. The repository's own configuration wins. Use when writing or refactoring TypeScript code.
```

**Reason.** The first rule of each body is that the repository's own
configuration wins, and every other rule is a default. The descriptions list
the tools as if they were mandatory standards. A model reads the description when
it chooses a skill, and it can apply the tools before it reads that rule. The
regression screen tests this case: its task `py-config` gives a project whose
configuration differs from the defaults of `coding-style-python`.

The proposed descriptions keep each list, and they state the rule that governs
it. "Async hygiene" becomes "careful async code", because "hygiene" is a
metaphor.

**Cost.** Each description gains about 20 words.

**Axis.** Effective for the model.

### Make the 2024 edition the Rust default

**Original text.** `craft/coding-style-rust/SKILL.md`, "Formatting
(rustfmt)":

```text
- **Edition:** 2021
```

**Proposed text.**

```text
- **Edition:** 2024
```

**Reason.** Rust 1.85.0 stabilised the 2024 edition on 20 February 2025. The
release announcement says: "This stabilizes the 2024 edition as well."
(<https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/>). The edition guide
lists 1.85.0 as the release of the 2024 edition
(<https://doc.rust-lang.org/edition-guide/rust-2024/index.html>). The default
applies only to a repository that has not chosen its own edition, because
the repository's configuration wins.

**Cost.** A new project on the 2024 edition needs Rust 1.85.0 or later. The
sources that the cleanup read do not say how long the 2021 edition stays
supported.

**Alternatives.** Remove the line, so that the edition comes from Cargo's
default for a new project. The cleanup did not check that default against a
source.

**Axis.** Good for its purpose.

### Move the Python version boundary for `from __future__ import annotations`

**Original text.** `craft/coding-style-python/SKILL.md`, "Type Hints":

```text
- Use `from __future__ import annotations` in libraries targeting Python <3.12
```

**Proposed text.**

```text
- Use `from __future__ import annotations` in libraries that support a Python version before 3.14
```

**Reason.** Python 3.14 evaluates annotations lazily by default, through
PEP 649 and PEP 749. The notes of 3.14 say: "The annotations on functions,
classes, and modules are no longer evaluated eagerly." They add that this
holds "except if `from __future__ import annotations` is used"
(<https://docs.python.org/3/whatsnew/3.14.html>). The notes of 3.12 show no
change to the future import (<https://docs.python.org/3/whatsnew/3.12.html>).

So the boundary 3.12 matches no release. Under the original rule, a library
that supports 3.12 or 3.13 does not get the import by default.

<!-- tc: depart spelling because the sentence quotes the Python reference verbatim -->
The import is optional on every version. The `__future__` reference lists
its mandatory release as "Never". The footnote says that the change "was
delayed and ultimately canceled"
(<https://docs.python.org/3.14/library/__future__.html#future.annotations>).
A library needs the import only when its annotations or the tools that read
them need postponed evaluation. That last point is an inference from the
documented optional semantics, not a quotation.

**Cost.** The import is deprecated. The versioned 3.14 notes, read in full
on 6 December 2026, say that the statement "is now deprecated". They say
that its removal "will not happen until after Python 3.13 reaches its end of
life in 2029"
(<https://docs.python.org/3.14/whatsnew/3.14.html#from-future-import-annotations>).
The proposed text would therefore recommend a deprecated statement to every
library that supports 3.13.

<!-- tc: depart spelling because the sentence quotes the Python notes verbatim -->
The import also keeps its old meaning. The same notes say: "In Python 3.14,
the behavior of code using `from __future__ import annotations` is
unchanged." The statement still turns annotations into strings. That differs
from the deferred evaluation that 3.14 gives by default. So the import does
not give a library on 3.12 or 3.13 the behaviour of 3.14.

**Alternatives.** Remove the rule, and let each library choose. Or add that
code which needs only Python 3.14 or later omits the import. The porting
section of the 3.14 notes supports the second alternative. It says that a
project "may well be able to remove that import once you support only Python
3.14 and newer".

The regression screen runs `coding-style-python`, and its simplified variant
takes the text of `HEAD`. An approved change therefore reaches the screen.

**Axis.** Good for its purpose.

## grove-impl

### Send a hard-to-reverse decision to a review leaf

**Original text.** `skills/grove-impl/SKILL.md`, the last paragraph:

```text
**When the decision is also hard to reverse, cite the source *and* have a fresh
context try to break it.** That case is one of the occasions for the leaf-wide
review allowance in `references/execute.md`. The citation says what the API
is. The attempt to break the decision says whether the call that builds on the
API survives.
```

The folder's `README.md`, section "Kinds":

```text
`grove-impl` also names the spine's `references/execute.md`, which states the
leaf-wide review allowance.
```

**Proposed text.** Option A replaces the paragraph:

```text
**When the decision is also hard to reverse, cite the source *and* have a fresh
context try to break it.** That fresh context is a separate `review-impl`
leaf. The section "Review ownership inside a picked leaf" of
`references/execute.md` sends every adversarial review to such a leaf. When
the work reaches a reviewable boundary, cut the leaf as
`references/decompose.md` directs. Write the decision, its citation and your
specific doubt into its body. When this leaf already cuts a `review-impl`
leaf, add the doubt to that leaf's body.

The citation says what the API is.
The review says whether the call that builds on the API survives an attempt
to break it.
```

Option A also replaces the README sentence:

```text
`grove-impl` also names the common skill's `references/execute.md`, which
sends an adversarial review to a separate `review-impl` leaf.
```

Option B leaves the text as it is.

**Reason.** Grove's common skill has no "leaf-wide review allowance" any
more. Its `references/execute.md`, in `skills/looper` and in the installed
Grove v22.15.0, has the section "Review ownership inside a picked leaf". That
section says: "An adversarial review requires a separate `review-<producer>`
leaf." It also forbids a session to "substitute an in-session adversarial
reviewer".

The skill tells the agent to use an allowance that no longer exists, for a
review that the common skill sends elsewhere. An agent must guess which rule
wins. Option A states the common skill's route, and it is the
recommendation. It keeps both phrases that the conformance manifest
pins, so no row changes.

**Cost.** Option A adds a review leaf for a hard-to-reverse decision, when
the leaf cuts no review of its own. Option B keeps a pointer to a section that
does not exist.

**Alternatives.** A fresh-context check inside the session, as a routine
check. `references/execute.md` forbids relabelling an adversarial review as
routine verification, so this alternative needs a change of Grove's common
skill first.

**Axis.** Effective for the model.
