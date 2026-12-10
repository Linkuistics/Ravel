# Auditing and Refactoring an Existing CLI

This is the companion reference to the `cli-tool-design` skill. Load it when
you audit an existing CLI, flag anti-patterns or plan a refactor.

## Audit checklist

Scope the list before you walk it. The *Applicability* section of
`cli-tool-design` names what excuses a line. That is the shape of the tool,
its audience, and an established convention that it already follows. Settle
those first, and strike the lines that they excuse. A finding against a
guideline that never bound the tool is noise. It teaches the reader to discount
the rest.

Answer each remaining line with yes or no. Each "no" is a finding.

**Output**

- [ ] Every command whose output a caller parses supports `--json` (or an equivalent).
- [ ] The JSON schema is documented and stable.
- [ ] Errors in JSON mode are also JSON, with a stable `code` field.
- [ ] List commands with unbounded results have a default limit and indicate truncation.
- [ ] No ANSI colour or progress animation in non-TTY output.

**Help**

- [ ] The top-level `--help` lists all subcommands with one-line descriptions.
- [ ] Every subcommand that an agent invokes directly has concrete examples in `--help`.
- [ ] The help text states which output formats are stable and which are not.
- [ ] The exit codes are documented if they are not trivial.

**Errors**

- [ ] Common errors name their remedy.
- [ ] Errors distinguish a fault of the caller from a fault of the system, through the exit code or the `code` field.
- [ ] No silent failures: each command either succeeds or exits non-zero.

**Conventions**

- [ ] The flag vocabulary is consistent across all subcommands.
- [ ] The verb/noun ordering is consistent across all subcommands.
- [ ] Synonyms have aliases (`rm`/`remove`/`delete`, `ls`/`list`).
- [ ] Identifiers carry a prefix that names their type, and other commands accept them unchanged.

**Behaviour**

- [ ] Destructive commands support `--yes` or `--force` for non-interactive use.
- [ ] Commands that change state document whether they are idempotent and safe to retry.
- [ ] No interactive prompt appears when stdout is not a TTY, unless a flag can skip it.
- [ ] `--dry-run` is available on commands with significant side effects.

**Discoverability (optional but valuable)**

- [ ] `tool version --json` or `tool capabilities` exists.
- [ ] `tool schema <cmd>` exists for commands with complex output.
- [ ] `tool llm-instructions` exists if there is meaningful workflow guidance that does not fit in `--help`.

---

## Anti-patterns to flag

- **Pretty output as the only output.** If parsing needs a regular expression over prose, the command is broken for agents.
- **Unstable JSON.** Added fields are fine. Renamed or removed fields between minor versions are not.
- **Help text without examples.** Lists of flags alone produce guesswork.
- **Vague errors.** "Something went wrong", with no code, no remedy and no context.
- **Mixed flag vocabulary.** `--yes` here, `--confirm` there, `--noprompt` somewhere else.
- **Required interactive prompts.** Anything that blocks on stdin without a flag to override it.
- **Unbounded default lists.** `tool list everything` returns the entire dataset.
- **Bare-integer IDs.** They force agents to remember the type of each ID themselves.
- **Hidden state.** Commands whose behaviour depends on a config file or an environment variable that the help and the errors do not show.
- **Inconsistent exit codes.** `1` for everything, or `0` on partial failures.
- **Opaque retries.** Commands that change state, with no documented statement of idempotency.

---

## When refactoring an existing tool

Scope this sequence through the same decision on applicability that the audit
used. A step can rest on a guideline that the shape, the audience or an
established convention of the tool excused. That step is excused here too. A
single-purpose status script does not gain `--json` and a stable schema because
a refactor reached step 1. Settle the three first, and then walk only the steps
that remain.

Order of operations, for the steps in scope:

1. Add `--json` everywhere that it is missing. Do not change defaults.
2. Stabilise and document the JSON schema.
3. Audit and rewrite the error messages, with an actionable remedy and error codes.
4. Add examples to every `--help`.
5. Normalise the flag vocabulary. Introduce the new flag names, and keep the old ones as aliases for backwards compatibility.
6. Document the exit codes, and tighten their use.
7. Add `--yes`, `--dry-run` and non-TTY behaviour.
8. Optionally, add `capabilities`, `schema` and `llm-instructions`.

Steps 1 to 4 are nearly always backwards-compatible, and they deliver most of
the value. Steps 5 to 7 may need a major version bump. Step 8 is pure addition.
