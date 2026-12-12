---
name: applying-bash-coding-conventions
description: The default coding style for Bash scripts. It covers Bash 5.3, strict mode, ShellCheck and shfmt, quoting, functions with local variables, and bats-core tests. The repository's own configuration wins. Use when writing or refactoring Bash scripts.
harnesses: [any]
---

# Bash Coding Style Guidelines

This skill gives an agent the default coding style for Bash scripts. Apply it when
you write or refactor a Bash script.

**The repository's own configuration wins.** `.shellcheckrc`, `.editorconfig`, an `shfmt` invocation in CI or a `Makefile`, and the existing scripts' own shebang and strict-mode conventions are the authority wherever they exist. Each rule below is the default on a point where the repository has not chosen its own. A choice on one point does not remove the defaults on the other points.

## Version
- **Bash:** 5.3, the latest stable release <!-- source: https://ftp.gnu.org/gnu/bash/ (bash-5.3, 2025-07-30), checked 2026-12-06 -->

## Header
- **Shebang:** `#!/usr/bin/env bash`. macOS still ships Bash 3.2 as `/bin/bash`, so `env` finds the newer Bash on `PATH`. Do not target POSIX sh
- **Strict mode:** every script starts with `set -Eeuo pipefail`, `shopt -s inherit_errexit` and `IFS=$'\n\t'`. `-E` makes functions and subshells inherit the ERR trap. `inherit_errexit` makes command substitutions inherit `set -e`

## Formatting & Linting
- **Linter:** ShellCheck. Run it in CI with its default severity, so that any finding fails the run
- **Formatter:** shfmt with a 2-space indent and indented case branches. Put these settings in `.editorconfig` (`indent_size = 2`, `case_indent = true`), or pass `-i 2 -ci`. A parser or printer flag, such as `-i` or `-ci`, makes shfmt ignore `.editorconfig`. When `.editorconfig` holds shfmt settings, pass no parser or printer flag. `-d`, `-l` and `-w` are not parser or printer flags, so they keep `.editorconfig`

## Style
- Always quote variable expansions: `"$var"`, `"$@"`, `"${array[@]}"`
- Use `[[ ... ]]` over `[ ... ]`. Use `(( ... ))` for arithmetic
- Under `set -e`, do not use a bare `(( ... ))` that can evaluate to 0, such as `(( i++ ))`. Its exit code is then 1, and the script stops
- Use `$(...)` over backticks for command substitution
- Prefer `mapfile -t` over `read` loops to read command output into an array
- Lowercase variable names except for exported environment variables

## Functions
- Declare every variable inside a function with `local`
- Declare a local variable on one line, and assign a command substitution to it on the next. `local x=$(cmd)` hides the exit code of `cmd`
- Communicate through exit codes: 0 for success, non-zero for failure. Do not echo a status and parse it
- Pass data through stdin and arguments, not through global variables
- Name functions verb-first: `fetch_repo`, not `repo`

## Error Handling
- Trap errors: `trap 'echo "Error on line $LINENO" >&2' ERR`
- `set -e` does not act in an `if` or `while` test, in a `&&` or `||` list before its last command, or after `!`. Check return codes explicitly there
- Write user-facing errors to stderr (`>&2`) and exit with a non-zero code

## Testing
- **Write the test first.** A new behaviour or a bug fix starts as a failing test. Implement until the test passes.
- Use **bats-core** for any script with non-trivial logic
- Trivial one-liners do not need tests

## When to Stop Using Bash
- If a script exceeds about 100 lines, or needs structured data such as JSON or multi-dimensional state, rewrite it in Python or Rust
