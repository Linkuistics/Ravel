# applying-elixir-coding-conventions: intended semantics

This record states what the skill `applying-elixir-coding-conventions` makes an agent do,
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

The task `current-coding-styles-k155` then applied the owner's rule on the
latest release. It brought the text up to the latest stable release of Elixir
and the current official guidance of its tools. The section "Changes under
the owner's rule" states each change and its source.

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
- **Official sources.** The section "Changes under the owner's rule" names
  the official source of each version claim and of each changed rule.
- **Dependencies.** The skill loads no other skill and has no other file. It
  names these tools: Elixir and Mix, with `mix format`, Credo, `Dialyzer`
  through Dialyxir, ExUnit, Mox, StreamData and Phoenix.

## Purpose and when the skill applies

The skill gives the default coding style for Elixir code. The description in
the front matter says the same. It lists the main subjects: Elixir 1.20, mix
format, Credo, type checks, OTP supervision, error handling with tagged
tuples, ExUnit and Phoenix 1.8. It says that the repository's own
configuration wins, and it says to use the skill when writing or refactoring
Elixir code.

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

- **The version.** The style targets Elixir 1.20, the latest stable release.
  A web-facing project targets Phoenix 1.8 with LiveView 1.2.
- **Formatting and linting.** CI runs `mix format --check-formatted`, so that
  unformatted code fails the run. Credo runs with `--strict`. CI runs
  `mix compile --warnings-as-errors`, so that a warning of the compiler's
  type checker fails the run. `Dialyzer`, through Dialyxir, runs on every CI
  run. Public functions get `@spec`.
- **Naming and modules.** Functions and variables use snake_case, and modules
  use PascalCase. Each file holds one module, and its path mirrors the module
  name, such as `MyApp.Foo.Bar` in `lib/my_app/foo/bar.ex`. A predicate
  function ends in `?`. A check that is allowed in a guard starts with `is_`
  and has no `?`. A bang variant, which ends in `!`, raises on failure.
  When failure is recoverable, the agent provides both `parse/1`, which
  returns `{:ok, _} | {:error, _}`, and `parse!/1`, which raises.
- **Error handling.** Expected outcomes use tagged tuples, `{:ok, value}` and
  `{:error, reason}`. `raise` is for programmer errors and unrecoverable
  conditions only. `with` chains calls that return `{:ok, _}`, and the agent
  avoids deeply nested `case`. Domain exceptions use `defexception`, with an
  actionable `:message`.
- **Concurrency and OTP.** A process models a runtime property, such as
  state, concurrency or failure, and never organises code. Process trees use
  OTP supervision, with
  `Supervisor` and `DynamicSupervisor`. Ad-hoc work uses
  `Task.Supervisor.start_child/2`. `GenServer` holds state, `Task` does
  short-lived work and `Agent` holds only trivial state. Every
  `GenServer.call/3` has an explicit timeout. Only singleton processes get a
  name, and other processes pass PIDs.
- **Dependencies.** `mix.exs` uses `~>` version requirements, such as
  `"~> 1.4"`. `mix.lock` is committed, and it pins the exact versions. The
  agent reviews every transitive dependency that a change adds.
- **Web framework.** A web-facing project uses Phoenix with LiveView.
  Phoenix Contexts wrap business logic, and controllers and LiveViews stay
  thin. A scope holds the facts of the current request or session that limit
  data access, such as the current user. The application can configure a
  default scope. Then a context function that reads or changes scoped data
  takes the current scope as its first argument, as the Phoenix generators do.
  `mix phx.gen.auth` configures a default scope.
- **Testing.** The agent writes the test first, as a failing test for a new
  behaviour or a bug fix. ExUnit runs with `async: true` by default. Mox does
  behaviour-based mocking. StreamData does property-based tests of parsing and
  validation logic.

## What the skill forbids

- No bare `spawn`.
- No process that only organises code.
- No `?` on a check that starts with `is_`.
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

## Changes under the owner's rule

The task `current-coding-styles-k155` made these changes on 6 December 2026.
The owner's rule in the sitting `engineering-decisions-k92` asks for the
latest version and the best practices of each language. A helper read each
official source on that day, and each quotation below comes from that read.

- **The version.** A new section names Elixir 1.20, the latest stable
  release, and Phoenix 1.8 with LiveView 1.2. The release
  <https://github.com/elixir-lang/elixir/releases/tag/v1.20.0> says: "This
  release requires Erlang/OTP 27+ and is compatible with Erlang/OTP 29."
  GitHub marks v1.20.5 as the latest release. The Phoenix blog announces
  Phoenix 1.8 at <https://www.phoenixframework.org/blog/phoenix-1-8-released>
  and LiveView 1.2 at
  <https://www.phoenixframework.org/blog/phoenix-liveview-1-2-released>.
  Hex lists Phoenix 1.8.17 and LiveView 1.2.15. The original assumed
  "Phoenix 1.7+".
- **The check of formatting.** The item names `mix format --check-formatted`.
  The Mix documentation says that the flag "is useful in pre-commit hooks and
  CI scripts". The help of Elixir 1.20.5 says the same.
<!-- tc: depart long-sentence,present-perfect because the quotation keeps the words of its source -->
- **The compiler's type checks.** A new item runs
  `mix compile --warnings-as-errors` in CI. The announcement of Elixir 1.20,
  at <https://elixir-lang.org/blog/2026/06/03/elixir-v1-20-0-released/>, says:
  "we have completed our first development milestone which is to perform type
  inference and gradually type check every Elixir program". The compiler
  reports its findings as warnings. The help of Elixir 1.20.5 documents the
  flag. Phoenix's project generator, in `installer/templates/phx_single/mix.exs`
  at tag v1.8.1, writes the alias `precommit` into every new project. Its
  first step is `compile --warning-as-errors`. So the framework's own
  generated practice fails on a compiler warning. No official source names CI
  as the place for the check. CI is the style's choice, and it matches the
  style's other checks.
- **Guard checks.** The predicate item gains the exception for `is_`. The
  naming conventions, at <https://elixir.hexdocs.pm/naming-conventions.html>,
  say: "A trailing question mark should not be used in combination with the
  is_ prefix."
<!-- tc: depart spelling because the quotation keeps the spelling of its source -->
- **Processes.** A new item limits a process to a runtime property. The
  `GenServer` documentation, at <https://elixir.hexdocs.pm/GenServer.html>,
  says: "Use processes only to model runtime properties, such as mutable
  state, concurrency and failures, never for code organization."
- **Version requirements.** "Pin versions in `mix.exs`" became `~>`
  requirements. The library guidelines say: "When in doubt, use a dependency
  in the format of "~> x.y"." They warn that an exact requirement stops users
  from receiving bug-fix releases. Hex's usage page, at
  <https://hex.pm/docs/usage>, says: "always commit mix.lock to version
  control". The lock file keeps the build reproducible.
- **Scopes.** A new item passes the current scope to a context function. The
  announcement of Phoenix 1.8 says that the generators "thread the current
  scope through all the context functions like list_posts(scope)". The guide
  at <https://phoenix.hexdocs.pm/scopes.html> says: "Your database CRUD
  operations must be properly scoped to the current user/team/organization."
  The guide also says: "If a default scope is defined in your application's
  config, the generators will build scoped resources by default." So the
  item applies when the application configures a default scope, and to
  functions that reach scoped data. The review `current-coding-styles-k159`
  found that the first text bound every context function and left the scope
  unexplained. `current-coding-styles-k160` added the condition and the
  explanation.
- **The description** names Elixir 1.20, type checks and Phoenix 1.8.

These rules stay, and no official source settles them:

- **`Dialyzer` and `@spec`.** The documentation of typespecs, at
  <https://elixir.hexdocs.pm/typespecs.html>, says: "Typespecs may be phased
  out as the set-theoretic type effort moves forward." It also says that
  `Dialyzer` uses them. No official source tells a project to stop `Dialyzer`.
  Dialyxir 1.4.9 of November 2026 is maintained.
- **An explicit timeout on every `GenServer.call/3`.** The documentation
  states the default of 5000 milliseconds, and it gives no rule.
- **Names for singleton processes only**, and `Agent` for trivial state only.
- **Bare `spawn`.** The `Task` documentation encourages supervised tasks. It
  does not forbid an unsupervised process.
- **`async: true` by default.** `ExUnit.Case` says that the option "should be
  enabled only if tests do not change any global state", and that its default
  is false. The style's opt-out for shared mutable state matches that
  condition.

Credo 1.7.19, Mox 1.3.2 and StreamData 1.4.0 are maintained. StreamData is
still a separate package.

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

- **A version claim ages.** Elixir 1.20 is the latest stable release on
  6 December 2026. A later release makes the claim false. The HTML comment
  beside the claim names its source and the day of the read.

## Pinned wording

The folder's manifest has no row for this skill. The conformance runner
reads the skill as a general skill. It fails each path in the skill's files
that does not resolve, and each directed load of a skill that the run does
not ship.
