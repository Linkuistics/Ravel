---
name: coding-style-swift
description: The default coding style for Swift code. It covers swift-format, typed throws, structured concurrency, SwiftPM and swift-testing. The repository's own configuration wins. Use when writing or refactoring Swift code.
harnesses: [any]
---

# Swift Coding Style Guidelines

This skill gives an agent the default coding style for Swift code. Apply it when
you write or refactor Swift code.

**The repository's own configuration wins.** `.swift-format`, `.swiftlint.yml`, `Package.swift`'s tools version and pins, `.editorconfig`, and the checks CI actually runs are the authority wherever they exist. Each rule below is the default on a point where the repository has not chosen its own. A choice on one point does not remove the defaults on the other points.

## Formatting
- **Formatter:** swift-format (Apple's official tool)
- **Linter:** SwiftLint with project `.swiftlint.yml`
- **Language mode:** Swift 6 where supported
- **Line length:** 120 characters
- **Indentation:** 4 spaces

## Error Handling
- Use typed `throws` (Swift 6) for functions that can fail
- Define domain errors as `enum: Error` with descriptive cases and associated values
- Avoid `try!` and `try?` outside tests. Use `do/catch`, and give actionable messages
- Convert error types at module boundaries. Do not leak third-party errors through public APIs
- Use `Result<Success, Failure>` only when integrating with callback-based APIs

## Concurrency
- Use Swift structured concurrency: `async/await`, `Task`, `TaskGroup`
- Use `actor` for shared mutable state. Mark concurrency-safe types `Sendable`
- Avoid GCD (`DispatchQueue`) in new code
- Avoid `Task.detached` unless the task's lifetime is genuinely independent of the caller
- Annotate UI work with `@MainActor`

## Dependencies
- Use Swift Package Manager (SwiftPM)
- Apps: pin to exact versions in `Package.swift`
- Libraries: use semver ranges (`from:`)
- Justify any deviation from existing project pins

## Testing
- **Write the test first.** A new behaviour or a bug fix starts as a failing test. Implement until the test passes.
- Use **swift-testing** (`@Test`, `#expect`) for new code
- XCTest is acceptable in legacy targets. Do not mix frameworks in the same test target
- Tests must be parallelisable. Avoid shared mutable global state
