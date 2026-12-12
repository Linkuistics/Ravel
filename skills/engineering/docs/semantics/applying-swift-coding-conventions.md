# applying-swift-coding-conventions: intended semantics

This record states what the skill `applying-swift-coding-conventions` makes an agent do, what
it forbids the agent, and what it leaves the agent free to do. The agent is
any session that writes or refactors Swift code. A review compares each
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
latest release. It brought the text up to the latest stable release of Swift
and the current official guidance of its tools. The section "Changes under
the owner's rule" states each change and its source.

## Sources

- **The original text.** The snapshot commit `9d1911bf` on `main` holds it, at
  `packs/engineering/plugins/engineering/craft/coding-style-swift/SKILL.md`.
  That commit holds the trunk of the EngineeringSkills repository at commit
  `55aff4acbd58c9d27837d3496bb97b08b216b258`, unchanged.
- **Grove.** The skill came from
  `plugins/linkuistics/skills/coding-style-swift/` in Grove commit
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
  names these tools: Swift and SwiftPM, with swift-format, SwiftLint,
  Swift Testing and XCTest.

## Purpose and when the skill applies

The skill gives the default coding style for Swift code. The description in
the front matter says the same. It lists the main subjects: Swift 6.4,
swift-format, error handling with throws, structured concurrency, SwiftPM and
Swift Testing. It says that
the repository's own configuration wins, and it says to use the skill when
writing or refactoring Swift code.

The original front matter also had a `paths` key, with the glob `**/*.swift`.
Ravel reads no such key, and no delivery passes it to a harness, so the key
had no effect. Question 9 of `review-method-k29` removes it without a
decision.

## What the skill makes the agent do

The first rule decides when every other rule applies.

- **The repository's own configuration wins.** `.swift-format`,
  `.swiftlint.yml`, the tools version and pins of `Package.swift`,
  `.editorconfig` and the checks that CI actually runs are the authority
  wherever they exist. Each other rule is the default on a point where the
  repository has not chosen its own. A choice on one point does not remove the
  defaults on the other points.

The default rules follow, in the order of the skill's sections.

- **The version.** The style targets Swift 6.4, the latest stable release,
  and the Swift 6 language mode, the newest language mode.
- **Formatting.** swift-format formats, and the Swift toolchain includes it
  as `swift format`. SwiftLint lints with the project's `.swiftlint.yml`. The
  line length is 120 characters, and the indent is 4 spaces. `.swift-format`
  sets both, because swift-format defaults to 100 characters and 2 spaces.
- **Error handling.** A function that can fail uses untyped `throws` by
  default. Typed `throws` is for three cases only. The first is an error that
  stays inside one module and that callers always handle. The second is
  generic code that throws no error of its own, and only passes through the
  errors of the components that its callers supply. The third is code for a
  constrained environment, such as Embedded Swift or code that cannot
  allocate memory. That code has no dependencies, and it throws only its own
  errors. Domain errors are an `enum: Error`
  with descriptive cases and associated values. Outside tests, code uses
  `do/catch` with actionable messages. Error types convert at module
  boundaries. `Result<Success, Failure>` is only for integration with
  callback-based APIs.
- **Concurrency.** Code uses structured concurrency: `async/await`, `Task` and
  `TaskGroup`. Shared mutable state lives in an `actor`. Concurrency-safe
  types are marked `Sendable`. UI work is annotated `@MainActor`. An app or
  executable target can make `MainActor` its default isolation instead, and a
  library keeps the default, `nonisolated`.
- **Dependencies.** Dependencies use SwiftPM. Every package declares its
  dependencies with semver ranges, with `from:`. An app commits
  `Package.resolved`, which pins the resolved versions. A
  deviation from the existing project pins needs a justification.
- **Testing.** The agent writes the test first, as a failing test for a new
  behaviour or a bug fix. New unit tests use Swift Testing, with `@Test` and
  `#expect`. UI automation tests and performance tests use XCTest, because
  Swift Testing has no API for them. Tests must be parallelisable: safe to run in parallel. The rule
  does not require that every test run executes in parallel.

## What the skill forbids

- The agent avoids `try!` and `try?` outside tests.
- Third-party errors do not leak through public APIs.
- New code avoids GCD (`DispatchQueue`).
- The agent avoids `Task.detached`, unless the task's lifetime is genuinely
  independent of the caller.
- No exact version requirement in `Package.swift`.
- Tests avoid shared mutable global state.

## What the skill leaves the agent free to do

- XCTest is acceptable in existing tests, and it can share a target with
  Swift Testing.
- An app or executable target can make `MainActor` its default isolation.
- A justified deviation from the project pins is allowed.
- Each rule yields to the repository's own configuration.

## Reasons that the skill gives

- `.swift-format` sets the line length and the indentation, because
  swift-format defaults to 100 characters and 2 spaces.
- `Package.resolved` pins the resolved versions of an app.
- The skill gives no reason for the other rules.

## Changes that the owner approved

The owner approved one change on 6 December 2026, in the sitting
`engineering-decisions-k92`. Its running log holds each decision in the
owner's words and the full text of each approved change.

- **A description that says that the repository's own configuration wins.**
  The description now calls the skill the default coding style for Swift code,
  and it ends with that rule. The original called the rules "coding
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

- **The version.** A new section names Swift 6.4, the latest stable release,
  and the Swift 6 language mode. The announcement is
  <https://www.swift.org/blog/swift-6.4-released/>, and
  <https://www.swift.org/install/macos/> offers 6.4.3. The compiler's
  `LanguageModes.def` at tag `swift-6.4.3-RELEASE` makes 6 the last language
  mode. The original said "Swift 6 where supported".
- **swift-format.** "Apple's official tool" became "which the Swift toolchain
  includes". The project's README, at
  <https://github.com/swiftlang/swift-format>, says: "Swift 6 (included with
  Xcode 16) and above include swift-format in the toolchain." The repository
  belongs to the Swift project's `swiftlang` organisation.
- **The line length and the indentation.** The values stay, and a new item
  sets them in `.swift-format`. swift-format's `Configuration.md` gives the
  defaults `100` and `{ "spaces": 2 }`. Without the file, swift-format would
  undo the style's own values. SwiftLint's default warning for line length is
  120, so it agrees with the style.
- **Typed `throws`.** "Use typed `throws` (Swift 6) for functions that can
  fail" became untyped `throws` by default, with typed `throws` for three
  cases. Proposal SE-0413, at
  <https://github.com/swiftlang/swift-evolution/blob/main/proposals/0413-typed-throws.md>,
  says: "the existing (untyped) `throws` remains the better default
  error-handling mechanism for most Swift code." It names the three cases
  that the item lists. Its second case is "generic code that never produces
  its own errors, but only passes through errors that come from user
  components." Its third case is dependency-free code for a constrained
  environment that "will only ever produce its own errors." The review
  `current-coding-styles-k159` found that the first text dropped these
  limits. `current-coding-styles-k160` restored them.
- **Default isolation.** The item on `@MainActor` adds a default isolation of
  `MainActor` for an app or executable target. Proposal SE-0466, at
  <https://github.com/swiftlang/swift-evolution/blob/main/proposals/0466-control-default-actor-isolation.md>,
  says that `MainActor` "is the wrong default for many kinds of modules,
  including libraries". The announcement of Swift 6.2, at
  <https://www.swift.org/blog/swift-6.2-released/>, calls the option "ideal
  for scripts, UI code, and other executable targets".
- **Version requirements.** "Apps: pin to exact versions in `Package.swift`"
  became semver ranges for every package, with `Package.resolved` committed
  in an app. SwiftPM's `PackageDependency.swift` at tag
  `swift-6.4.3-RELEASE` says: "Specifying exact version requirements are not
  recommended". SwiftPM's documentation, in `ResolvingPackageVersions.md`,
  says that an app can "keep a `Package.resolved` file in source control".
- **Swift Testing.** The name "swift-testing" became "Swift Testing", the
  name that the project uses at <https://github.com/swiftlang/swift-testing>.
  "Do not mix frameworks in the same test target" is gone. The project's
  migration guide says: "A single source file can contain tests written with
  XCTest as well as other tests written with the testing library." The
  announcement of Swift 6.4 says that XCTest's assertions and `#expect` now
  work in each other's tests. The XCTest overview, at
  <https://developer.apple.com/documentation/xctest/>, tells a project to
  keep XCTest for UI tests and performance tests. Swift Testing has no API
  for UI automation or for performance metrics. So the style names XCTest
  for those tests. The review `current-coding-styles-k159` found that the
  first text left no framework for a new test of either kind.
- **The description** names Swift 6.4, error handling with throws and Swift
  Testing.

These rules stay, and no official source settles them:

- **No GCD in new code.** The task found no official source that advises
  against `DispatchQueue`.
- **SwiftLint beside swift-format.** SwiftLint 0.65.1 of August 2026 is
  maintained. No official source compares the two.
- **`Result` only for callback-based APIs, and no `try!` or `try?` outside
  tests.**

The item on `Task.detached` matches the documentation of the standard
library.

> Don't use a detached unstructured task if it's possible to model
> the operation using structured concurrency features like child tasks.

## Edits of the cleanup

The cleanup made these edits after the conversion. Each keeps the rule that
it touches.

- An opening paragraph says what the skill gives and when the agent applies
  it. It restates the description.
- The `paths` key is gone, as the section on the purpose says.
- "What follows is the default for a repo that has not decided" became "The
  rules below are the default for a repository that has not chosen its own".

The conversion also replaced words that the writing rules reject.
"Parallelizable" became "parallelisable". "Provide actionable messages" became
"give actionable messages".

## Open points

- **A version claim ages.** Swift 6.4 is the latest stable release on
  6 December 2026. A later release makes the claim false. The HTML comment
  beside the claim names its source and the day of the read.

## Pinned wording

The folder's manifest has no row for this skill. The conformance runner
reads the skill as a general skill. It fails each path in the skill's files
that does not resolve, and each directed load of a skill that the run does
not ship.
