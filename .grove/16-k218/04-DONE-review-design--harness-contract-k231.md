# harness-contract-k231

**Reviews:** harness-contract-k221

## Goal

Check the launch and skill contract before the migration and adapter
work rely on it. Identify specific cases that violate the owner's
requirements or leave implementers with incompatible choices.

## Context

Read the decision log of `harness-contract-k221`, its acceptance
criteria and the test seams in the root brief. Review the changes
that commit made to the launcher glossary and four decision records.
Review its changes to the configuration evaluation, Lua configuration
and skill discovery specs. Review its changes to their design views
and the affected work briefs. Compare the contract
with `launcher/docs/research/harness-channels-a.md` and the account and
hook evidence in `launcher/docs/skill-discovery-design-evidence.md`.

## Done when

- Trace one interactive launch and one decision without a terminal.
  Test the separation of the harness, account and model. Include a
  secondary request, a conflicting API key, an unavailable login and
  a stream interrupted after a plausible answer. Check what the launcher
  can detect and what only a trial can establish.
- Challenge the timing of each hook. Try a queued input, a correction
  that uses a tool and compaction. Try also a delegate that finishes
  after the parent becomes idle. Check for missing context, a visible rejected
  question, an early finish or a second correction in the same turn.
- Check trust, directory bounds, inspection and cleanup. Compare the
  migration with the current Rhai and command routes. Check that
  the trial decision preserves direct Claude Code and Codex support.
  Check that it accounts for the owner's willingness to compare Pi.
- Report each material finding with a location, a concrete example
  and the acceptance condition it affects. Separate evidence gaps that
  the trials already own from defects in the contract.

## Notes

Inspect the committed evidence without using an account or a paid
service. Leave repairs to integration.

## Decisions (running log)

**The review has actionable findings.** Nine findings meet the threshold of
the integration procedure, and a tenth records low-cost inconsistencies. The
findings are in `launcher/docs/design/harness-contract-review.md`, anchored
to commit `c5e5911e`. This session changes no specification, decision record,
view, production code or test.

**The findings have a file of their own.** The design evidence document has
14,401 words. Its new section from the producer holds five hard findings of
the prose checker. An added section would need a conversion of that document
first. A separate file follows the precedent of `configuration-contract-k36`
and keeps this commit to the review.

**The evidence gaps stay with their owners.** Eight gaps belong to
`opencode-adapter-k225` or `opencode-trial-k229`. The findings file lists
them apart from the defects of the contract.

**The graph was not used.** Direct reads of the specifications, the research
and the Ravel 2.0.0 source supplied the evidence. The review makes no claim
of graph coverage.

**Integration precedes the Gemini CLI removal.** The flat sibling
`harness-contract-k232` follows this review, before `gemini-cli-removal-k222`.
Its body names this review by handle and does not copy the findings.
