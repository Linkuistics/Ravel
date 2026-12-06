---
name: coding-style-bash
description: The default coding style for Bash scripts. It covers strict mode, ShellCheck and shfmt, quoting, functions with local variables, and bats-core tests. The repository's own configuration wins. Use when writing or refactoring Bash scripts.
harnesses: [any]
---

# Bash Coding Style Guidelines

This skill gives an agent the default coding style for Bash scripts. Apply it when
you write or refactor a Bash script.

**The repository's own configuration wins.** `.shellcheckrc`, `.editorconfig`, an `shfmt` invocation in CI or a `Makefile`, and the existing scripts' own shebang and strict-mode conventions are the authority wherever they exist. Each rule below is the default on a point where the repository has not chosen its own. A choice on one point does not remove the defaults on the other points.

## Header
- **Shebang:** `#!/usr/bin/env bash` — the style assumes bash 4 or later. Do not target POSIX sh
- **Strict mode:** every script starts with `set -euo pipefail` and `IFS=$'\n\t'`

## Formatting & Linting
- **Linter:** shellcheck. Run it in CI so that a finding fails the run, and treat warnings as errors
- **Formatter:** shfmt with `-i 2 -ci` (2-space indent, indent case branches)

## Style
- Always quote variable expansions: `"$var"`, `"$@"`, `"${array[@]}"`
- Use `[[ ... ]]` over `[ ... ]`. Use `(( ... ))` for arithmetic
- Use `$(...)` over backticks for command substitution
- Prefer `mapfile -t` over `read` loops to read command output into an array
- Lowercase variable names except for exported environment variables

## Functions
- Declare every variable inside a function with `local`
- Communicate through exit codes: 0 for success, non-zero for failure. Do not echo a status and parse it
- Pass data through stdin and arguments, not through global variables
- Name functions verb-first: `fetch_repo`, not `repo`

## Error Handling
- Trap errors: `trap 'echo "Error on line $LINENO" >&2' ERR`
- When `set -e` is locally suppressed, check return codes explicitly
- Write user-facing errors to stderr (`>&2`) and exit with a non-zero code

## Testing
- **Write the test first.** A new behaviour or a bug fix starts as a failing test. Implement until the test passes.
- Use **bats-core** for any script with non-trivial logic
- Trivial one-liners do not need tests

## When to Stop Using Bash
- If a script exceeds about 100 lines, or needs structured data such as JSON or multi-dimensional state, rewrite it in Python or Rust
