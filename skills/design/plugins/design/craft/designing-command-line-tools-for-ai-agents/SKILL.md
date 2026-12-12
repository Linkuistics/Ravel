---
name: designing-command-line-tools-for-ai-agents
description: Design a command-line tool that AI agents can learn and drive. It covers structured output, help text with examples, errors that name a remedy, exit codes and consistent flags. Use when you design, write, audit or refactor a command-line tool.
harnesses: [any]
---

# Designing command-line tools for AI agents

This skill applies when you design, write, audit or refactor a command-line
tool (a CLI). Its defaults aim at a tool that agents will run. In this skill,
an agent is a program, driven by a language model (an LLM), that runs commands
on its own and reads their output. Such an agent learns a tool from its help
text and its error messages, and it parses what the tool prints. The section
"Applicability" says how the defaults narrow for other tools.

## Core principle

Ease of use for an agent is not a feature that you add with a special command.
It is a property of everything that the tool shows: help text, flag
conventions, output formats, error messages, exit codes and defaults. Two
moments decide most of an agent's experience of your tool. The first is what
the agent sees the first time it runs `--help`. The second is what it sees when
something goes wrong. Optimise those two, in that order, before anything else.

A separate `llm-instructions` subcommand, which prints a manual for agents,
can add to this, but it cannot replace it. The section "Optional but valuable"
describes that subcommand. Many agents will never call it. Treat it as the
manual, and treat `--help` as the reference.

## Applicability

These guidelines are defaults for a **multi-command tool that an agent will
drive**, not laws. Three things narrow them. It is worth naming which of them
apply before you audit a tool against the list:

- **Shape.** Some tools are a single-purpose command, a filter that reads stdin
  and writes stdout, or a script with one flag. Such a tool follows the
  guidance on errors, exit codes and non-interactive use, and little else. The
  structural items of the checklist assume a tree of subcommands.
- **Audience.** A tool that no agent will ever run keeps the guidance that
  serves human readers. It drops the guarantees that let a program parse its
  output.
- **An existing convention outranks this file.** A tool can follow POSIX, git's
  verb layout, `kubectl`'s noun layout or its own established commands and
  flags. Such a tool should stay consistent with that convention. Consistency
  inside a tool beats conformity to any external checklist. A breaking change
  to established commands and flags needs a reason bigger than this list.

Where a guideline below does not apply, say in your design or audit which of
the three excused it. Do not skip it silently.

## How an agent learns and drives a tool

Assume that the agent's loop looks like this:

1. Run `tool --help` to see the top-level subcommands.
2. Pick a likely subcommand, and run `tool <sub> --help`.
3. Possibly run `--help` one level deeper.
4. Run the command, parse the output, and branch on the exit code.
5. On failure, read stderr and try once more.

Each obstacle in this loop costs tokens, time or correctness. Design the tool
for this loop.

---

## The checklist, most valuable item first

The items are in order of return on the effort. If you fix only a few things,
fix them in this order.

### 1. Structured output on data-producing commands

A command whose output an agent will parse needs a structured mode, such as
`--json` or `--output json`. The mode has a stable schema, and the help text
documents it. Human-readable output is for humans, and it is not a target for
parsing.

This item applies to commands that emit *data*. Some commands emit only a
status line, a diff or prose for a human. Such a command does not need a
structured mode, and neither does a tool that no agent will drive.

- Keep the schema stable across patch and minor versions. Put breaking
  changes in major versions only, and document them.
- Prefer one object for each logical record over nested structures that read
  like prose.
- Include enough metadata in each record to avoid a second call, such as IDs,
  timestamps and status.
- For streaming or long outputs, prefer JSON Lines (`--output jsonl`) over one
  very large array.
- Errors in structured mode should also be structured. Do not silently mix
  prose on stderr with JSON on stdout.

```
# Good
$ tool list users --json
{"id":"u_1","name":"Ada","status":"active","created":"2025-01-01T00:00:00Z"}
{"id":"u_2","name":"Ben","status":"locked","created":"2025-01-02T00:00:00Z"}

# Bad
$ tool list users
👤 Ada    (active, joined Jan 1)
👤 Ben    (locked, joined Jan 2)
```

### 2. Help text with examples

LLMs learn the use of a command from examples far more reliably than from
lists of flags. So a
help page without examples produces guesswork. The target is two or three
concrete invocations at the bottom of each `--help`. The target applies to each
command that an agent is expected to invoke directly. A rarely used internal
subcommand can rely on the examples of its parent instead.

The structure of the help text, from top to bottom:

1. A one-line summary.
2. A one-paragraph description: when the tool applies, when it does not, and
   the key caveats.
3. A usage synopsis.
4. Arguments and flags, in logical groups.
5. Exit codes, if they are not trivial.
6. Examples that cover the most common real uses.
7. References to related subcommands, under "See also".

### 3. Actionable error messages

Every error message with a known remedy should name it. An error that has no
remedy should say so, so that the agent stops retrying. This item holds for any
tool with any consumer.

```
# Bad
Error: permission denied

# Good
Error: permission denied — no valid credentials found.
Run `tool auth login` to authenticate, or set TOOL_API_KEY in the environment.
```

For a program that reads the errors, add an error code or category. In structured mode,
errors should carry a stable `code` field, such as `"AUTH_REQUIRED"`,
`"NOT_FOUND"` or `"RATE_LIMITED"`. Agents can branch on that field without
parsing the message.

### 4. Consistent flag vocabulary

Pick one name for each concept, and use it everywhere. Inconsistency here
produces a long tail of agent failures that are hard to debug. It is also the
one item with no exceptions, because it is internal to the tool.

A reasonable baseline, where the tool needs the concept at all:

- `--json` / `--output <fmt>` for structured output.
- `--quiet` / `-q` to suppress non-essential output on stderr.
- `--verbose` / `-v` for diagnostic detail (on stderr, never on stdout).
- `--dry-run` for a preview without side effects.
- `--yes` / `-y` for non-interactive confirmation.
- `--force` to override safety checks (distinct from `--yes`).
- `--filter <expr>` or `--<field> <value>` to narrow list output.
- `--limit <n>` for the size of a page.
- `--all` to opt explicitly into unbounded results.
- `--format <tmpl>` for custom output templates.

An established tool with its own spellings keeps them. The rule is one spelling
for each concept, not these spellings. If `delete` uses `--yes`, `purge` should
not use `--confirm`.

### 5. Consistent verb/noun ordering

For a tool with a tree of subcommands, pick one order and apply it everywhere:

- **Noun-first** (`tool user create`), like `kubectl`. It makes the related
  operations on one resource easier to discover.
- **Verb-first** (`tool create user`), like `git`. It is easier when the verbs
  are universal across resource types.

Either order works. A mix of the two causes the problems. Aliases for common
synonyms (`rm`/`remove`/`delete`, `ls`/`list`) cost little. They noticeably
reduce the failures where an agent guesses the verb.

### 6. Default output limits on unbounded lists

A `list` command that returns 50,000 rows by default can fill an agent's
context window in one call. Where the result set of a command has no bound, default to
a page of 50 or 100 rows. Give `--limit N` and `--all` to override that
default. A command whose result is small and bounded by nature needs none of
this.

When you truncate, say so explicitly in both the human output and the
structured output:

```
$ tool list events
... 100 rows ...
Showing 100 of 12,438 results. Use --limit N or --all to see more.

$ tool list events --json
{"items":[...], "total":12438, "returned":100, "truncated":true}
```

### 7. Non-interactive when stdout is not a TTY

Any tool that a script or an agent might run should detect a TTY and adapt:

- No pager when the output is piped or captured.
- No spinners or carriage-return animations.
- No colour codes, unless the caller gives `--color always` or the tool detects
  a TTY.
- No interactive confirmation without a `--yes` alternative.

Destructive operations especially need a non-interactive alternative. An agent
cannot answer a `[y/N]` prompt.

### 8. Meaningful, documented exit codes

`0` for success and non-zero for failure is the minimum, and it applies to
everything. A distinction between categories pays off once a caller might
branch on the reason. One scheme that works:

- `0` success · `1` generic failure · `2` usage error · `3` not found · `4` auth required / forbidden · `5` conflict / precondition failed · `6` rate limited / try again later

The specific numbers matter less than three things: choose a scheme, document
it and keep to it. Some ecosystems already give exit codes a meaning, such as
`grep`'s `1` for no match and `diff`'s `1` for differences. A tool in such an
ecosystem keeps those meanings.

### 9. Idempotency and side-effect clarity

For every command that changes state, document whether it is idempotent:
whether a repeat of the same call changes nothing more. Document whether it is
safe to retry after a transient failure. Document also what it leaves behind
when it fails part-way. If a command is *not* safe to retry, say so
prominently in its help text, because agents retry by default.

Idempotency keys (`--idempotency-key <uuid>`) are worth their cost on
operations with expensive or externally visible side effects. Elsewhere they
cost more than they give.

### 10. Stable, parseable identifiers

The IDs that the tool returns should be unambiguous, stable across calls and
usable as input to other commands without transformation. A prefix that names
the type, as in `usr_abc123`, beats a bare integer. Agents commonly pass an ID
from the output of one command to the input of another. If
`tool list users --json` returns `id` fields, `tool show user <id>` must accept
those exact values.

Some IDs are not yours, such as a filesystem path, a git SHA or the identifier
of an upstream API. Pass them through unchanged. Do not invent a parallel
scheme.

---

## Optional but valuable

These subcommands are optional. Each one helps agents most in the case that its
section names.

### `tool capabilities` or `tool version --json`

This subcommand gives a machine-readable summary of what the tool can do: its
version, supported subcommands, output formats and available features. Agents
can then check whether a feature is available without parsing help text. It is
cheap to implement. It is most useful for a tool with many commands and flags,
or with a feature set that changes fast.

```json
{
  "version": "2.4.1",
  "subcommands": ["user", "project", "deploy"],
  "output_formats": ["text", "json", "jsonl"],
  "features": { "idempotency_keys": true, "streaming": true }
}
```

### `tool schema <command>`

This subcommand emits the JSON schema for the structured output of a command.
Agents can then check their parsing, and fail loudly when their assumptions
break. It pays for itself where many subcommands have distinct output shapes.

### `tool llm-instructions`

This is a single subcommand that prints a focused supplementary manual for what
does not fit in `--help`. The manual covers these subjects:

- What the tool is and is not.
- The mental model of the command tree.
- Two or three full workflow recipes.
- Common mistakes.
- Assumptions about authentication and state.
- Pointers to the conventions for structured output, exit codes and
  idempotency.

Keep it under a few thousand tokens. If it grows past that, add `--topic <name>`
and `--section <name>` flags, not subcommands. Subcommands here add a round
trip and make discovery harder for no gain.

---

## Auditing or refactoring an existing CLI

Load the companion reference,
[references/auditing-and-refactoring.md](references/auditing-and-refactoring.md),
for any of these tasks:

- Auditing an existing tool.
- Walking a structured checklist.
- Flagging anti-patterns.
- Planning a backwards-compatible refactor.

It contains the full audit checklist, the catalogue of anti-patterns and the
ordered sequence of steps for a refactor.
