---
name: coding-style-elixir
description: The default coding style for Elixir code. It covers mix format, Credo, OTP supervision, error handling with tagged tuples, ExUnit and Phoenix. The repository's own configuration wins. Use when writing or refactoring Elixir code.
harnesses: [any]
---

# Elixir Coding Style Guidelines

This skill gives an agent the default coding style for Elixir code. Apply it when
you write or refactor Elixir code.

**The repository's own configuration wins.** `.formatter.exs`, `.credo.exs`, the `mix.exs` aliases, and the checks CI actually runs are the authority wherever they exist. Each rule below is the default on a point where the repository has not chosen its own. A choice on one point does not remove the defaults on the other points.

## Formatting & Linting
- **Formatter:** `mix format`. Run it in CI so that unformatted code fails the run
- **Linter:** Credo with `--strict`
- **Type analysis:** Dialyzer, through Dialyxir, on every CI run. Add `@spec` to public functions <!-- tc: depart spelling because Dialyzer is the name of the tool -->

## Naming & Modules
- Use snake_case for functions and variables. Use PascalCase for modules
- Put one module in each file. The file path mirrors the module name (`MyApp.Foo.Bar` → `lib/my_app/foo/bar.ex`)
- Predicate functions end in `?`. Bang variants, which end in `!`, raise on failure
- Provide both `parse/1` (returns `{:ok, _} | {:error, _}`) and `parse!/1` (raises) when failure is recoverable

## Error Handling
- Use tagged tuples for expected outcomes: `{:ok, value}` / `{:error, reason}`
- Reserve `raise` for programmer errors and unrecoverable conditions
- Use `with` to chain calls that return `{:ok, _}`. Avoid deeply nested `case`
- Define domain exceptions with `defexception`. Include an actionable `:message`

## Concurrency & OTP
- Build process trees with **OTP supervision** (`Supervisor`, `DynamicSupervisor`)
- Do not use a bare `spawn`. Use `Task.Supervisor.start_child/2` for ad-hoc work
- Use `GenServer` for state, `Task` for short-lived work, `Agent` only for trivial state
- Set explicit timeouts on every `GenServer.call/3`
- Name only singleton processes. Pass PIDs for every other process

## Dependencies
- Pin versions in `mix.exs`. Commit `mix.lock`
- Review every transitive dependency that a change adds. Elixir's standard library is small, so dependencies carry much of the code's behaviour

## Web Framework
- When the project is web-facing, assume **Phoenix 1.7+ with LiveView**
- Phoenix Contexts wrap business logic. Controllers and LiveViews stay thin

## Testing
- **Write the test first.** A new behaviour or a bug fix starts as a failing test. Implement until the test passes.
- **ExUnit** with `async: true` by default. Opt out only when shared mutable state requires it
- Use `Mox` for behaviour-based mocking. Avoid runtime monkey-patching
- Property-based tests through **StreamData** for parsing and validation logic
