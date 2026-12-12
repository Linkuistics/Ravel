---
name: applying-rust-coding-conventions
description: The default coding style for Rust code. It covers Rust 1.100 and the 2024 edition, rustfmt settings and Clippy. It also covers error handling with thiserror and anyhow, Tokio for async code, writing tests first and workspace dependencies. The repository's own configuration wins. Use when writing or refactoring Rust code.
harnesses: [any]
---

# Rust Coding Style Guidelines

This skill gives an agent the default coding style for Rust code. Apply it when
you write or refactor Rust code.

**The repository's own configuration wins.** `rustfmt.toml`, `clippy.toml`, the workspace `Cargo.toml`, `.editorconfig`, and the lint flags CI actually runs are the authority wherever they exist. Each rule below is the default on a point where the repository has not chosen its own. A choice on one point does not remove the defaults on the other points.

## Version
- **Rust:** 1.100, the latest stable release <!-- source: https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/, checked 2026-12-06 -->
- **Edition:** 2024, the latest edition. Set `edition = "2024"` in `Cargo.toml` <!-- source: https://doc.rust-lang.org/cargo/commands/cargo-new.html ("Default is 2024"), checked 2026-12-06 -->

## Formatting (rustfmt)
- **Style Edition:** Set `style_edition = "2024"` in `rustfmt.toml`, so that `rustfmt` and `cargo fmt` format alike
- **Import Grouping:** Group imports as StdExternalCrate (the standard library, external crates, then local modules)
- **Import Granularity:** Crate level (merge imports from the same crate)
- **Unstable options:** `group_imports` and `imports_granularity` work only on a nightly rustfmt with `unstable_features = true`. On a stable toolchain, group and merge imports this way by hand
- **Field Init Shorthand:** Always use field init shorthand when a variable name matches the field name (`use_field_init_shorthand = true`)

## Linting (Clippy)
- Run Clippy in CI with warnings denied, so that a lint fails the run

## Function Parameters
- **Maximum arguments:** 20 parameters. Set `too-many-arguments-threshold = 20` in `clippy.toml`, because Clippy warns above 7 by default
- When a function approaches this limit, consider refactoring its parameters into a configuration struct

## Error Handling
- Use `thiserror` (`#[derive(Error)]`) for library error types. Use `anyhow` for application-level handling
- Return `Result` for fallible functions. Avoid `unwrap`, `expect` and `panic!` in production code
- Where a panic is justified, use `expect` with a message that says why the value is always present, not `unwrap`
- Propagate with the `?` operator
- Make error messages descriptive and actionable, carrying enough context to debug

## Async Code
- Use the Tokio runtime
- Prefer bounded channels over unbounded
- Avoid blocking operations in async contexts. Run blocking work through `tokio::task::spawn_blocking`

## Testing
- **Write the test first.** A new behaviour or a bug fix starts as a failing test. Implement until the test passes.
- Put unit tests in a `#[cfg(test)] mod tests` beside the code. Put integration tests under `tests/`

## Dependencies
- Use workspace dependency versions to maintain consistency
- Justify any deviation from workspace versions
- Avoid unnecessary dependencies. Prefer the standard library and existing workspace dependencies when possible
