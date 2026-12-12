# applying-rust-coding-conventions: intended semantics

This record states what the skill `applying-rust-coding-conventions` makes an agent do, what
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

The task `current-coding-styles-k155` then applied the owner's rule on the
latest release. It brought the text up to the latest stable release of Rust
and the current official guidance of its tools. The section "Changes under
the owner's rule" states each change and its source.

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
- **Official sources.** The section "Changes under the owner's rule" names
  the official source of each version claim and of each changed rule.
- **Dependencies.** The skill loads no other skill and has no other file. It
  names these tools: Rust and Cargo, with rustfmt, Clippy, thiserror, anyhow
  and Tokio.

## Purpose and when the skill applies

The skill gives the default coding style for Rust code. The description in the
front matter says the same. It lists the main subjects: Rust 1.100 and the
2024 edition, rustfmt settings and Clippy. It also lists error handling with
thiserror and anyhow, Tokio for async code, writing tests first and workspace
dependencies. It says that the repository's own configuration wins, and it
says to use the skill when writing or refactoring Rust code.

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

- **The version.** The style targets Rust 1.100, the latest stable release,
  and the 2024 edition, the latest edition. `Cargo.toml` sets
  `edition = "2024"`.
- **Formatting, with rustfmt.** `rustfmt.toml` sets `style_edition = "2024"`,
  so that `rustfmt` and `cargo fmt` format alike. Imports group as
  `StdExternalCrate`: the standard library, then external crates, then local
  modules. Imports merge at crate level. These two options work only on a
  nightly rustfmt with `unstable_features = true`. On a stable toolchain, the
  agent groups and merges imports this way by hand. Field init shorthand is
  used whenever a variable name matches the field name, with
  `use_field_init_shorthand = true`.
- **Linting, with Clippy.** Clippy runs in CI with warnings denied, so that a
  lint fails the run.
- **Function parameters.** A function has at most 20 parameters.
  `clippy.toml` sets `too-many-arguments-threshold = 20`, because Clippy warns
  above 7 by default. A function that approaches the limit is a candidate for
  a configuration struct.
- **Error handling.** Library error types use `thiserror`, with
  `#[derive(Error)]`. Application-level handling uses `anyhow`. A fallible
  function returns `Result`, and errors propagate with `?`. Where a panic is
  justified, the agent uses `expect` with a message that says why the value
  is always present, and not `unwrap`. Error messages
  are descriptive and actionable, with enough context to debug.
- **Async code.** Async code uses the Tokio runtime. The agent prefers
  bounded channels to unbounded ones, and it avoids blocking operations in
  async contexts. Blocking work runs through `tokio::task::spawn_blocking`.
- **Testing.** The agent writes the test first, as a failing test for a new
  behaviour or a bug fix. Unit tests sit in a `#[cfg(test)] mod tests` beside
  the code, and integration tests under `tests/`.
- **Dependencies.** Crates use the workspace dependency versions. A deviation
  from them needs a justification. The agent avoids unnecessary
  dependencies, and it prefers the standard library and existing workspace
  dependencies when possible.

## What the skill forbids

- The agent avoids `unwrap`, `expect` and `panic!` in production code.
- Where a panic is justified, it does not use `unwrap`.
- It avoids blocking operations in async contexts.

## What the skill leaves the agent free to do

- The refactoring into a configuration struct is a consideration, not a rule.
- A justified deviation from the workspace versions is allowed.
- Each rule yields to the repository's own configuration.

## Reasons that the skill gives

- Workspace versions keep the dependencies consistent.
- `style_edition` makes `rustfmt` and `cargo fmt` format alike.
- Two import options work only on a nightly rustfmt.
- Clippy warns above 7 arguments by default.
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

## Changes under the owner's rule

The task `current-coding-styles-k155` made these changes on 6 December 2026.
The owner's rule in the sitting `engineering-decisions-k92` asks for the
latest version and the best practices of each language. A helper read each
official source on that day, and each quotation below comes from that read.

- **The version.** A new section names Rust 1.100, the latest stable
  release, and the 2024 edition. The Rust blog announces 1.100.1 at
  <https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/>. The edition guide
  has no edition after 2024. The Cargo manual, at
  <https://doc.rust-lang.org/cargo/commands/cargo-new.html>, says of
  `cargo new`: "Default is 2024." The sitting set the edition to 2024. This
  task moved the line from the rustfmt section to the section "Version", and
  it names `Cargo.toml`. The manual says: "If the edition field is not present
  in Cargo.toml, then the 2015 edition is assumed".
- **The style edition.** A new item sets `style_edition = "2024"` in
  `rustfmt.toml`. rustfmt's `Configurations.md` at tag v1.10.0 says that
  `rustfmt` alone, without a configuration, parses as 2015. It also says: "it
  is recommended to specify the `style_edition` in a `rustfmt.toml`
  configuration file." It marks `style_edition` and its value 2024 as stable.
  The Style Guide still calls the 2024 style "currently nightly-only". The
  task reads that sentence as stale, because Rust 2024 shipped in 1.85. No
  official text says that it is stale.
- **The two import options.** A new item says that `group_imports` and
  `imports_granularity` need a nightly rustfmt. `Configurations.md` marks each
  "Stable: No". It says: "unstable options are only available on a nightly
  toolchain and must be opted into." So a stable `cargo fmt` ignored the two
  defaults. The item keeps them, and it tells the agent to apply them by hand
  on a stable toolchain.
- **Field init shorthand.** The item names its option,
  `use_field_init_shorthand = true`. The option is stable, and its default is
  false.
- **Clippy.** A new section runs Clippy in CI with warnings denied. The first
  rule already named `clippy.toml`, and the folder's README already named
  Clippy. The Clippy book, at
  <https://doc.rust-lang.org/clippy/continuous_integration/index.html>, says:
  "It is recommended to run Clippy on CI with `-Dwarnings`". Its usage page
  says that from Cargo 1.97 the recommended way is the `build.warnings`
  setting. The item names no flag, so either way fits it.
- **The limit of 20 parameters.** The limit stays, and a new sentence sets it
  in `clippy.toml`. Clippy's lint list gives the threshold of
  `too_many_arguments` as "(default: 7 )". With Clippy in CI, a function with
  8 to 20 parameters would fail the run without that setting. No official
  source supports 20. The limit is the owner's choice from the original, so
  this task keeps it. A review can weigh it against the default.
- **`expect` and `unwrap`.** A new item prefers `expect` with a message where
  a panic is justified. The Rust book, at
  <https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html>,
  says: "In production-quality code, most Rustaceans choose expect rather
  than unwrap". The item on production code still avoids all three.
- **Blocking work.** The async item names `tokio::task::spawn_blocking`.
  Tokio's documentation, at <https://docs.rs/tokio/latest/tokio/>, says: "To
  spawn a blocking task, you should use the spawn_blocking function."
- **The description** names Rust 1.100, the 2024 edition and Clippy.

These rules match their current documentation: thiserror for libraries and
anyhow for applications, `Result` and `?`, the place of unit tests and
integration tests, and workspace dependencies. Tokio describes the
back-pressure of a bounded channel, and it warns that an unbounded channel
can exhaust memory. No official sentence says "prefer bounded channels".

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

- **A version claim ages.** Rust 1.100 is the latest stable release on
  6 December 2026. A later release makes the claim false. The HTML comment
  beside the claim names its source and the day of the read.

## Pinned wording

The folder's manifest has no row for this skill. The conformance runner
reads the skill as a general skill. It fails each path in the skill's files
that does not resolve, and each directed load of a skill that the run does
not ship.
