# harness-contract-k232

**Integrates:** harness-contract-k231

## Goal

Triage the findings of the review of the harness contract. Apply the findings
that meet the agreed acceptance and material-risk threshold. Finish before
the Gemini CLI removal and the OpenCode adapter build on the contract.

## Context

- Read the findings from the commit of `harness-contract-k231`. They are in
  `launcher/docs/design/harness-contract-review.md`. Its locations refer to
  the reviewed commit `c5e5911e`, so check each against the current tree.
- The producer is `harness-contract-k221`. Its committed design, its `Done
  when` list, the root brief and the owner's decisions in its running log
  remain the contract.
- `gemini-cli-removal-k222`, `opencode-adapter-k225` and
  `opencode-trial-k229` consume the contract after this integration.

## Done when

- Each review finding is checked against the source and classified by the
  integration procedure.
- Any accepted change is in the specifications, the decision records, the
  views and the affected briefs. Any accepted trade-off or rejected finding
  has its reason recorded.
- The contract gives the adapter and trial leaves one choice wherever the
  review found two. A finding that needs substantial redesign or an owner
  decision follows the integration procedure for that work.

## Notes

The review is findings only. This task owns each change and its
verification. Read the review's commit rather than treating its findings as
the acceptance list of this task. Ask the owner for a decision only where the
procedure requires it. Ask for the choice and the owner's own sentence
together, as the root brief states.
