# coding-style-rust: intended semantics

This record states what the skill `coding-style-rust` makes an agent do, what
it forbids the agent, and what it leaves the agent free to do. The agent is
any session that writes or refactors Rust code. A review compares each cleanup
of the skill with this record. A change that would make the record false is
substantive, and the owner decides it.

The record states the rules of the text after the application
`engineering-changes-k93` and its integration `engineering-changes-k158`. That
text comes from the original, the snapshot that the section "Sources" names.
The cleanup of `coding-styles-k89` converted the text by the writing rules, and
then it made the edits that the section "Edits of the cleanup" lists. Those
edits change no rule.

The owner then approved two changes for this skill. The section "Changes that
the owner approved" states them.

The integration `engineering-changes-k158` then made the wording of the first
rule exact. The section "The change of the integration" states it.

## Sources

- **The original text.** The snapshot commit `9d1911bf` on `main` holds it, at
  `packs/engineering/plugins/engineering/craft/coding-style-rust/SKILL.md`.
  That commit holds the trunk of the EngineeringSkills repository at commit
  `55aff4acbd58c9d27837d3496bb97b08b216b258`, unchanged.
- **Grove.** The skill came from
  `plugins/linkuistics/skills/coding-style-rust/` in Grove commit
  `d65914d57015d88924edf5dc9d22df467ff82264`. The pack's `README.md` names
  that commit, and it says that the move changed no file of this skill.
- **Upstream.** The skill adapts no upstream prose. The pack's `PROVENANCE.md`
  gives the coding styles no section.
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `coding-styles-k89` converted
  the text by the writing rules, and it cleaned the text up.
- **Dependencies.** The skill loads no other skill and has no other file. It
  names these tools: Rust and Cargo, with rustfmt, Clippy, thiserror, anyhow
  and Tokio.

## Purpose and when the skill applies

The skill gives the default coding style for Rust code. The description in the
front matter says the same. It lists the main subjects: rustfmt settings,
error handling with thiserror and anyhow, Tokio for async code, writing tests
first and workspace dependencies. It says that the repository's own
configuration wins, and it says to use the skill when writing or refactoring
Rust code.

The original front matter also had a `paths` key, with the glob `**/*.rs`.
Ravel reads no such key, and no delivery passes it to a harness, so the key
had no effect. Question 9 of `review-method-k29` removes it without a
decision.

## What the skill makes the agent do

The first rule decides when every other rule applies.

- **The repository's own configuration wins.** `rustfmt.toml`, `clippy.toml`,
  the workspace `Cargo.toml`, `.editorconfig` and the lint flags that CI
  actually runs are the authority wherever they exist. Each other rule is the
  default on a point where the repository has not chosen its own. A choice on
  one point does not remove the defaults on the other points.

The default rules follow, in the order of the skill's sections.

- **Formatting, with rustfmt.** The edition is 2024. Imports group as
  `StdExternalCrate`: the standard library, then external crates, then local
  modules. Imports merge at crate level. Field init shorthand is used
  whenever a variable name matches the field name.
- **Function parameters.** A function has at most 20 parameters. A function
  that approaches the limit is a candidate for a configuration struct.
- **Error handling.** Library error types use `thiserror`, with
  `#[derive(Error)]`. Application-level handling uses `anyhow`. A fallible
  function returns `Result`, and errors propagate with `?`. Error messages
  are descriptive and actionable, with enough context to debug.
- **Async code.** Async code uses the Tokio runtime. The agent prefers
  bounded channels to unbounded ones, and it avoids blocking operations in
  async contexts.
- **Testing.** The agent writes the test first, as a failing test for a new
  behaviour or a bug fix. Unit tests sit in a `#[cfg(test)] mod tests` beside
  the code, and integration tests under `tests/`.
- **Dependencies.** Crates use the workspace dependency versions. A deviation
  from them needs a justification. The agent avoids unnecessary
  dependencies, and it prefers the standard library and existing workspace
  dependencies when possible.

## What the skill forbids

- The agent avoids `unwrap`, `expect` and `panic!` in production code.
- It avoids blocking operations in async contexts.

## What the skill leaves the agent free to do

- The refactoring into a configuration struct is a consideration, not a rule.
- A justified deviation from the workspace versions is allowed.
- Each rule yields to the repository's own configuration.

## Reasons that the skill gives

- Workspace versions keep the dependencies consistent.
- The skill gives no reason for the other rules.

## Changes that the owner approved

The owner approved two changes on 6 December 2026, in the sitting
`engineering-decisions-k92`. Its running log holds each decision in the
owner's words and the full text of each approved change.

- **A description that says that the repository's own configuration wins.**
  The description now calls the skill the default coding style for Rust code,
  and it ends with that rule. The original called the rules "coding
  standards". So a model could take the listed tools as mandatory before it
  read the first rule of the body. The sitting dropped the cleanup's phrase
  "for a repository that has not chosen its own". With that phrase, a model
  could skip the whole style in a configured repository. It also says "writing
  tests first" where the original said "test-first testing".
- **The 2024 edition.** The default edition is 2024, the latest edition. The
  original said 2021. The owner's rule on the latest release settled the
  question, so the owner chose no option.

## The change of the integration

The integration `engineering-changes-k158` changed the first rule of the body
on 6 December 2026. The rule said that the other rules are "the default for a
repository that has not chosen its own". The review `engineering-changes-k157`
found that this sentence kept the reading that the sitting removed from the
description. With that reading, a model could skip the whole style in a
configured repository.

The rule now says that each other rule is the default on a point where the
repository has not chosen its own. A choice on one point does not remove the
defaults on the other points. The owner's reason in question 5 of the sitting
settles this reading, so the change adds no policy.

## Edits of the cleanup

The cleanup made these edits after the conversion. Each keeps the rule that
it touches.

- An opening paragraph says what the skill gives and when the agent applies
  it. It restates the description.
- The `paths` key is gone, as the section on the purpose says.
- "What follows is the default for a repo that has not decided" became "The
  rules below are the default for a repository that has not chosen its own".
- "Function Parameters" was a subsection of "Formatting (rustfmt)". It is now
  a section of its own. rustfmt sets none of its rules, and a reader could
  take the limit for a rustfmt setting.

The conversion also replaced words that the writing rules reject. The item on
the parameter limit now names the function and its parameters. The semicolons
became full stops.

## Open points

- **The owner's rule on the latest release.** In the sitting
  `engineering-decisions-k92`, the owner set a rule for the six coding styles.
  Each style targets the latest stable release of its language and that
  language's current best practices. The first rule of each style stays: the
  repository's own configuration wins. The task `current-coding-styles-k155`
  compares this style with that rule, with an official source for each version
  claim.
- The limit of 20 parameters is far above the default of Clippy's lint
  `too_many_arguments`. The skill does not say which tool enforces it. The
  cleanup left the number, because it is the owner's choice.

## Pinned wording

The conformance runner reads only the kind skills in `skills/`, so the
folder's manifest has no row for this skill.
