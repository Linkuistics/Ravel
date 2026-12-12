# Views that carry obligations

<!-- tc: pending because issue 9 converts this skill when it revises it, by the owner's decision in grove-move-k54 -->

A view helps a design question only if it shows the relationships that
question depends on. A call arrow does not show what a caller must know; a
small component picture can hide a shared invariant or an impossible protocol.
Views supply **evidence** to the loop; they never promote a candidate. The
combined procedure is **new synthesis, untested**; H1–H10 below are the
survey's hypotheses, adopted or narrowed as marked. [S §7; DR §12; views spec]

## Contents

- One question, one scoped record
- The boundary table first
- Add a view only for a question the record cannot yet answer
- The comparison view
- Local-obligation check for coordination assumptions
- Derived or declared, and conformance
- Checking an explanation
- Ownership

## One question, one scoped record

Load this reference when selecting an entanglement, comparing alternatives,
explaining composition, or checking changed relationships before judgement.
An exploratory **sketch** carries only its question and "proposal" status and
supplies no evidence. Before relying on a view's claim for comparison,
judgement, conformance or a consequential explanation, give it a full record:

| Part | Contents |
|---|---|
| Identity and question | Stable id, title, intended reader, the decision it serves; candidate and frame revision |
| Scope and meaning | System boundary, abstraction level, scenarios, element types, relation meaning and direction, legend, omissions |
| Authority and freshness | Derived or declared; input revisions, rule or owner, check and checked revision |
| Obligations | Obligation and contract ids, owners/dischargers, guarantees, assumptions, unknowns |
| Result | What was checked, by whom or what, evidence and limits; discrepancies and owed checks |

These are information requirements, not files or a schema. Keep the view
usable as repository text without a viewer.

## The boundary table first

**New synthesis** adopting H1 as the primary textual view; that its findings
repay its upkeep is a **hypothesis — untested**. [DR §2.1–2.3; S §7.1]

The boundary table projects the iteration's single obligation accounting
(`iteration.md`); it is not a second ledger. Its completeness reference is the
**required-behaviour coverage map**, which the non-author judge challenges.
One row per obligation id:

- statement; relevant scenario or property;
- relations it spans — each with id, kind, parties, direction (or declared
  symmetry), and whether **observed, inferred or proposed**;
- provider guarantee and consumer or environment assumption;
- owner, operational enforcer and independent checker where they differ;
- enforcement, check and evidence;
- disposition across candidates.

An obligation can span several relations and a relation can carry several
obligations. A global or internalised invariant may have no relation: keep its
scope, owner, enforcer and check. An absent owner is a **missing decision**,
not an invented component. A co-change may suggest an obligation without
establishing one.

Sweep these relation kinds for the selected scope, recording a scoped reason
where one does not apply. None is a defect by itself. [DR §2]

| Relation | Record | Cannot establish alone |
|---|---|---|
| Call / correctness dependence | Caller → provider, operation, required guarantee | Runtime binding, shared state |
| Shared state / data | Reader, writer, authority; invariant and consistency scope | Atomicity or safe concurrent update |
| Event / order | Producer → consumer; delivery and ordering assumptions; failures | Independence because no call exists |
| Configuration | Source → consumer; validity and refresh responsibility | Dependencies absent from inspected config |
| Co-change | Parts, history window, selection rule; symmetric unless shown otherwise | Causation or required coordination |
| Team / authority | Decision and control rights for a contract or step | Software containment |

Then **reverse the mapping**: from the coverage map and known obligations,
which lack an owner or a represented discharge? Reverse coverage cannot find an
obligation absent from every record; the relation sweep and scenario replay
seek those. Add each discovery to the accounting. Fewer crossings or fewer
rows do not establish lower burden; inside a merger keep the invariant and its
enforcer.

## Add a view only for a question the record cannot yet answer

**New synthesis** from [DR §1–2; S §7.1]; each view's usefulness here is a
**hypothesis — untested**. Reuse a suitable existing view first. Generic
notation choice belongs to `grove-design` inside Grove. Outside Grove, load
the design pack's `discussing-designs-with-diagrams` skill
(`design:discussing-designs-with-diagrams`), which reads the same guide
without starting a session; where it is not installed, the textual contract
here suffices.

| View | Use when | Check and limit |
|---|---|---|
| Problem/control | Starting from a brief, or questioning a forced coupling | Trace phenomena and control to cited brief statements; replay a normal and a failing scenario; supplies no code or history evidence |
| Composition overview with contract cards | Explaining or changing boundaries | Map every shown relation to obligations and every scoped outcome to a discharger; distinguish logical component, package, runtime participant and external actor |
| Relation overlay / matrix | Investigating an entanglement or an over-split design | Keep each relation type and its evidence scope; never sum unlike relations into a coupling score |
| Ownership/invariant | State or a decision spans boundaries | Reconcile every writer and replica with the contract and a failure scenario |
| Coordination | Order, knowledge, concurrency or partial failure matters | Run the local-obligation check below; a sequence is not the set of possible executions |
| Comparison | Candidate comparison and judgement | See below; carries no scoring or verdict procedure |
| Target/transition | State or consumers constrain the route | Link each state to its stopping-state record (`existing-system.md`); show the operational base and the migration baseline separately |

From a brief, build problem-side views before treating a candidate as
architecture evidence; history and runtime fields are **unavailable, not
zero**. For explanation default to a small overview, linked contracts and
enough normal and failing walkthroughs for the question (H7 narrowed to the
question).

Remove a view when its question is resolved or immaterial, after accounting
for each obligation it carried. **H10 is rejected as a monotonic rule:** a
better design may need more explicit composition reasoning, so view count and
length are costs to report, not evidence of improvement. A reduced need for
views paired with a check that joint obligations remain stated on the same
scope is retained as a **hypothesis — untested**. [S §3.4]

## The comparison view

**Sourced recommendation:** fix a common frame before comparing [DR §3.1;
S §7.2]; H2 uses the loop's frame with no score. Candidates are columns;
scenarios and obligation ids are rows. Mark:

- the retained selection, any supported incumbent and the fixed campaign
  reference, flagging unvalidated evidence;
- for existing systems, the migration baseline on improvement rows and the
  operational base with actual exposure on recovery rows;
- missing evidence as **unknown**, never a favourable blank; a row introduced
  by one candidate stays visible for all;
- cumulative investment, ceilings and spend snapshot beside the rows;
- the two verdicts, required-comparison completeness and carried gaps as
  separate results; preference with its row witnesses; owner preference and
  acceptances apart from evidence.

Where a split or merge changes component identities, give an explicit
correspondence to stable responsibilities and obligations instead of forcing
equal box counts. Layout must carry no unstated meaning; a decorative arrow
diff is not an obligation delta.

Every verdict-relevant extraction rule, scope, exclusion, history window,
mapping and tool configuration belongs to the frame revision and applies
identically to baseline and candidates. Unavailable equivalent evidence is a
gap, not permission to change exclusions. A configuration change needs
non-producer adjudication, a frame revision and rejudgement.

## Local-obligation check for coordination assumptions

For **any** scoped obligation with ordering, delivery, participant-knowledge,
concurrent-writer or partial-failure assumptions, run this check whether or
not a coordination diagram exists; a textual projection suffices. Where none
applies, record a scoped reason. **New synthesis** adapting H4; its manual form
is **untested**. [DR §4.1–4.3; S §7.3]

1. Project events and actions onto each participant: local inputs and state,
   observations, decision guards, outputs, effects. Name how each participant
   learns what it needs for a choice.
2. Match every send and receive, assumption and guarantee against the actual
   peer or environment; name order, delivery, failure, retry, progress and
   resource assumptions.
3. Compose the local obligations. Try admissible interleavings and declared
   failures; look for behaviour the global story omitted and required
   behaviour no local party can produce. A party needing unobservable remote
   state marks missing coordination.
4. Record the result and remaining cases (worked, with its obligation table:
   the contrasting case in `example-from-a-brief.md`). Ask `choosing-design-checks-and-implementing-from-checked-models` for a
   probe if an unresolved property warrants one; otherwise keep the
   uncertainty. A plausible story is not a proof.

When a focused model is used, link view and contract claims to its entities
and predicates, map counterexamples back, and record abstraction, bounds and
unchecked obligations. State-space size does not measure proof cost; a green
model establishes neither implementation conformance nor this method's value.

## Derived or declared, and conformance

**New synthesis** adopting H5/H9 with limits [DR §4.4; S §7.4, §7.6]; better
drift detection is a **hypothesis — untested**.

| Class | Authority and update | Check before relying on it |
|---|---|---|
| Derived | Named source revisions and extraction rule; regenerate, never hand-edit | Input identity and freshness; extraction gaps; changed inputs invalidate the check |
| Declared | A proposal or decision with owner, obligation ids and revision; edit the decision, then reconcile views | Before code, replay scenarios and cross-view correspondence; once code exists, check conformance at named seams against the judged revision |

Rendering diagram text to an image is only a rendering. Conformance separates
four cases: observed and allowed; observed but unexpected; declared
**required** but unevidenced; declared **permitted** but unobserved (not
automatically a defect). Missing instrumentation is not evidence of absence.
Check that the extraction or conformance instrument rejects a deliberate
discrepancy before trusting its clean result.

Protect every verdict-relevant view, contract, model and configuration from
the transformation being judged. Rewriting or reclassifying a declaration after
observing the implementation creates a **candidate revision**, not
retrospective conformance. For existing systems reuse the oracle controls in
`existing-system.md`.

## Checking an explanation

**New synthesis** adopting H6–H8; benefits are **hypotheses — untested**.
[S §7.5–7.6; DR §5]

- Give agents explicit textual relation data alongside any image: stable ids,
  types, direction, obligation and evidence links. Names, proximity and colour
  are not relations. That models read relations worst in rendered images, and
  that generated views get components right but relations wrong, is
  **evidence** on the failure; that these remedies fix it is untested.
- Before presenting an agent-made view as checked, check each agent-authored
  element and relation against its declaration or extracted evidence (type,
  direction, scope, obligation), then run reverse coverage. For tool-extracted
  facts, validate the extraction instead of re-counting every edge.
- For a consequential explanation, a non-author reader replays a fixed change
  or failure scenario and reconstructs the responsible parts, needed knowledge
  and joint obligations; compare with the contracts and coverage map. Author
  self-replay is not independent. Without such a reader, label explanation
  usefulness **unassessed**.

Fidelity has two checks: are displayed claims supported, and does the
explanation omit something the composition needs? Fluent prose, shorter text
or a favourable self-rating establish neither.

## Ownership

This reference owns decomposition comparison frames, obligation overlays,
correspondence, freshness and scoped replay. `grove-design` keeps generic
question, abstraction and notation choice, meaning checks and presentation.
`choosing-design-checks-and-implementing-from-checked-models` selects and runs probes. `designing-code-structure-and-interfaces` keeps local
interface reasoning. Migration and preservation records belong to
`existing-system.md`; views only project them.
