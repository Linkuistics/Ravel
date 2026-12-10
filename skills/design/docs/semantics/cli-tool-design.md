# cli-tool-design: intended semantics

This record states what the skill `cli-tool-design` makes an agent do, what it
forbids the agent, and what it leaves the agent free to do. The agent is any
session that designs, writes, audits or refactors a command-line tool. A
review compares each cleanup of the skill with this record. A change that
would make the record false is substantive, and the owner decides it.

The skill speaks to "you", the designer of the tool. In the skill, "an agent"
is the program, driven by a language model, that later runs the tool. This
record calls the first "the agent" and the second "a driving agent".

The skill has two files, `SKILL.md` and
`references/auditing-and-refactoring.md`. The cleanup `design-crafts-k104`
converted each file by the writing rules, as its own change. It then added an
opening, gave each role one name and replaced coined words with explicit
ones. The section "Names that changed" lists them. The cleanup changed no
rule. Its proposals are in `proposals.md`, in the section "cli-tool-design".

## Sources

- **The original text.** The snapshot commit `0a294100` holds it, at
  `skills/design/plugins/design/craft/cli-tool-design/`. The directory holds
  `SKILL.md` and `references/auditing-and-refactoring.md`. That commit is the
  second merge stage's snapshot of DesignSkills.
- **Grove.** The skill came from
  `plugins/linkuistics/skills/cli-tool-design/` in Grove commit
  `c800d311a541b02237f06b5a9b5ddba4c2993765`. The pack's `README.md` names
  that commit. The move changed nothing in this skill.
- **Upstream.** None is known. `plugins/design/PROVENANCE.md` states that the
  skill had no section in Grove's provenance file, and that it has none here.
  The skill has no licence file, and the cleanup changed no provenance text.
- **Dependencies.** The skill names no other skill and no Grove command. It
  names POSIX, git, `kubectl`, `grep` and `diff` as examples of conventions.

## Purpose and when the skill applies

The skill applies when the agent designs, writes, audits or refactors a
command-line tool. Its defaults aim at a tool with several subcommands that
driving agents will run. A driving agent learns a tool from its help text and
its error messages. It parses the output, and it branches on the exit code.

The core principle is that ease of use for a driving agent is a property of
everything that the tool shows. No special command adds it. Two moments
decide most of a driving agent's experience: the first run of `--help`, and
the first failure. The agent optimises those two, in that order, before
anything else. A subcommand such as `llm-instructions` can add a manual, but
it cannot replace `--help`.

## What the skill makes the agent do

### Scope the guidelines first

The guidelines are defaults, not laws. Three factors narrow them, and the
agent names which apply before it audits a tool:

- **Shape.** Some tools are a single-purpose command, a filter from stdin to
  stdout, or a script with one flag. Such a tool follows the guidance on
  errors, exit codes and non-interactive use, and little else. The structural items assume a tree of
  subcommands.
- **Audience.** A tool that no driving agent will run keeps the guidance for
  human readers. It drops the guarantees that let a program parse its output.
- **An existing convention.** A tool that follows POSIX, git's verb layout,
  `kubectl`'s noun layout or its own established commands and flags stays
  consistent with that convention. Consistency inside the tool beats
  conformity to an external checklist. A breaking change to established
  commands and flags needs a reason bigger than the checklist.

Where a guideline does not apply, the agent says in its design or audit which
factor excused it. It does not skip the guideline silently.

### Design for the loop of a driving agent

The skill assumes this loop. A driving agent runs `tool --help`, picks a
subcommand and runs its `--help`, and possibly goes one level deeper. It runs
the command, parses the output and branches on the exit code. On failure, it
reads stderr and tries once more. Each obstacle in the loop costs tokens, time
or correctness, and the agent designs the tool for the loop.

### Apply the checklist in its order

The checklist has ten items, in order of return on the effort. An agent that
fixes only a few things fixes them in that order.

- **1. Structured output.** A command whose output a driving agent will parse
  has a structured mode, such as `--json` or `--output json`. Its schema is
  stable, and the help text documents it. A command whose whole output is a
  status line, a diff or prose for a human needs no structured mode. Neither
  does a tool that no driving agent will run. The schema stays stable across
  patch and minor versions, and a breaking change goes in a major version
  only, with its documentation. The agent prefers one object for each
  logical record over nested structures that read like prose. Each record
  includes enough metadata to avoid a second call. For streaming or long
  output, the agent prefers JSON Lines over one very large array. These two
  are preferences, not rules. Errors in structured mode should also be
  structured.
- **2. Help with examples.** The target is two or three concrete examples at
  the bottom of the `--help` of each command that a driving agent is
  expected to invoke directly. A rarely used internal subcommand can rely on its parent's
  examples. The help text has seven parts, in this order. They are a
  one-line summary, a one-paragraph description and a usage synopsis. Then
  come the arguments and flags in groups, and the exit codes if they are not
  trivial. The examples and references to related subcommands close it.
- **3. Actionable errors.** An error with a known remedy names it. An error with
  no remedy says so, so that the driving agent stops retrying. This item
  holds for every tool. For a program that reads the errors, the agent adds
  an error code or category. In structured mode, errors should carry a stable
  `code` field.
- **4. One flag name for each concept.** The agent picks one name for each
  concept and uses it everywhere. This item has no exception, because it is
  internal to the tool. The skill lists a baseline of ten flags, for the
  concepts that the tool needs. An established tool keeps its own spellings.
  The rule is one spelling for each concept.
- **5. One order of verb and noun.** A tool with a tree of subcommands puts the
  noun first, as `kubectl` does, or the verb first, as `git` does, and it
  keeps one order. Aliases for common synonyms are cheap, and they reduce the
  failures where a driving agent guesses the verb.
- **6. Default limits.** A command with an unbounded result returns a page of 50
  or 100 rows by default, with `--limit N` and `--all` to override it. A
  command with a small, bounded result needs no limit. A truncated result
  says so, in the human output and in the structured output.
- **7. No interaction without a TTY.** A tool that a script or a driving agent
  might run detects a TTY and adapts. It shows no pager when its output is
  piped or captured, and no spinner or carriage-return animation. It shows no
  colour codes unless the caller gives `--color always` or a TTY is present.
  It asks for no interactive confirmation without a `--yes` alternative.
  Destructive operations especially need a non-interactive alternative.
- **8. Exit codes.** Zero for success and non-zero for failure is the minimum
  for every tool. Distinct codes for categories pay off once a caller might
  branch on the reason. The skill gives one scheme, from `0` to `6`. The
  agent chooses a scheme, documents it and keeps to it. A tool keeps the
  meanings that its ecosystem already gives, such as `grep`'s `1`.
- **9. Idempotency.** For each command that changes state, the agent documents
  whether it is idempotent and whether it is safe to retry after a transient
  failure. It documents what the command leaves behind when it fails
  part-way. A command that is not safe to retry says so prominently in its
  help text, because driving agents retry by default. Idempotency keys are
  worth their cost for expensive or externally visible side effects only.
- **10. Identifiers.** The identifiers that the tool returns are unambiguous,
  stable across calls and usable by other commands without transformation.
  A prefix that names the type beats a bare integer. An identifier from a
  list command is accepted by the matching show command. An identifier that
  the tool does not own, such as a path or a git SHA, passes through
  unchanged.

### Consider the optional subcommands

Three subcommands are optional. `tool capabilities` or `tool version --json`
gives a summary of the version, subcommands, output formats and features. It
is cheap, and it helps most with many commands or fast-changing features.
`tool schema <command>` emits the JSON schema of a command's structured
output, and it pays where subcommands have many output shapes.

`tool llm-instructions` prints a manual for what does not fit in `--help`. The
manual covers what the tool is and is not, the model of the command tree and
two or three workflow recipes. It covers common mistakes, the assumptions on
authentication and state, and pointers to the conventions. It stays under a
few thousand tokens. When it grows past that, it gains `--topic` and
`--section` flags.

### Audit an existing tool

For an audit, a walk through a checklist, a search for anti-patterns or a plan
for a refactor, the agent loads `references/auditing-and-refactoring.md`. It
scopes the audit checklist by the three factors first, and it strikes the
lines that they excuse. A finding against a guideline that never bound the
tool is noise. The agent answers each remaining line with yes or no, and each
"no" is a finding.

The checklist has five groups: output, help, errors, conventions and
behaviour. A sixth group covers the optional subcommands. The reference also
lists eleven anti-patterns to flag.

Some short lines of the reference state a rule of `SKILL.md` without its
exception or its option. In those lines, the audit records a finding where
`SKILL.md` allows the choice. The section "Open points" lists each case, and
two proposals put them to the owner.

### Refactor an existing tool

The agent scopes the refactoring sequence by the same three factors. A step
whose guideline a factor excused stays excused. The sequence has eight steps,
in this order:

1. Add `--json` where it is missing, and change no default.
2. Stabilise and document the JSON schema.
3. Rewrite the error messages, with a remedy and error codes.
4. Add examples to every `--help`.
5. Normalise the flag vocabulary, and keep the old names as aliases.
6. Document the exit codes, and tighten their use.
7. Add `--yes`, `--dry-run` and non-TTY behaviour.
8. Optionally, add the three optional subcommands.

Steps 1 to 4 are nearly always backwards-compatible, and they deliver most of
the value. Steps 5 to 7 may need a major version. Step 8 only adds.

## What the skill forbids

- A guideline skipped silently, without the factor that excused it.
- Prose on stderr mixed silently with JSON on stdout.
- A breaking change to a structured schema outside a major version.
- Two spellings for one concept, such as `--yes` in one command and
  `--confirm` in another.
- A mix of noun-first and verb-first subcommands.
- Diagnostic detail on stdout.
- In output without a TTY: a pager, a spinner, or colour codes without
  `--color always`.
- An interactive confirmation without a `--yes` alternative.
- A parallel scheme of identifiers for identifiers that the tool does not own.
- Subcommands under `llm-instructions`, instead of flags.
- A change of defaults in the first step of a refactor.

## What the skill leaves the agent free to do

- Choose noun-first or verb-first order.
- Choose the numbers of the exit codes. The scheme in the skill is one that
  works.
- Keep the established flag spellings of a tool.
- Leave out structured output for a command that emits no data.
- Leave out examples for a rarely used internal subcommand.
- Leave out a default limit for a small, bounded result.
- Leave out idempotency keys where side effects are neither expensive nor
  externally visible.
- Add any of the three optional subcommands, or none.

## Reasons that the skill gives

- The first run of `--help` and the first failure decide most of a driving
  agent's experience.
- Many driving agents never call `llm-instructions`.
- Language models learn the use of a command from examples more reliably than
  from lists of flags.
- An error that says it has no remedy stops the retries.
- Inconsistent flags cause a long tail of failures that are hard to debug.
- A default list of 50,000 rows can fill a context window in one call.
- A driving agent cannot answer a `[y/N]` prompt.
- Driving agents retry by default.
- Driving agents commonly pass an identifier from one command to another.
- A subcommand under `llm-instructions` adds a round trip and makes discovery
  harder.
- A finding against a guideline that never bound the tool teaches the reader
  of the audit to discount the rest.

## Names that changed

The conversion and the cleanup replaced these words. Each later name has the
meaning of the earlier one.

| Original name | Name now | Where |
|---|---|---|
| "CLI Design Guidelines for LLM Agents" | "Designing command-line tools for AI agents" | the title |
| "LLM-friendliness" | "Ease of use for an agent" | "Core principle" |
| "the entire CLI surface" | "everything that the tool shows" | "Core principle" |
| "its own established surface", "an established surface" | "its own established commands and flags" | "Applicability" |
| "inherits the error, exit-code and non-interactive guidance" | "follows the guidance on errors, exit codes and non-interactive use" | "Applicability" |
| "drops the parsing guarantees" | "drops the guarantees that let a program parse its output" | "Applicability" |
| "Discovery loop assumptions" | "How an agent learns and drives a tool" | the heading |
| "Possibly recurse one more level" | "Possibly run `--help` one level deeper" | the loop |
| "Every friction point", "latency" | "Each obstacle", "time" | the loop |
| "The high-impact checklist", "Ordered by ROI" | "The checklist, most valuable item first", "in order of return on the effort" | the heading |
| "pattern-match on examples" | "learn the use of a command from examples" | item 2 |
| "remediation" | "remedy" | item 3 and the audit reference |
| "For machine consumption" | "For a program that reads the errors" | item 3 |
| "escape hatch" | "non-interactive alternative" | item 7 |
| "mutating command" | "command that changes state" | item 9 and the audit reference |
| "partial-failure semantics" | "what it leaves behind when it fails part-way" | item 9 |
| "Round-tripping IDs is a core agent pattern" | "Agents commonly pass an ID from the output of one command to the input of another" | item 10 |
| "a wide surface" | "many commands and flags" | `tool capabilities` |
| "prefix-typed and round-trippable" | "carry a prefix that names their type, and other commands accept them unchanged" | the audit checklist |
| "your fault", "system fault" | "a fault of the caller", "a fault of the system" | the audit checklist |
| "Forces agents to track types externally" | "They force agents to remember the type of each ID themselves" | the anti-patterns |

## Open points

- **The description of a tool's purpose.** Item 2 asked for a description
  "(when the tool does, when it doesn't, key caveats)". The phrase is
  ambiguous. The skill now reads it as when the tool applies and when it does
  not.
- **The schema's minor versions.** The original kept the schema stable
  "across patch versions", and it put breaking changes in major versions. The
  skill now says "patch and minor versions", which the second clause and the
  audit's anti-patterns already implied.
- **The audit line on identifiers.** The audit checklist requires a prefix on
  every identifier, and it leaves out stability. Its anti-pattern "Bare-integer
  IDs" has no exception either. Item 10 prefers a prefix, requires stability,
  and passes foreign identifiers through unchanged. A proposal makes the line
  and the anti-pattern agree with item 10.
- **A line that only the audit holds.** The audit checklist asks that the help
  text state which output formats are stable. `SKILL.md` asks only that the
  help text document the schema.
- **Confirmation and a safety override.** The audit line "Destructive commands
  support `--yes` or `--force`" accepts either flag. Item 4 gives `--yes` to
  confirmation and `--force` to an override of safety checks. A tool with only
  `--force` passes the audit, although unattended use then skips its safety
  checks. A proposal separates the two.
- **Short audit lines without the exceptions of `SKILL.md`.** In these cases,
  the audit records a finding where `SKILL.md` allows the choice. A proposal
  puts the exceptions into the lines.
  - "Each 'no' is a finding" also covers the group "Discoverability", whose
    subcommands `SKILL.md` calls optional.
  - "No ANSI colour" leaves out the caller's `--color always`.
  - "Common errors name their remedy" leaves out an error with no remedy,
    which says so. Step 3 of the refactor has the same gap.
  - "`1` for everything" counts as inconsistent even where no caller branches
    on the reason. Item 8 makes zero and non-zero the minimum.
  - Steps 1 and 4 of the refactor say "everywhere" and "every `--help`". Item
    1 excuses a command that emits no data, and item 2 excuses a rarely used
    internal subcommand. The scoping paragraph names only the three factors.
- **Two orders of priority.** The core principle puts the first `--help` and
  the first failure before anything else. The checklist puts structured
  output first. The skill does not say which order decides, or whether each
  has its own scope.
- **One spelling and its aliases.** Item 4 says that one name for each concept
  has no exception. Step 5 of the refactor keeps old flag names as aliases.
  The skill does not say that an alias for compatibility is allowed beside
  the one name.

## Pinned wording

No conformance manifest pins a phrase of this skill. The design manifest has
no row with an owner in `craft/`.
