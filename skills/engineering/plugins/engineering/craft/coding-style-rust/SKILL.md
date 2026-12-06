---
name: coding-style-rust
description: The default coding style for Rust code. It covers rustfmt settings, error handling with thiserror and anyhow, Tokio for async code, writing tests first and workspace dependencies. The repository's own configuration wins. Use when writing or refactoring Rust code.
harnesses: [any]
---

# Rust Coding Style Guidelines

This skill gives an agent the default coding style for Rust code. Apply it when
you write or refactor Rust code.

**The repository's own configuration wins.** `rustfmt.toml`, `clippy.toml`, the workspace `Cargo.toml`, `.editorconfig`, and the lint flags CI actually runs are the authority wherever they exist. Each rule below is the default on a point where the repository has not chosen its own. A choice on one point does not remove the defaults on the other points.

## Formatting (rustfmt)
- **Edition:** 2024
- **Import Grouping:** Group imports as StdExternalCrate (the standard library, external crates, then local modules)
- **Import Granularity:** Crate level (merge imports from the same crate)
- **Field Init Shorthand:** Always use field init shorthand when a variable name matches the field name

## Function Parameters
- **Maximum arguments:** 20 parameters
- When a function approaches this limit, consider refactoring its parameters into a configuration struct

## Error Handling
- Use `thiserror` (`#[derive(Error)]`) for library error types. Use `anyhow` for application-level handling
- Return `Result` for fallible functions. Avoid `unwrap`, `expect` and `panic!` in production code
- Propagate with the `?` operator
- Make error messages descriptive and actionable, carrying enough context to debug

## Async Code
- Use the Tokio runtime
- Prefer bounded channels over unbounded
- Avoid blocking operations in async contexts

## Testing
- **Write the test first.** A new behaviour or a bug fix starts as a failing test. Implement until the test passes.
- Put unit tests in a `#[cfg(test)] mod tests` beside the code. Put integration tests under `tests/`

## Dependencies
- Use workspace dependency versions to maintain consistency
- Justify any deviation from workspace versions
- Avoid unnecessary dependencies. Prefer the standard library and existing workspace dependencies when possible
