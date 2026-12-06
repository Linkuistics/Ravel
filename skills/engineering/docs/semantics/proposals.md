# Proposals for the engineering skills

This file lists the changes to the engineering skills that need the owner's
decision. The cleanup of each skill makes the edits that keep the meaning. A
change of what an agent must do, must not do or may do is substantive. The
cleanup lists such a change here, and it does not apply it. The owner decides
every proposal of this folder in one sitting, `engineering-decisions-k92`. A
later step, `engineering-changes-k93`, applies the approved proposals and
nothing else.

The owner decided every proposal below on 6 December 2026, in the
engineering sitting `engineering-decisions-k92`. Its running log holds each
decision in the owner's words and the full text of each approved change. The
owner approved each proposal that the sitting put, with the recommended
option of each. The owner did not choose an option for the three proposals
on the coding styles. Instead the owner set a rule: each style targets the
latest stable release of its language and its current best practices.

That rule settled two proposals. The Rust default edition became 2024, as
proposed. The Python style stopped recommending
`from __future__ import annotations`. The sitting derived that text from the
rule, and the owner accepted it with the sitting's summary. The proposal on
the style descriptions went back to the owner, who approved it.

The sitting changed these texts before the owner approved them:

- The paragraph of `grove-impl` on a hard-to-reverse decision gained a
  sentence. It covers a session outside a Grove driver's selected task. There,
  a fresh subagent in the session can make the attempt to break the decision.
- The descriptions of the two review kinds say "without the conversation
  that produced it" in place of "in a fresh context".
- The six style descriptions dropped the phrase "for a repository that has
  not chosen its own". The Rust description says "writing tests first".
- The new file of spawn instructions of `doubt-driven-development` opens its
  last paragraph with the sitting's sentences. They keep a cross-model read
  optional and keep the reason for one. The pointer in `SKILL.md` to that
  file follows the new file.
- The section on the session that runs `doubt-driven-development` has the
  sitting's heading and first paragraph.
- The description of `using-codebase-memory` says "the direct and indirect
  effects of a change".

The application `engineering-changes-k93` applied the approved changes. Two
later tasks make the other changes that the sitting approved.
`current-coding-styles-k155` brings the six styles in line with the owner's
rule. `codebase-memory-release-k156` checks `using-codebase-memory` against
the installed release of its program. This file keeps the proposals as the
cleanup wrote them.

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

## doubt-driven-development

The cleanup of `doubt-driven-k90` wrote the proposals in this section. Each
path is relative to `craft/doubt-driven-development/`.

### A plain description for doubt-driven-development

**Original text.** The description in the front matter of `SKILL.md`. The
conversion split it into sentences, and the cleanup did not change it.

```text
In-flight adversarial verification for non-trivial decisions. It materialises a fresh-context reviewer biased to *disprove* a decision before it stands, instead of a post-hoc gate on finished work. Use when about to commit non-trivial code, to make an architectural call under uncertainty, or to work in unfamiliar code. Use when about to assert a property that the compiler cannot verify. Examples are thread safety, idempotence, ordering and an invariant. Use it whenever a confident output would be cheaper to verify now than to debug later.
```

**Proposed text.**

```text
Test a non-trivial decision while the work is in progress. A fresh subagent that has not seen your reasoning tries to disprove the decision before it stands, unlike a review of finished work. Use when about to commit non-trivial code, to make an architectural call under uncertainty, or to work in unfamiliar code. Use when about to assert a property that the compiler cannot verify. Examples are thread safety, idempotence, ordering and an invariant. Use it whenever a confident output would be cheaper to verify now than to debug later.
```

**Reason.** A harness shows the description when it lists the skills. A
person and a model read it to decide whether the skill applies. The original
opens with "In-flight", "materialises" and "post-hoc gate", which the body no
longer uses.

The proposed description says what the agent does in the words of the
cleaned-up body. The cases of use stay the same. Question 9 of
`review-method-k29` counts a changed description as substantive.

**Axis.** Clear for a person.

### Make cross-model review optional in the file of spawn commands

**Original text.** `references/harness-spawns.md`, the second paragraph:

```text
The discipline (ARTIFACT and CONTRACT, never the CLAIM) is the same on every
harness. Only the mechanics of the spawn differ. Cross-model review is
preferred. A model of a different family that reviews the author's output
catches failure modes that self-review cannot catch.
```

**Proposed text.**

```text
The discipline (ARTIFACT and CONTRACT, never the CLAIM) is the same on every
harness. Only the mechanics of the spawn differ. A model of a different family
that reviews the author's output catches failure modes that self-review cannot
catch. A cross-model read stays optional, and it keeps the four safety
properties of `SKILL.md`, step 3.
```

**Reason.** `SKILL.md` says that cross-model review is optional, only for an
interactive session, and opt-in for each cycle. It must never be the default.
The reference file says that it is preferred. An agent that opens the
reference file can take cross-model review as the default, and that breaks
the first safety property. The proposed text keeps the reason for a second
model, and it defers to the body.

**Alternatives.** Remove the paragraph, and let the body carry the rule
alone. The next proposal replaces the whole file, and it includes this
change.

**Axis.** Effective for the model.

### Replace the owner's own spawn commands with a general instruction

**Original text.** `references/harness-spawns.md`, from the heading "From a
Codex session" to the end. The file gives the owner's commands for pi with
the model `kimi-coding/k3` and for Codex with the profile `sol-xhigh`. It
names `~/.zshenv` and two files in `~/.codex/`. The snapshot marked the
skill with the key `assumes-personal-setup: true`, and the cleanup removed
that key.

**Proposed text.** Option A replaces the whole file:

```text
# Starting the reviewer on each harness

This file tells you how to start the fresh-context reviewer of step 3 on
each harness. A harness is the program that runs the agent, such as Claude
Code, Codex or pi.

If the harness has a subagent tool, start a fresh subagent with it, and give
it the adversarial prompt. Pass ARTIFACT and CONTRACT only. Claude Code has
such a tool. pi has none, unless you install a package that adds one.

Without a subagent tool, start a new headless run of the harness with the
same prompt. Pass the prompt through a file, and run the harness read-only.
If you cannot do both, treat the harness as one that forbids the spawn, and
schedule the fresh-context read where it can happen.

For a cross-model read, start a second harness headless on another model,
with the same prompt. Keep the four safety properties of `SKILL.md`, step 3.
Take the exact command, the model and the flags from your installed tool and
your own configuration. They differ across tools, versions and machines.
```

The owner's commands move to the owner's own skills, outside the corpus,
such as PersonalSkills. Option B keeps the file, with the previous proposal
applied. The integration of the review, `doubt-driven-k152`, already brought
the file's commands into line with the four safety properties. Each command
reads the prompt from a file and runs read-only, so option B keeps that.

**Reason.** Ravel ships this skill to every user. The commands work only with
the owner's subscriptions, profiles and shell files. Another user who follows
them gets an error, or a command for a model that they cannot use. The body
already says to take the exact flags from the installed tool. Option A is
the recommendation.

A harness need not have a subagent tool. The README of pi 0.84.2 says "No
sub-agents", so option A gives a route for that case. The route ends in the
skill's existing decline for a harness that forbids the spawn.

**Cost.** The owner loses the commands from the shipped skill. A skill of the
owner's own must carry them, and Ravel must deliver that skill to the owner's
sessions.

**Axis.** Good for its purpose.

### Scope the rule on nested dispatch to the harness

**Original text.** `SKILL.md`, section "Run this skill from the main session",
the first item and the opening of the second:

```text
- **Do not list it in a subagent's own skills.** A subagent that reached step 3
  would try to spawn another subagent. The harness forbids that nested
  dispatch.
- **If you apply it from inside a subagent**, prefer to tell the user that
  doubt-driven development cannot run nested.
```

**Proposed text.**

```text
- **On a harness that forbids nested dispatch, do not list it in a subagent's
  own skills.** A subagent that reached step 3 would try to spawn another
  subagent, and the harness forbids that. Where the harness allows nested
  dispatch, a subagent can apply the skill, within the depth that the harness
  allows.
- **Inside a subagent on a harness that forbids nested dispatch**, prefer to
  tell the user that doubt-driven development cannot run nested.
```

**Reason.** The skill states as a fact for every harness that a subagent
cannot spawn a subagent. The Claude Code note of the Superpowers skills in
this session's skill directories says otherwise. It says that Claude Code
supports nested subagents, three layers below the main conversation by
default, and that `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` adjusts the depth.
The cleanup did not read Claude Code's official documentation, so check the
claim before you rely on it. On such a harness, the rule forces the degraded
fallback where a real fresh-context review is possible.

**Cost.** A subagent that applies the skill spends more of the depth that
the harness allows. The heading "Run this skill from the main session" would
need a scope too.

**Alternatives.** Keep the rule for every harness, and change only its
reason: the main session owns the decision. Or leave the text as it is.

**Axis.** Good for its purpose.

The integration of the review, `doubt-driven-k152`, wrote the three proposals
below. Each settles a conflict between two rules of the original text, which
the review `doubt-driven-k151` found. Each original text quotes the text after
that integration.

### Say how an assertion reaches the reviewer without the CLAIM

**Original text.** `SKILL.md`, step 2, the third item, and step 3:

```text
- Assertion: the claim, plus the evidence that supposedly supports it.
```

```text
**Pass ARTIFACT and CONTRACT only. Never pass the CLAIM.** Your conclusion
biases the reviewer toward agreement.
```

**Proposed text.** Replace the item of step 2:

```text
- Assertion: the evidence that supposedly supports the claim, as the
  artifact. State the property that must hold as the contract, without your
  verdict that it holds.
```

Add this sentence after "Never pass the CLAIM.":

```text
For an assertion, the property under test is the contract. Your verdict that
it holds, and your reason for it, are the CLAIM.
```

**Reason.** For an assertion, the CLAIM of step 1 and the claim of step 2 are
the same text. A person cannot tell whether to give the assertion to the
reviewer or to remove it as a conclusion. The record of intended semantics
repeats both rules. The proposed text gives the reviewer the property to test
and keeps the agent's verdict out. That matches the purpose of step 3: the
reviewer judges whether the artifact satisfies the contract.

**Alternatives.** Keep the claim in the artifact and allow it for an
assertion alone. That weakens the control of bias for the case of the
skill's own example. Or leave the text as it is.

**Axis.** Clear for a person, and effective for the model.

### Allow a new cycle after the contract changes

**Original text.** `SKILL.md`, RECONCILE, the first category, and the red
flags:

```text
1. **Contract misread.** The reviewer flagged it because the CONTRACT that you
   gave was unclear or incomplete. Fix the contract first. Classify the finding
   again in the next cycle.
```

```text
- Spawning a reviewer again on an **unchanged** artifact. The findings stay
  the same, and you are stalling.
```

**Proposed text.** Replace the red flag:

```text
- Spawning a reviewer again when neither the artifact nor the contract
  changed. The findings stay the same, and you are stalling.
```

**Reason.** A contract misread changes the contract and leaves the artifact
as it is. The first category then requires a next cycle, and the red flag can
forbid it. The red flag's own reason, that the findings stay the same, holds
only when the reviewer's whole input is the same. The record of intended
semantics would change, because the red flag forbids less.

**Alternatives.** Keep the red flag, and let the agent classify the finding
again against the fixed contract without a new reviewer. That loses the fresh
read of the fixed contract. Or leave the text as it is.

**Axis.** Clear for a person, and effective for the model.

### Say when a clear instruction exempts a decision

**Original text.** `SKILL.md`, "When NOT to use", the second item:

```text
- Following a clear, unambiguous instruction.
```

**Proposed text.**

```text
- Following a clear, unambiguous instruction, where the instruction itself
  settles the decision. A choice that the instruction leaves to you is still
  a decision, and the list above applies to it.
```

**Reason.** A clear instruction can introduce branching logic or cross a
module boundary. Each of those makes a decision non-trivial. The original
does not say which list wins. The fresh reader of the review paused here
first. The proposed text exempts what the instruction decides, and it keeps
the doubt step for what the agent decides.

**Alternatives.** The triggers always win. That puts a doubt step on many
instructions that the user already settled. Or leave the text as it is.

**Axis.** Clear for a person, and effective for the model.

## simplify-project

The cleanup of `project-tools-k91` wrote the proposals in this section and
the next. Each path in this section is relative to `craft/simplify-project/`.

### Say who approves a change of the contract

**Original text.** `SKILL.md`, "Design the target state", the fifth item:

```text
- Every approved observable difference.
```

`SKILL.md`, "Prove the result", the first condition of completion:

```text
- Every contract difference has approval.
```

**Proposed text.**

```text
- Every observable difference that the contract owner approved.
```

```text
- The contract owner approved every contract difference.
```

**Reason.** The skill names an authorised contract owner for the condition of
a deletion. It also warns that the requester may lack that authority. But it
does not say who approves an observable difference. An agent can take the
request, or its own judgement, as the approval.

The proposed text names the same owner in both places. The record of intended
semantics would change, because the rule then names the approver.

**Alternatives.** Accept the approval of the requester or of the contract
owner. Or leave the text as it is.

**Axis.** Effective for the model, and good for its purpose.

### A plain description for simplify-project

**Original text.** The description in the front matter of `SKILL.md`. The
conversion split it into sentences, and the cleanup did not change it.

```text
Contract-preserving project simplification. Consolidate current-state documentation, and delete proven-dead code and artifacts. Shrink the dependency and directory surface, and reconcile every consumer. Use it on a mature repository that accumulated duplicate docs, historical plans, stale experiments or compatibility scaffolding. Use it also for structure that no longer earns its maintenance cost.
```

**Proposed text.**

```text
Simplify a mature repository, and keep every behaviour that its consumers rely on. Consolidate current documentation, and delete code and artifacts that are proven dead. Reduce the dependencies and directories, and update or preserve every reference that a consumer uses. Use it on a repository that accumulated duplicate docs, historical plans, stale experiments or compatibility scaffolding. Use it also for structure that costs more to maintain than it gives.
```

**Reason.** A harness shows the description when it lists the skills. A
person and a model read it to decide whether the skill applies. The cleaned-up
body states the contract as what a consumer can observe and rely on. The
proposed description uses those words. Question 9 of `review-method-k29`
counts a changed description as substantive.

The integration `project-tools-k154` replaced an earlier phrase, "make every
consumer agree with the change". A reader could take it as a demand for the
consent of each user, and a script cannot give consent. The body asks for no
such approval.

This table sets each old phrase beside its replacement.

| Old phrase | New phrase | What the old phrase says and the new one does not |
|---|---|---|
| "Contract-preserving project simplification" | "Simplify a mature repository, and keep every behaviour that its consumers rely on" | The word "contract". The body explains it in the same words |
| "current-state documentation" | "current documentation" | Nothing |
| "proven-dead" | "proven dead" | Nothing |
| "Shrink the dependency and directory surface" | "Reduce the dependencies and directories" | Nothing |
| "reconcile every consumer" | "update or preserve every reference that a consumer uses" | "Reconcile" also covers a consumer that meets the change by other means than a reference, such as a script that reads a persisted format. The new phrase names the concrete action of the outcome **Move** and of step 2. The preservation ledger in the body still covers every other surface |
| "a mature repository" | "a mature repository", in the first sentence | Nothing |
| "no longer earns its maintenance cost" | "costs more to maintain than it gives" | Nothing |

**Axis.** Clear for a person.

## using-codebase-memory

Each path in this section is relative to `craft/using-codebase-memory/`.

### A plain description for using-codebase-memory

**Original text.** The description in the front matter of `SKILL.md`. The
conversion split it into sentences, and the cleanup did not change it.

```text
Query a codebase knowledge graph from any shell through the codebase-memory-mcp CLI, with search_graph, query_graph (Cypher), trace_path and get_code_snippet. The skill also covers the silent failure modes that make its output lie. Use it to find symbols by pattern, or to trace callers or callees. Use it to assess the blast radius of a change, or to hunt dead code or high fan-in. Use it to compose several graph queries into one answer, or in a harness that has no MCP.
```

**Proposed text.**

```text
Query a knowledge graph of a codebase from any shell, through the command line of codebase-memory-mcp. Search for symbols, run Cypher queries, trace callers and callees, and read the source of a symbol. The tools are search_graph, query_graph, trace_path and get_code_snippet. The skill also covers the silent failures that make a well-formed answer wrong. Use it to find symbols by pattern, or to trace callers or callees. Use it to assess what a change affects, or to find dead code or symbols with many callers. Use it to compose several graph queries into one answer, or in a harness that has no MCP.
```

**Reason.** The original names four tools before it says what they do. It
also uses two metaphors, "make its output lie" and "blast radius". The
proposed text says what each tool does, and it keeps the names, because a
person or a model can match a tool name. Question 9 of `review-method-k29`
counts a changed description as substantive.

This table sets each old phrase beside its replacement.

| Old phrase | New phrase | What the old phrase says and the new one does not |
|---|---|---|
| "a codebase knowledge graph" | "a knowledge graph of a codebase" | Nothing |
| "the codebase-memory-mcp CLI" | "the command line of codebase-memory-mcp" | Nothing |
| "with search_graph, query_graph (Cypher), trace_path and get_code_snippet" | "Search for symbols, run Cypher queries, trace callers and callees, and read the source of a symbol", then the four names | Nothing |
| "the silent failure modes that make its output lie" | "the silent failures that make a well-formed answer wrong" | Nothing |
| "the blast radius of a change" | "what a change affects" | The image of effects that spread outward. "What a change affects" includes the indirect effects, but it does not stress them |
| "hunt dead code or high fan-in" | "find dead code or symbols with many callers" | Nothing |

**Axis.** Clear for a person.

### Check the behaviour notes against the current release

**Original text.** `SKILL.md`, the note under the opening:

```text
> The behaviour was checked against `codebase-memory-mcp 0.8.1`. On a newer
> build, check the stream and truncation rules again before you trust a script
> to them.
```

`references/reading-the-graph.md`, the second paragraph after the opening:

```text
The behaviour was checked against `codebase-memory-mcp 0.8.1`.
```

Both files also say "fourteen tools", and the reference file lists them.

**Proposed text.** None yet. A later `impl` session would check each rule of
both files against the current release. The rule of `grove-impl` on a
version-dependent claim governs that check. The session would then name that
release in both notes, and it would change the table of tools and each rule
that changed.

The same session would also close a gap in the use without MCP. "Invoking
the CLI" says that the CLI has no help for each tool. It tells the agent to
read the parameter names from the MCP tool schemas where it can reach them.
It gives no next action when the agent cannot reach them.

The session would find a source of the parameter names that a shell can
reach, and name it in "Invoking the CLI". If the release has no such source,
the text would say so. It would then tell the agent what to do instead, for
example to use only the arguments that the skill shows.

**Reason.** On 6 December 2026, the installed release was 0.10.6. That
session's tool list had a fifteenth tool, `check_index_coverage`. The text is
true of 0.8.1, and it tells the agent to check the rules again on a newer
build. So each session that applies the skill must check the rules itself, or
trust rules that may have changed. One check in the repository serves every
later session.

The skill names a harness without MCP as a case where it applies. In that
case, an agent that cannot reach the schemas must guess the arguments of a
tool that the examples do not show. The original text has the same gap. The
review `project-tools-k153` raised it, and the integration
`project-tools-k154` added it to this proposal. A new action is a
substantive change, so the owner decides it.

**Cost.** One session, with the program installed and an indexed codebase.
The numbers of the examples come from one measured codebase. A new check
gives new numbers, so the examples change too.

**Alternatives.** Keep the note on 0.8.1, which tells each agent to check the
rules again.

**Axis.** Effective for the model, and good for its purpose.

### Say that a loop always uses the wrapper

**Original text.** `SKILL.md`, "Invoking the CLI", the paragraph after the
wrapper:

```text
Read that stderr, and do not discard it. For an unknown project, it carries
`hint` and the full `available_projects` list. Use a blanket `2>/dev/null` only
after you know that a call works.
```

`references/reading-the-graph.md`, "Compose across tools, not within one":

```text
Use the
`cm` wrapper from `SKILL.md`, never a blanket `2>/dev/null`.
```

**Proposed text.** For `SKILL.md`:

```text
Read that stderr, and do not discard it. For an unknown project, it carries
`hint` and the full `available_projects` list. Use a blanket `2>/dev/null` only
after you know that a call works, and never inside a loop. In a loop, call
every tool through `cm`.
```

**Reason.** The two files give two rules for one case: a call that is known
to work, inside a loop. `SKILL.md` allows a blanket `2>/dev/null` there, and
the reference file forbids it. A loop is where a failed call does the most
damage, because it becomes one fewer row of a plausible answer. The proposed
text puts the stricter rule in `SKILL.md` too, so that both files agree.

**Alternatives.** Let the rule of `SKILL.md` win. The "never" of the reference
file then covers only a call that is not yet known to work. Or leave the text
as it is.

**Axis.** Clear for a person, and effective for the model.
