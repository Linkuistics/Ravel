---
name: applying-swift-coding-conventions
description: The default coding style for Swift code. It covers Swift 6.4, swift-format, error handling with throws, structured concurrency, SwiftPM and Swift Testing. The repository's own configuration wins. Use when writing or refactoring Swift code.
harnesses: [any]
---

# Swift Coding Style Guidelines

This skill gives an agent the default coding style for Swift code. Apply it when
you write or refactor Swift code.

**The repository's own configuration wins.** `.swift-format`, `.swiftlint.yml`, `Package.swift`'s tools version and pins, `.editorconfig`, and the checks CI actually runs are the authority wherever they exist. Each rule below is the default on a point where the repository has not chosen its own. A choice on one point does not remove the defaults on the other points.

## Version
- **Swift:** 6.4, the latest stable release <!-- source: https://www.swift.org/blog/swift-6.4-released/ and https://www.swift.org/install/macos/ (6.4.3), checked 2026-12-06 -->
- **Language mode:** Swift 6, the newest language mode

## Formatting
- **Formatter:** swift-format, which the Swift toolchain includes (`swift format`)
- **Linter:** SwiftLint with project `.swiftlint.yml`
- **Line length:** 120 characters
- **Indentation:** 4 spaces
- Set the line length and the indentation in `.swift-format`, because swift-format defaults to 100 characters and 2 spaces

## Error Handling
- Use untyped `throws` by default
- Use typed `throws` only in three cases:
  - An error that stays inside one module, and that callers always handle
  - Generic code that throws no error of its own, and only passes through the errors of the components that its callers supply
  - Code for a constrained environment, such as Embedded Swift or code that cannot allocate memory. The code has no dependencies, and it throws only its own errors
- Define domain errors as `enum: Error` with descriptive cases and associated values
- Avoid `try!` and `try?` outside tests. Use `do/catch`, and give actionable messages
- Convert error types at module boundaries. Do not leak third-party errors through public APIs
- Use `Result<Success, Failure>` only when integrating with callback-based APIs

## Concurrency
- Use Swift structured concurrency: `async/await`, `Task`, `TaskGroup`
- Use `actor` for shared mutable state. Mark concurrency-safe types `Sendable`
- Avoid GCD (`DispatchQueue`) in new code
- Avoid `Task.detached` unless the task's lifetime is genuinely independent of the caller
- Annotate UI work with `@MainActor`. An app or executable target can make `MainActor` its default isolation instead. A library keeps the default, `nonisolated`

## Dependencies
- Use Swift Package Manager (SwiftPM)
- Declare dependencies with semver ranges (`from:`). Do not use exact version requirements
- Apps: commit `Package.resolved`, which pins the resolved versions
- Justify any deviation from existing project pins

## Testing
- **Write the test first.** A new behaviour or a bug fix starts as a failing test. Implement until the test passes.
- Use **Swift Testing** (`@Test`, `#expect`) for new unit tests
- Use XCTest for UI automation tests and performance tests. Swift Testing has no API for them
- XCTest is acceptable in existing tests. XCTest and Swift Testing can share a target
- Tests must be parallelisable. Avoid shared mutable global state
