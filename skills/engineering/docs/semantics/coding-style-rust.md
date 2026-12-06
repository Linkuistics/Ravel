# coding-style-rust: intended semantics

This record states what the skill `coding-style-rust` makes an agent do, what
it forbids the agent, and what it leaves the agent free to do. The agent is
any session that writes or refactors Rust code. A review compares each cleanup
of the skill with this record. A change that would make the record false is
substantive, and the owner decides it.

The rules in this record are the rules of the original text, the snapshot
that the section "Sources" names. The cleanup of `coding-styles-k89`
converted the text by the writing rules, and then it made the edits that the
section "Edits of the cleanup" lists. Those edits change no rule.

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
- **Changes before this cleanup.** The move from `packs/` to `skills/` renamed
  the file, and it changed no byte.
- **Dependencies.** The skill loads no other skill and has no other file. It
  names these tools: Rust and Cargo, with rustfmt, Clippy, thiserror, anyhow
  and Tokio.

## Purpose and when the skill applies

The skill gives the default coding style for Rust code. The description in the
front matter lists the main subjects: rustfmt settings, thiserror and anyhow,
Tokio, tests first and workspace dependencies. It says to use the skill when
writing or refactoring Rust code.

The original front matter also had a `paths` key, with the glob `**/*.rs`.
Ravel reads no such key, and no delivery passes it to a harness, so the key
had no effect. Question 9 of `review-method-k29` removes it without a
decision.

## What the skill makes the agent do

The first rule decides when every other rule applies.

- **The repository's own configuration wins.** `rustfmt.toml`, `clippy.toml`,
  the workspace `Cargo.toml`, `.editorconfig` and the lint flags that CI
  actually runs are the authority wherever they exist. The other rules are the
  default for a repository that has not decided.

The default rules follow, in the order of the skill's sections.

- **Formatting, with rustfmt.** The edition is 2021. Imports group as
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

- The 2024 edition has been stable since Rust 1.85.0. `proposals.md` holds
  a proposal to make it the default.
- The limit of 20 parameters is far above the default of Clippy's lint
  `too_many_arguments`. The skill does not say which tool enforces it. The
  cleanup left the number, because it is the owner's choice.

## Pinned wording

The conformance runner reads only the kind skills in `skills/`, so the
folder's manifest has no row for this skill.
