# coding-style-elixir: intended semantics

This record states what the skill `coding-style-elixir` makes an agent do,
what it forbids the agent, and what it leaves the agent free to do. The agent
is any session that writes or refactors Elixir code. A review compares each
cleanup of the skill with this record. A change that would make the record
false is substantive, and the owner decides it.

The record states the rules of the text after the application
`engineering-changes-k93` and its integration `engineering-changes-k158`. That
text comes from the original, the snapshot that the section "Sources" names.
The cleanup of `coding-styles-k89` converted the text by the writing rules, and
then it made the edits that the section "Edits of the cleanup" lists. Those
edits change no rule.

The owner then approved one change for this skill, a new description. The
section "Changes that the owner approved" states it.

The integration `engineering-changes-k158` then made the wording of the first
rule exact. The section "The change of the integration" states it.

## Sources

- **The original text.** The snapshot commit `9d1911bf` on `main` holds it, at
  `packs/engineering/plugins/engineering/craft/coding-style-elixir/SKILL.md`.
  That commit holds the trunk of the EngineeringSkills repository at commit
  `55aff4acbd58c9d27837d3496bb97b08b216b258`, unchanged.
- **Grove.** The skill came from
  `plugins/linkuistics/skills/coding-style-elixir/` in Grove commit
  `d65914d57015d88924edf5dc9d22df467ff82264`. The pack's `README.md` names
  that commit, and it says that the move changed no file of this skill.
- **Upstream.** The skill adapts no upstream prose. The pack's `PROVENANCE.md`
  gives the coding styles no section.
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `coding-styles-k89` converted
  the text by the writing rules, and it cleaned the text up.
- **Dependencies.** The skill loads no other skill and has no other file. It
  names these tools: Elixir and Mix, with `mix format`, Credo, `Dialyzer`
  through Dialyxir, ExUnit, Mox, StreamData and Phoenix.

## Purpose and when the skill applies

The skill gives the default coding style for Elixir code. The description in
the front matter says the same. It lists the main subjects: mix format, Credo,
OTP supervision, error handling with tagged tuples, ExUnit and Phoenix. It
says that the repository's own configuration wins, and it says to use the
skill when writing or refactoring Elixir code.

The original front matter also had a `paths` key, with the globs `**/*.ex` and
`**/*.exs`. Ravel reads no such key, and no delivery passes it to a harness,
so the key had no effect. Question 9 of `review-method-k29` removes it without
a decision.

## What the skill makes the agent do

The first rule decides when every other rule applies.

- **The repository's own configuration wins.** `.formatter.exs`, `.credo.exs`,
  the aliases in `mix.exs` and the checks that CI actually runs are the
  authority wherever they exist. Each other rule is the default on a point
  where the repository has not chosen its own. A choice on one point does not
  remove the defaults on the other points.

The default rules follow, in the order of the skill's sections.

- **Formatting and linting.** `mix format` runs in CI as a gate. Credo runs
  with `--strict`. `Dialyzer`, through Dialyxir, runs on every CI run. Public
  functions get `@spec`.
- **Naming and modules.** Functions and variables use snake_case, and modules
  use PascalCase. Each file holds one module, and its path mirrors the module
  name, such as `MyApp.Foo.Bar` in `lib/my_app/foo/bar.ex`. A predicate
  function ends in `?`. A bang variant, which ends in `!`, raises on failure.
  When failure is recoverable, the agent provides both `parse/1`, which
  returns `{:ok, _} | {:error, _}`, and `parse!/1`, which raises.
- **Error handling.** Expected outcomes use tagged tuples, `{:ok, value}` and
  `{:error, reason}`. `raise` is for programmer errors and unrecoverable
  conditions only. `with` chains calls that return `{:ok, _}`, and the agent
  avoids deeply nested `case`. Domain exceptions use `defexception`, with an
  actionable `:message`.
- **Concurrency and OTP.** Process trees use OTP supervision, with
  `Supervisor` and `DynamicSupervisor`. Ad-hoc work uses
  `Task.Supervisor.start_child/2`. `GenServer` holds state, `Task` does
  short-lived work and `Agent` holds only trivial state. Every
  `GenServer.call/3` has an explicit timeout. Only singleton processes get a
  name, and other processes pass PIDs.
- **Dependencies.** Versions are pinned in `mix.exs`, and `mix.lock` is
  committed. The agent reviews every transitive dependency that a change adds.
- **Web framework.** A web-facing project is assumed to use Phoenix 1.7 or
  later with LiveView. Phoenix Contexts wrap business logic, and controllers
  and LiveViews stay thin.
- **Testing.** The agent writes the test first, as a failing test for a new
  behaviour or a bug fix. ExUnit runs with `async: true` by default. Mox does
  behaviour-based mocking. StreamData does property-based tests of parsing and
  validation logic.

## What the skill forbids

- No bare `spawn`.
- The agent avoids deeply nested `case`.
- The agent avoids runtime monkey-patching in tests.

## What the skill leaves the agent free to do

- A test opts out of `async: true` only when shared mutable state requires
  it.
- Each rule yields to the repository's own configuration.

## Reasons that the skill gives

- Elixir's standard library is small, so dependencies carry much of the
  code's behaviour. That is the reason to review every transitive
  dependency.

## Changes that the owner approved

The owner approved one change on 6 December 2026, in the sitting
`engineering-decisions-k92`. Its running log holds each decision in the
owner's words and the full text of each approved change.

- **A description that says that the repository's own configuration wins.**
  The description now calls the skill the default coding style for Elixir
  code, and it ends with that rule. The original called the rules "coding
  standards". So a model could take the listed tools as mandatory before it
  read the first rule of the body. The sitting dropped the cleanup's phrase
  "for a repository that has not chosen its own". With that phrase, a model
  could skip the whole style in a configured repository.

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
- The `mix format` item said "gate in CI". It now says "Run it in CI so that
  unformatted code fails the run".

The conversion also replaced words that the writing rules reject. "No naked
`spawn`" became "Do not use a bare `spawn`". "Makes deps load-bearing" became
"dependencies carry much of the code's behaviour". "Name only singletons"
became "Name only singleton processes". A marked departure keeps the tool name
`Dialyzer`.

## Open points

**The owner's rule on the latest release.** In the sitting
`engineering-decisions-k92`, the owner set a rule for the six coding styles.
Each style targets the latest stable release of its language and that
language's current best practices. The first rule of each style stays: the
repository's own configuration wins. The task `current-coding-styles-k155`
compares this style with that rule, with an official source for each version
claim.

## Pinned wording

The conformance runner reads only the kind skills in `skills/`, so the
folder's manifest has no row for this skill.
