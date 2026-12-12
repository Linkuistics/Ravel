# applying-bash-coding-conventions: intended semantics

This record states what the skill `applying-bash-coding-conventions` makes an agent do, what
it forbids the agent, and what it leaves the agent free to do. The agent is
any session that writes or refactors a Bash script. A review compares each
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
latest release. It brought the text up to the latest stable release of Bash
and the current official guidance of its tools. The section "Changes under
the owner's rule" states each change and its source.

## Sources

- **The original text.** The snapshot commit `9d1911bf` on `main` holds it,
  at `packs/engineering/plugins/engineering/craft/coding-style-bash/SKILL.md`.
  That commit holds the trunk of the EngineeringSkills repository at commit
  `55aff4acbd58c9d27837d3496bb97b08b216b258`, unchanged.
- **Grove.** The skill came from `plugins/linkuistics/skills/coding-style-bash/`
  in Grove commit `d65914d57015d88924edf5dc9d22df467ff82264`. The pack's
  `README.md` names that commit, and it says that the move changed no file of
  this skill.
- **Upstream.** The skill adapts no upstream prose. The pack's
  `PROVENANCE.md` gives the coding styles no section.
- **Changes before the application.** The move from `packs/` to `skills/`
  renamed the file, and it changed no byte. Then `coding-styles-k89` converted
  the text by the writing rules, and it cleaned the text up.
- **Official sources.** The section "Changes under the owner's rule" names
  the official source of each version claim and of each changed rule.
- **Dependencies.** The skill loads no other skill and has no other file. It
  names these tools: Bash, ShellCheck, shfmt and bats-core.

## Purpose and when the skill applies

The skill gives the default coding style for a Bash script. The description in
the front matter says the same. It lists the main subjects: Bash 5.3, strict mode,
ShellCheck and shfmt, quoting, functions with local variables, and bats-core
tests. It says that the repository's own configuration wins, and it says to
use the skill when writing or refactoring a Bash script.

The original front matter also had a `paths` key, with the globs `**/*.sh` and
`**/*.bash`. Ravel reads no such key, and no delivery passes it to a harness,
so the key had no effect. Question 9 of `review-method-k29` removes it without
a decision.

## What the skill makes the agent do

The first rule decides when every other rule applies.

- **The repository's own configuration wins.** `.shellcheckrc`,
  `.editorconfig`, an `shfmt` invocation in CI or a `Makefile`, and the shebang
  and strict-mode conventions of the existing scripts are the authority
  wherever they exist. Each other rule is the default on a point where the
  repository has not chosen its own. A choice on one point does not remove the
  defaults on the other points.

The default rules follow, in the order of the skill's sections.

- **The version.** The style targets Bash 5.3, the latest stable release.
- **The header.** The shebang is `#!/usr/bin/env bash`, so that `env` finds
  the Bash on `PATH` and not the Bash 3.2 of macOS. Every script starts with
  `set -Eeuo pipefail`, `shopt -s inherit_errexit` and `IFS=$'\n\t'`. `-E`
  makes functions and subshells inherit the ERR trap, and `inherit_errexit`
  makes command substitutions inherit `set -e`.
- **Formatting and linting.** ShellCheck runs in CI with its default
  severity, so that any finding fails the run. shfmt formats with an indent of
  two spaces and indented case branches. The settings go in `.editorconfig`,
  or the agent passes `-i 2 -ci`. Where `.editorconfig` holds shfmt settings,
  the agent passes no parser or printer flag, such as `-i` or `-ci`, because
  such a flag makes shfmt ignore `.editorconfig`. The flags `-d`, `-l` and
  `-w` are not parser or printer flags, so they keep `.editorconfig`.
- **Style.** The agent quotes every variable expansion, such as `"$var"`,
  `"$@"` and `"${array[@]}"`. It prefers `[[ ... ]]` to `[ ... ]`, and it uses
  `(( ... ))` for arithmetic. Under `set -e`, it writes no bare `(( ... ))`
  that can evaluate to 0, such as `(( i++ ))`, because its exit code is then
  1 and the script stops. It prefers `$(...)` to backticks. It prefers
  `mapfile -t` to `read` loops for reading command output. Variable names are
  lower case, except for exported environment variables.
- **Functions.** The agent declares every variable inside a function with
  `local`. It declares a local variable on one line and assigns a command
  substitution to it on the next, because `local x=$(cmd)` hides the exit
  code of `cmd`. A function reports its status by its exit code: 0 for success,
  non-zero for failure. Data passes through stdin and arguments. A function
  name starts with a verb, such as `fetch_repo`.
- **Error handling.** An `ERR` trap prints the line number to stderr.
  `set -e` does not act in an `if` or `while` test, in a `&&` or `||` list
  before its last command, or after `!`. The agent checks return codes
  explicitly there.
  Errors for the user go to stderr, and the script exits with a non-zero
  code.
- **Testing.** The agent writes the test first. A new behaviour or a bug fix
  starts as a failing test, and the agent implements until it passes. Any
  script with non-trivial logic gets bats-core tests.
- **When to stop using Bash.** A script that exceeds about 100 lines, or that
  needs structured data such as JSON or multi-dimensional state, is
  rewritten in Python or Rust.

## What the skill forbids

- The agent does not target POSIX sh.
- A function does not echo a status for its caller to parse.
- A function does not pass data through global variables.
- Under `set -e`, no bare `(( ... ))` can evaluate to 0.
- No `local` declaration assigns a command substitution on the same line.
- No shfmt parser or printer flag where `.editorconfig` holds shfmt settings.

## What the skill leaves the agent free to do

- Trivial one-liners need no tests.
- For a script that outgrows Bash, the agent chooses between Python and Rust.
- Each rule yields to the repository's own configuration.

## Reasons that the skill gives

- macOS ships Bash 3.2 as `/bin/bash`, so `env` finds the newer Bash on
  `PATH`.
- `-E` makes functions and subshells inherit the ERR trap.
  `inherit_errexit` makes command substitutions inherit `set -e`.
- A parser or printer flag makes shfmt ignore `.editorconfig`.
- A bare `(( ... ))` that evaluates to 0 has the exit code 1, and the script
  stops.
- `local x=$(cmd)` hides the exit code of `cmd`.
- The skill gives no reason for the other rules.

## Changes that the owner approved

The owner approved one change on 6 December 2026, in the sitting
`engineering-decisions-k92`. Its running log holds each decision in the
owner's words and the full text of each approved change.

- **A description that says that the repository's own configuration wins.**
  The description now calls the skill the default coding style for Bash
  scripts, and it ends with that rule. The original called the rules "coding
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

- **The version.** A new section names Bash 5.3, the latest stable release.
  The GNU listing at <https://ftp.gnu.org/gnu/bash/> holds
  `bash-5.3.tar.gz` of 30 July 2025, and patches up to `bash53-020`. The
  manual at <https://www.gnu.org/software/bash/manual/bash.html> describes
  "version 5.3". The original said that the style assumes bash 4 or later.
- **The shebang.** The item now gives the reason for `env`: macOS ships Bash
  3.2 as `/bin/bash`. Apple's source of its Bash, at
  <https://github.com/apple-oss-distributions/bash>, sets the version "3.2",
  and macOS 27.2 on the owner's machine reports 3.2.57. No Apple document
  states the version.
- **Strict mode.** `set -euo pipefail` became `set -Eeuo pipefail`, and
  `shopt -s inherit_errexit` joined it. The manual says of `-E`: "The ERR
  trap is normally not inherited in such cases." So the style's ERR trap did
  not act inside a function. The manual says of `inherit_errexit`: "command
  substitution inherits the value of the errexit option".
- **ShellCheck.** "Treat warnings as errors" became "with its default
  severity, so that any finding fails the run". ShellCheck has no switch that
  turns warnings into errors. Its manual, at
  <https://github.com/koalaman/shellcheck/blob/master/shellcheck.1.md>, says
  that the exit code is 1 when a scan finds issues, and that the default
  severity is "style", the lowest.
- **shfmt.** The settings can now live in `.editorconfig`, and the agent
  passes no parser or printer flag where they do. The shfmt manual for
  v3.15.0 says: "If any parser or printer flags are given to the tool, no
  EditorConfig formatting options will be used." So the old flags overrode
  the repository's own configuration, against the style's first rule. The
  manual lists `-d`, `-l` and `-w` as generic flags, apart from the parser
  and printer flags. So the check and write commands keep `.editorconfig`.
  The review `current-coding-styles-k159` found that the first text forbade
  every flag, and `current-coding-styles-k160` narrowed it.
- **Arithmetic under `set -e`.** A new item forbids a bare `(( ... ))` that
  can evaluate to 0. The manual says that the return status is 1 when the
  value of the expression is 0.
- **`local` and command substitution.** A new item splits the declaration
  from the assignment. ShellCheck's check SC2155 says: "Declare and assign
  separately to avoid masking return values."
- **Where `set -e` does not act.** The item on a local suppression of
  `set -e` now names the contexts that the manual lists. They are the test of
  `if` or `while`, a `&&` or `||` list before its last command, and a command
  after `!`.
- **The description** names Bash 5.3.

These rules stay, and no official source settles them:

- `IFS=$'\n\t'`. The line comes from a community article on an "unofficial
  strict mode". Neither the manual nor ShellCheck endorses it or warns
  against it.
- Lower-case variable names, verb-first function names and the limit of about
  100 lines. The Google Shell Style Guide, a community source, also sets the
  100-line limit. The choice of Python or Rust is the owner's.
- bats-core. Its latest release, v1.14.0 of 21 July 2026, shows that it is
  maintained.

## Edits of the cleanup

The cleanup made these edits after the conversion. Each keeps the rule that
it touches.

- An opening paragraph says what the skill gives and when the agent applies
  it. It restates the description.
- The `paths` key is gone, as the section on the purpose says.
- "What follows is the default for a repo that has not decided" became "The
  rules below are the default for a repository that has not chosen its own".
- The ShellCheck item said "gate in CI". It now says "Run it in CI so that a
  finding fails the run".

The conversion also replaced words that the writing rules reject. "Slurping
command output" became "to read command output into an array". The strict-mode
rule now uses the verb "starts", as the testing rule does. "~100 lines" became
"about 100 lines".

## Open points

- **A version claim ages.** Bash 5.3 is the latest stable release on
  6 December 2026. A later release makes the claim false. The HTML comment
  beside the claim names its source and the day of the read.

## Pinned wording

The folder's manifest has no row for this skill. The conformance runner
reads the skill as a general skill. It fails each path in the skill's files
that does not resolve, and each directed load of a skill that the run does
not ship.
