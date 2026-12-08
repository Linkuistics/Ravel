# spine-growth-k169

**Integrates:** spine-growth-k168

## Goal

Triage the findings of the review of the growth part of Grove's common skill,
and apply the repairs that meet the review family's acceptance threshold.

## Context

Read the findings from the commit of `spine-growth-k168`, which reviews the
cleanup `spine-growth-k96`. That report also carries the fresh clarity reader's
explanation and observations for the already scheduled later cleanups.

The corpus-review protocol, the record of intended semantics and the rule-move
map in the brief chain bind this integration. The owner's sitting decides
substantive policy proposals. This task does not approve those proposals.

## Done when

- Each finding is verified against the artifact and classified by the
  integration family's procedure.
- Accepted repairs of this part are applied and verified. A substantive
  change remains a proposal for the sitting, unless already authorised.
- Observations owned by the formats and documents cleanups have an explicit
  handoff, without expanding this integration into their cleanup work.

## Notes

This sibling directly unblocks acceptance of the growth cleanup in the root
brief's corpus review. It needs no new node or extra review round merely for
triage. The report remains in the review's commit, so this body gives the
integration room to reject findings rather than making them its charter.

## Decisions (running log)

**The findings come from commit `0d3d4e39`.** The review gives five findings
about the growth part, and observations for two later cleanups. Each finding
was checked against the cleaned text, the snapshot `d6f362ff` and the
sources that the review cites.

**Finding 1 is a real issue, and this session repairs it.** In
`looper/crates/grove-loop/src/task_tree.rs`, the selection takes the first
live leaf whose kind is not `finish`. It falls back to the first live leaf
only when no other leaf is live. `driver.md` states that exception. The new
opening of `decompose.md` left it out. The opening now states it, and the
selection policy does not change.

**Finding 2 is a real issue, and this session repairs it.** `retire.md`
defines a producer as the leaf or node that a review reviews. Its close step
names evidence on the reviews of a node. A node has no kind, so the new
definition in `decompose.md` excluded a node. The opening now uses the
definition of `retire.md`, and it keeps the example kinds for a leaf.

**Finding 3 is a real issue, and this session repairs it.**
`looper/docs/grove-provider-evidence.md` gives the receipt to the caller's
opt-in provenance wrapper. Ravel supplies only routing and process
supervision. The receipt attests the policy's selection, not a verified
backend. `retire.md` and the reason of the proposal now name the wrapper,
and `retire.md` states the limit of the receipt.

**Finding 4 is a real issue in the proposal, and this session repairs its
text.** A declaration alone does not change the invalid receipt in the
environment of the next session, so that session stops again. A declaration
on the pending review is replaced or removed by the finishing session.

The proposal now gives two remedies, each with its order and its next action.
It also separates an invalid receipt from a missing or invalid Creator line
on a review. Its alternative now states the real choice: a new command, or
a written rule for a rename by hand. `bootstrap.md` forbids a repair by hand
only after a malformed-tree refusal. The proposal is not approved here.

**Finding 5 is a real issue of clarity, and this session repairs it.** The
snapshot left the branch after step 2 implicit, and the cleanup kept it
implicit. Step 2 now says that the node stays open and that step 4 does not
apply. Step 4 now starts with the condition that the check passes. The node
lifecycle does not change. The record states the same branch.

**The record now states the three repaired explanations.** It names the
`finish` exception of the pick and a producer as a leaf or a node. It also
names the wrapper as the source of the receipt.

**The observations for the later cleanups go to their leaves.** A line in
the bodies of `spine-formats-k97` and `spine-documents-k98` names commit
`0d3d4e39` for their observations. The fog and ticket metaphor goes to
`spine-formats-k97`, because `BRIEF-FORMAT.md` cites it. This session does
not edit their files.

**The observations about the loop part need no action here.** The review
says that they are not new regressions, and the loop chain
`spine-loop-k167` triaged the ones with proposals. The sentence "Ordinary
checks remain available in each kind" in `execute.md` keeps each kind inside
its own remit. So it gives a review session no permission to run tests.

**The checks pass.** The looper folder's `task check` passed: the ShellCheck
lint, the conformance run and its 163 controls. One run of the root `check`
then exited 0. The digest of each changed file before that run matched the
file after it.

No pinned phrase is in a changed sentence. A search of the
Rust tests and scripts found none, and its control found a known pin. The
prose checker reports no hard finding in any changed file.

**This retirement writes no Creator line.** No review names this leaf, the
session cut no review, and the retirement closes no node.
