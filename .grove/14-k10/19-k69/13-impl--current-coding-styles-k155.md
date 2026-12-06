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
