# current-coding-styles-k155

## Goal

Bring the six coding styles up to the latest stable release and the current
best practices of each language. The owner set that rule in the engineering
sitting.

## Context

- The owner's rule, in the running log of `engineering-decisions-k92`: "Our
  rules should use latest version and best practices for each language".
- The six styles in `skills/engineering/plugins/engineering/craft/`, after
  `engineering-changes-k93` applies the sitting's decisions. Their records of
  intended semantics are in `skills/engineering/docs/semantics/`.
- The rule of `grove-impl` on a decision that depends on a version: read the
  official source for that version, and cite it.

## Done when

- Each version claim of each style names the latest stable release, with an
  official source. Where a claim names another release, the record states
  why. The known claims include "bash 4 or later", "Phoenix 1.7+", "Swift 6",
  `asyncio.TaskGroup` "(3.11+)", the Rust edition and the Python item on
  `from __future__ import annotations`.
- Each tool and practice that a style names matches the current official
  guidance of its language. Where one stays against that guidance, the record
  states why.
- Each style keeps its first rule: the repository's own configuration wins.
- Each description names what its body covers.
- Each record of intended semantics describes the new text, and the folder's
  checks pass.
- As the last act of the work, the task cuts a `review-impl` of its changes
  with `leaf-insert` on the next sibling entry.

## Notes

- The owner has not seen the new texts, so a review reads them.
- `coding-style-python` is screened, so this task and its review land before
  `screen-run`.

## Decisions (running log)

**Six helpers read the official sources.** This is the session's method. On
6 December 2026, one helper for each language read the official pages for
each version claim and each named tool. Each quoted its sources with their
URLs. The records of the six styles list the sources that each change uses.

**Each style names its target release in one place.** This is the session's
judgement. Each style gains a section "Version" with one line. The line names
the latest stable release and carries an HTML comment with its source. Each
description names that release too. A claim on the release that brought a
feature, such as "since Python 3.14", stays where the feature needs it, and
the record says why.

**Only a conflict with the official guidance changes a rule.** This is the
session's judgement. A rule changes when the official source of its language
or tool contradicts it, or when a version claim is out of date. A rule also
changes when the rule cannot work as written, such as an ERR trap that does
not reach functions. A house choice that no official source settles stays,
and the record states that no official source settles it. The task adds no
new tool.

**The screen's Python criteria hold the Python defaults.** This is the
session's judgement. The frozen screen checks Ruff with a line length of 100,
pyright in strict mode and a `uv.lock` file. The style keeps those three
defaults. ty reached its first stable release on 1 December 2026, five days
before this task, so the style does not name it yet.

**Rules that the official guidance reverses change.** This is the session's
judgement under the owner's rule. Swift's typed `throws` becomes the
exception, as proposal SE-0413 directs. Swift and Elixir stop exact version
pins, as SwiftPM and Hex direct. Swift Testing may share a target with
XCTest.

Python allows `except Exception:` in the two cases of PEP 8. Each
record names the source and the old text.

**Rules that cannot work as written gain the missing part.** This is the
session's judgement. Bash gains `set -E`, so that its ERR trap reaches
functions. Rust marks its two import options as nightly-only, and it sets
its limit of 20 arguments in `clippy.toml`. Swift sets its line length and
indentation in `.swift-format`. Bash puts the shfmt settings where
`.editorconfig` can win.

**Rust runs Clippy, and its limit of 20 arguments stays.** This is the
session's judgement. The first rule already named `clippy.toml`, and the
folder's README already named Clippy, so Clippy is not a new tool. No
official source supports 20, and Clippy's default is 7. No repository of
the owner sets 20: `herdr` sets 11. The limit is the owner's choice from the
original, so the record leaves it for the review to weigh.

**Elixir adds the compiler's type checks and keeps Dialyzer.** This is the
session's judgement. Elixir 1.20 type checks every program and reports by
warnings. No official source retires Dialyzer, so the style runs both.

**TypeScript targets 7 and keeps 6.0 for tools.** This is the session's
judgement. TypeScript 7 ships no compiler API, and typescript-eslint supports
TypeScript below 6.1 only.

**The checks pass.** This is the session's measurement. The writing checker
finds no hard finding in the six styles or the six records. `task check` of
the engineering folder passes, and so does `task check:pack-form` at the
root. The folder's manifest pins no wording of the styles, so no row
changes. The README's tables still match the descriptions and the tools.
