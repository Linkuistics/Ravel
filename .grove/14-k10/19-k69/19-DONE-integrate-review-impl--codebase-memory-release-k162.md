# codebase-memory-release-k162

**Integrates:** codebase-memory-release-k161

## Goal

Triage the findings of the review `codebase-memory-release-k161`, and apply
the changes that the agreed acceptance requires.

## Context

- **The review.** Read its findings in the commit whose message names
  `codebase-memory-release-k161`.
- **The producer.** `codebase-memory-release-k156`, commit `1b82700c`, checked
  the skill against release 0.10.6. Its task log records its method.
- **The artifact.** `skills/engineering/plugins/engineering/craft/using-codebase-memory/`.
- **The contract.** `skills/engineering/docs/semantics/using-codebase-memory.md`,
  and question 14 of `engineering-decisions-k92` for the owner's approval.
- **The review method.** The ancestor corpus-review brief and
  `skills/writing/docs/clarity-reviewer.md`.

## Done when

- Each finding is checked against the source and the agreed acceptance, and
  classified by the integration procedure.
- Each accepted repair is applied, its record is accurate, and the relevant
  checks pass.
- An additional policy choice returns to the owner when it needs a decision.

## Notes

The body names the review rather than restating its findings as obligations.
The integration may reject a finding or accept a trade-off with its reason.
The finite handoff settles this skill's release-check review chain for the
engineering brief. It creates no new review round by default.

## Decisions (running log)

**F1 is a real issue, and the reference changes.** This is the session's
finding. On this repository's index, `semantic_query` with a nonexistent
`label` and an empty `file_pattern` returned `total` 0 and one semantic row.
A `name_pattern`, `qn_pattern`, `min_degree`, `max_degree` or other `label`
left the semantic rows unchanged too. Only `limit` bounds them.

So "the other selectors and filters narrow each other" is false for
`semantic.rows`. The text now limits that claim to the main rows. A new
section tells the agent to filter the semantic rows by their columns `qn`,
`label`, `file` and `score`.

**F2 is a real issue, and the caller rule changes.** This is the session's
finding. In the reviewer's export, `tpm.decide` is a helper inside
`#[cfg(test)] mod tests` of `tpm.rs`. With `include_tests: true`, its eight
callers are six tests of that module and two methods of `VmLifecycle`. Those
methods are `stop_with` and `stop_app`. `lifecycle.rs` imports
`crate::adoption::decide`, and both methods call that two-argument function.

So the two "ordinary" callers are false links, and the default lost no real
caller. `trace_path` takes `include_evidence`, which adds the columns
`strategy` and `confidence`. The text now states the false links. It gives
steps that check each new row by its strategy or its source. The record's
open point on the test filter closes.

**F3 is a real issue, and the coverage rule changes.** This is the session's
finding. On this repository's index, an item of `paths` carries `status`,
`freshness` and `recommended_action`. An item of `scopes` carries `status`,
`total`, `has_more`, `next_offset` and `entries`, and no action.
`scope_offset` pages the entries.

A missing file reported `no_recorded_issue` with the action
`read_source_and_reindex`. So the action, not the status, decides a path. The
text now describes both shapes. It also says how to finish or qualify an
absence claim.

**Two small accuracy repairs come with them.** This is the session's
judgement. The example of an inline property map uses `QN` and never sets
it, so the text now says what `QN` holds. By the reviewer's measurement, the
trace counts 165 callers only with `include_tests: true`, so the text now
says so. Each repair costs one clause and makes a stated example
reproducible.

**The other observations stay as they are.** This is the session's
judgement. The fresh reader marked seven other passages. They are inherited
exposition, and none blocks the agreed acceptance. They stay as improvements
for a later grove:

- The Cypher and MCP terms of the opening.
- The outcome of a recheck on a newer build.
- The heading "Which surface to use".
- "The key" in the paragraph on exclusions.
- In-degree before its explanation.
- The headings on `query` and on `WHERE`.

The description is the owner's approved text, so it does not change here.
The historical outputs of 0.8.1 stay as context, as the review allows. This
integration cuts no new review round.
