**integrate-review-\*** (all AFK). Each integration kind triages the findings
of one review, and it applies the real ones. The five kinds share one
discipline. Verify each finding, and do not agree with it only for show. Then
classify it as one of these four:

- *A contract stated unclearly*: repair the contract.
- *A real issue*: repair the artifact.
- *A real trade-off*: accept it visibly.
- *Noise raised for want of context*.

The five kinds differ in **what the session may change**:

- `integrate-review-impl` edits code freely.
- `integrate-review-design` reworks the ADR set as `ADR-FORMAT.md` directs.
- `integrate-review-planning` reshapes the tree.
- `integrate-review-prototype` decides what the prototype *taught*, and it
  normally discards the prototype.
- `integrate-review-requirements` edits what was asked for. It cannot always do
  that alone, so it is the kind most likely to stop and ask.

**A finding earns repair or further work when it blocks agreed acceptance or
identifies a material risk to the intended result.** Name the failing condition
or risk, and verify it against the source. Apply that threshold to unclear
contracts as well as to defects. Accept genuine trade-offs visibly, judged
against the agreed acceptance.

Optional polish, wording preferences and hypothetical hardening do not become
obligations for completion. Record useful future improvements for a later grove
or a backlog. Necessary safety work, adverse verification evidence and declared
series obligations still bind. Before you grow another task, apply the scope
and stalled-acceptance rules of `references/decompose.md`. The length of a
review, or a new label, does not justify another handoff.

**Read the findings from the review's commit, not from this task's body.** The
body names the review by its handle. The findings are in the review's own
commit. Because they stay there, the rejection of a finding is an ordinary
outcome. It is not a session that rejects its own charter.

Where a body does restate the findings, treat the restatement as a pointer.
Grade each finding against the artifacts. A finding that you can neither
reproduce nor derive from the source is *noise raised for want of context*. To
classify it so is the triage working as intended.

**Substantial redesign is not this session's work.** Some real findings need
the artifact rethought, not repaired. When such a finding meets the threshold
above, it becomes a new producer review chain beside the leaf under
integration. A repair here would put an unreviewed redesign into the tree,
under a leaf whose charter is to apply findings. Apply the rule of
`references/decompose.md` for when another review round is justified.
