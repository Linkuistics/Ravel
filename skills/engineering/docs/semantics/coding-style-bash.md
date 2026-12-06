# coding-style-bash: intended semantics

This record states what the skill `coding-style-bash` makes an agent do, what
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
- **Dependencies.** The skill loads no other skill and has no other file. It
  names these tools: Bash, ShellCheck, shfmt and bats-core.

## Purpose and when the skill applies

The skill gives the default coding style for a Bash script. The description in
the front matter says the same. It lists the main subjects: strict mode,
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

- **The header.** The shebang is `#!/usr/bin/env bash`. The style assumes
  bash 4 or later. Every script starts with `set -euo pipefail` and
  `IFS=$'\n\t'`.
- **Formatting and linting.** ShellCheck runs in CI as a gate, and it treats
  warnings as errors. shfmt formats with `-i 2 -ci`: an indent of two spaces,
  and indented case branches.
- **Style.** The agent quotes every variable expansion, such as `"$var"`,
  `"$@"` and `"${array[@]}"`. It prefers `[[ ... ]]` to `[ ... ]`, and it uses
  `(( ... ))` for arithmetic. It prefers `$(...)` to backticks. It prefers
  `mapfile -t` to `read` loops for reading command output. Variable names are
  lower case, except for exported environment variables.
- **Functions.** The agent declares every variable inside a function with
  `local`. A function reports its status by its exit code: 0 for success,
  non-zero for failure. Data passes through stdin and arguments. A function
  name starts with a verb, such as `fetch_repo`.
- **Error handling.** An `ERR` trap prints the line number to stderr. Where a
  script suppresses `set -e` locally, it checks return codes explicitly.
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

## What the skill leaves the agent free to do

- Trivial one-liners need no tests.
- For a script that outgrows Bash, the agent chooses between Python and Rust.
- Each rule yields to the repository's own configuration.

## Reasons that the skill gives

The skill gives no reason for a rule.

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

**The owner's rule on the latest release.** In the sitting
`engineering-decisions-k92`, the owner set a rule for the six coding styles.
Each style targets the latest stable release of its language and that
language's current best practices. The first rule of each style stays: the
repository's own configuration wins. The task `current-coding-styles-k155`
compares this style with that rule, with an official source for each version
claim.

## Pinned wording

The conformance runner reads only the kind skills in `skills/`, so the
folder's manifest has no row for this skill.
