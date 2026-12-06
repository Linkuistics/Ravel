# engineering-changes-k157

**Reviews:** engineering-changes-k93

## Goal

Challenge the texts of the engineering application that no review has read.
The owner decided the proposals of the engineering folder in the sitting
`engineering-decisions-k92`. Several approved texts differ from the
cleanup's proposals, because the sitting changed them or derived them from
the owner's rule before the owner approved them. No review has read those
texts in the skills. They change how an `impl` session routes a
hard-to-reverse decision and how a model chooses a coding style. They also
change how a Python session treats one import, and how a doubt-driven
session starts its reviewer.

## Context

- **The text before the application.** The parent of this task's producer
  commit, under `skills/engineering/plugins/engineering/`.
- **The text after the application.** The same files in the producer commit.
- **The original text.** The snapshot commit `9d1911bf`, under
  `packs/engineering/plugins/engineering/`.
- **The decisions.** The running log of `engineering-decisions-k92` holds
  each decision in the owner's words and the full text of each approved
  change.
- **The proposals.** `skills/engineering/docs/semantics/proposals.md`. It
  keeps the cleanup's texts, so it shows how each approved text differs from
  them.
- **The contract.** The 15 records of intended semantics in
  `skills/engineering/docs/semantics/`.
- **The manifest.** `skills/engineering/plugins/engineering/conformance/rules.tsv`.
- **The other changed file.** `skills/engineering/README.md`.
- **Grove's core that `grove-impl` cites.** The `grove` skill in
  `skills/looper/plugins/looper/skills/grove/`, in particular
  `references/execute.md`, section "Review ownership inside a picked leaf",
  and `references/decompose.md`.
- **The shared instructions of the clarity reviewer.**
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- The review reports its findings, and it changes no file.
- The report judges the three axes: clear for a person, effective for the
  model and good for the purpose of each skill.
- Each finding names its file and passage, and the axis that it concerns.
- The report labels axis 1 as judged by a model that reads for a person, by
  lesson L41.

## Notes

The review answers these doubts. The first seven are the texts that no
review has read.

<!-- tc: depart long-sentence because the item quotes the owner's approved sentence word for word -->
1. **The sentence in `grove-impl` on a session outside a Grove driver**
   (question 1). The last paragraphs of `grove-impl/SKILL.md` send a
   hard-to-reverse decision to a separate `review-impl` leaf. The sitting
   added: "When no Grove driver started this session for a selected task, a
   fresh subagent in this session can make the attempt instead." Judge
   whether a session can tell when the exception applies. Judge whether the
   sentence conflicts with `references/execute.md`, which forbids an
   in-session adversarial reviewer inside a picked leaf.
2. **The two review descriptions** (question 2). The descriptions of
   `grove-review-impl` and `grove-review-prototype` say "without the
   conversation that produced it". A person chooses a skill from a
   harness's list. Judge whether that person understands what the session
   reads and what it lacks.
3. **The Python item on `from __future__ import annotations`** (question 4).
   The sitting derived the text from the owner's rule on the latest release.
   Judge whether "Do not add" can lead an agent to remove the statement from
   working code. Judge whether a project that supports an older Python still
   gets the right behaviour through the style's first rule.
4. **The six style descriptions** (question 5). Each now names the default
   coding style and says that the repository's own configuration wins. The
   sitting dropped "for a repository that has not chosen its own". The Rust
   description says "writing tests first". Judge whether a model in a
   configured repository still applies the style where the configuration is
   silent.
5. **The general file of spawn instructions** (question 6). The sitting
   wrote the opening sentences of the last paragraph of
   `doubt-driven-development/references/harness-spawns.md`. The application
   wrote the pointer in `SKILL.md` that names the file. Judge whether the
   file still carries the four safety properties for a cross-model read, now
   that it holds no command. Judge whether the pointer says what the file
   holds.
6. **The section on the session that runs `doubt-driven-development`**
   (question 7). The sitting wrote its heading and first paragraph. Judge
   whether the heading, the paragraph and the two items agree on which
   session may apply the skill.
7. **The description of `using-codebase-memory`** (question 16). The sitting
   wrote the sentence on "the direct and indirect effects of a change". The
   description has seven sentences, and that sentence has 22 words, beyond
   the writing checker's limits. No marker can accept a finding in front
   matter. Judge whether the description is still clear to a person.
8. **Each approved change.** Compare each change in the sitting's running
   log with the new text. Each approved text must match the running log word
   for word. Look for a change that is not in the owner's text, and for a
   rejected or unapproved change. Two later tasks own the other approved
   changes: `current-coding-styles` and `codebase-memory-release`.
9. **The records and the README.** Check that each record describes the new
   text. Look for a rule that a record leaves out or misstates. Check that
   the two tables of the folder's README agree with the new descriptions.

For axis 1, give a fresh subagent only two things, as the cleanup protocol
in `_corpus-review.md` states. They are one skill directory after the
application and the shared instructions of the clarity reviewer. Give
`grove-impl` and `doubt-driven-development` a subagent each. The other
skills changed in their descriptions or in single items, so the review
judges those texts itself. Compare each explanation with its record.

`coding-style-python` and `doubt-driven-development` are screened, so this
review and its integration land before `screen-run`.

A note outside this folder: the glossary of Grove's core,
`looper/plugins/CONTEXT.md`, entry "Personal-setup assumption", still says
that `doubt-driven-development` carries a key that the cleanup removed. The
review of Grove's core owns that entry, and this review need not judge it.

The integration, if the review cuts one, owns each correction.
