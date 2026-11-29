---
id: collapse-layers-in-the-implementation
substantive-revision: 2
title: Collapse layers in the implementation, keep them in the specification (layer fusion, fast path)
kind: inverse
entanglements: [over-split]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [integrated layer processing, layer fusion, fused fast path, fuse protocol layers, collapse layers]
conditional: [transition]
---

# Collapse layers in the implementation, keep them in the specification

Adapted from row C71 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK9.7. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

A stack of layers is specified as layers: each has a stated contract and hides
a decision of its own, and each is tested and reasoned about as a layer. The
layered implementation is a straight composition of them, and crossing each
boundary costs something on a path that matters: a copy, another pass over the
same data, a context switch, an extra round trip. The move fuses the layers'
code on that path only, into one implementation that has to behave as the
layered composition does, and leaves the layers in the specification. The
layered form stays as the reference that the fused code answers to. It differs
from [merging units that change together](entry-merge-units-that-change-together.md)
in what it keeps: that merge removes the boundary, and this move keeps the
boundary everywhere except in the running code of one path. What it must be
shown to preserve is the layered composition's behaviour, and its trigger is a
measured cost, not a shared decision.

The evidence is one survey's corpus of measured and reported protocol-stack
work by several independent groups. It cuts against the move as much as for it:
the best-known gain fell when measured on a full stack, and the formal way of
collapsing layers took more work than doing it by hand.

## Selection

**Entanglement.** An invented log-shipping agent is specified as three stages:
framing, compression and encryption, each with its own contract and tests. The
running agent passes every record through all three, and each stage copies the
record into its own buffer and makes its own pass over the bytes. On the
agent's target rate, profiling shows that the copies and passes, and not the
compression or the encryption themselves, take the largest share of the CPU. The
stages' contracts are worth keeping: they are what the tests and the
maintainers reason from. The crossings are the cost.

### Route: over-split

**Choose when:** Two or more layers, each with a specified interface and a
decision of its own, are implemented as separate stages, and the crossings
between them cost measurably on the path that matters: copies, repeated passes
over the same data, context switches or extra round trips. The specification's
layers stay, each still specified, tested and reasoned about as a layer, and the
fused implementation is required to behave as the layered composition does.
Check [the preconditions](#conditions), especially the measured-cost and
equivalence conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move, its cost and its failure statements are DM C71 (Clark &
Tennenhouse 1990; Braun & Diot 1995; Liu et al. 1999; Langley et al. 2017, via
DM-A §4.2 and row 63). Requiring a measured crossing cost as the trigger, and
requiring that the specified layering and its layered reference stay, are
synthesis, from the row's failure column: gains smaller than claimed, and more
engineering work.

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the `over-split` question asks whether the current units
share one changeable decision or invariant. The layers do not: each keeps a
decision of its own, which is why the specification keeps it. What the units
share is the cost of the crossing, a machine cost of the boundary itself, and
the move is confined to the implementation. Where the layers do share a decision,
a layer boundary in the specification has no support and the precondition that
keeps it fails; the `yes` stream's merge entries apply instead. The move is
therefore offered under `no` only. Reading the machine cost of a crossing as an
`over-split` fact is the synthesis's placement of C71 under EK9, not a
discovered property.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The layers are already separate and stay separate in
the specification. Only their implementation on one path is fused, so nothing
now under one owner is separated from it, and the current-unit regroup
counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `over-split`: profiling of the real workload shows a large share of a hot
  path's time or CPU spent crossing layer boundaries, in copies, repeated
  passes, context switches or extra round trips (Clark 1982 called modularity
  "one of the chief villains in attempting to obtain good performance"; Clark
  1985 wrote that "realizing a layer as a process can be a very bad idea", both
  via DM-A §4.2).
- `over-split`: successive layers each make their own pass over the same data or
  state, and the passes could be made together (Clark & Tennenhouse 1990, via
  DM-A §4.2).
- `over-split`: a latency target is missed and the layered composition is named
  as the cause, as QUIC's stated motive for collapsing the HTTPS stack
  (Langley et al. 2017, via DM-A §4.2).

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The layers and their interfaces are specified, and the specification stays the reference | Well-formedness | Point to each layer's contract, as text or as tests. If the layers exist only as code structure and no layer has a stated contract, there is no layered specification to keep, and the question is [merging units](entry-merge-units-that-change-together.md), or stating the contracts first |
| The crossing cost is measured on the real workload and is a material share of the budget | Quality | Profile the path that matters and record the share and the budget. A projected gain is not a measurement: the best-known gain fell "to 10-20% in contrast to the 50% gain achieved for simple loop experiments" when measured on a full stack (Braun & Diot 1995, via DM-A §4.2). Where the only support is that dispatch or layers look slow, see the merge entry's performance-only case |
| The fused code can be shown to behave as the layered composition does: the same outputs and errors on the same inputs, in the same order, under the same overload and failure | Preservation | Run the layered implementation as the reference beside the fused one on recorded inputs, and compare, including error and overload behaviour. Where the stack is small enough and formal tools exist, prove the equivalence; the source reports that "Significantly more work is required to optimize one protocol stack using our formal framework than to do so by hand" (Liu et al. 1999, via DM-A §4.2) |
| Each layer's decision has a named place in the fused code | Quality | Keep a map from each fused fragment to the layer decision it implements, so that a change to that decision has a place to land. Without one, the fused path drifts from the layers. The map is this entry's condition, not a source claim |
| The engineering effort of the fused path, and of keeping it in step, is affordable against the measured gain | Quality | Estimate the work of writing, checking and maintaining the fused path. The sources report more work (Liu et al. 1999) and more server CPU in one case (Langley et al. 2017) |
| The layers' owners accept the fused path, and its owner is named | Authority | Name who keeps the fused path in step with each layer, and who may retire it. The layered implementation stays supported as the reference and the fallback |

**Contraindications and alternatives.** If the measured gain is small, keep the
layers as they are: that is the baseline, and the source's own correction of the
larger claim. If a layer only duplicates a function that the end points must
complete anyway, move the function to the end points and let the layer's version
go: [place the function at the end points](entry-place-a-function-at-the-end-points.md).
Saltzer, Reed & Clark's own wording is that such low-level mechanisms "are
justified only as performance enhancements" (via DM-A §3.4). If the layers
change together, or one only forwards to the next, those are tests for
[merging them](entry-merge-units-that-change-together.md), which removes the
boundary in the specification too, and that entry's whole predicate decides:
at least one of its two-sided tests met by a recorded observation or a stated
scenario, the reason the layers were separated no longer holding, with no
isolation, trust, scaling or independent-ownership need keeping them apart, no
other consumer depending on them staying apart, and a merged unit that joins
no larger coupled cluster. Changing together or forwarding does not show that
the specification's boundary has no reason, so where that predicate is not
shown to hold this move keeps the boundary. If the units are separately deployed and the cost is the
deployment boundary, [consolidate the
deployment](entry-consolidate-deployment-keep-the-logical-boundary.md) and keep
the interfaces. If the fusion is of two functions that belong at different
levels, the levels exist on purpose and [building on the simpler
mechanism](entry-build-on-the-simpler-mechanism.md) already names a fused fast
path beside the levels, one that must agree with them.

**Near miss.** An invented message pipeline has decode, validate and route
stages, each specified, and a designer fuses them into one function because
layers cost performance. But no one has profiled it, and when it is profiled the
three stages take three per cent of a request's time, because the database call
dominates. It looks like the entanglement: layers with crossings. The
distinguishing fact is the measured-cost condition: the crossing cost is not a
material share of the budget. Keep the stages and record the measurement.

**Forces.** The fused path removes the crossings and keeps the layers as the
thing that is specified, tested and reasoned about. The price is what the
sources name: more engineering work, and gains that were smaller than the first
claims (DM C71). The fused path is also code that must agree with the layers for
as long as it exists, so the layered specification describes the running code
only while the equivalence check holds. The evidence is protocol-stack work;
whether it transfers to other layered systems is not established.

## Application

1. State each layer's contract as it stands and choose the path to fuse: the
   measured hot path only, not the whole stack.
2. Record the measured crossing cost and the budget it must meet.
3. Keep the layered implementation as the reference and the fallback, and write
   the fused path beside it, not in place of it.
4. Map each fused fragment to the layer decision it implements.
5. Compare the fused path with the layered composition on recorded inputs,
   including errors, order and overload, and make the comparison part of the
   layers' own test run.
6. Send only the inputs the fused path was checked for to it, and everything
   else through the layers.
7. Record the measured gain and the maintenance cost, and the observation that
   would retire the fused path: the gain lost, or the cost of keeping it in
   step exceeding the gain.

**Transition (conditional field).** Callers and peers depend on the layered
composition's behaviour, through its interface or on the wire, and it does not
change. Run the fused path in shadow on the same inputs, comparing outputs and
errors, before it serves any request, and keep the layered path selectable per
class of request until the comparison has held through one full release. The
supported stopping states are the layers only, and the fused path beside the
layered reference. The layered implementation is not retired, because it is the
specification's executable form and the check's oracle.

## Result

**Contracts.** Each layer keeps its specified contract. The fused path
implements the composition of those contracts for the inputs it is checked for,
and its owner keeps the map from its fragments to the layers' decisions. The
layered implementation remains the reference, and serves every input the fused
path does not.

**Preserved obligations.** Preserve the composition's observable behaviour and
each layer's contract.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Each layer's contract as the specification | Retained unchanged; the layered form is the reference | The layers' own tests against the layered path |
| The composition's observable behaviour | Retained, now provided by the fused path for its inputs | The same inputs through both paths: outputs, errors, order, overload |
| Each layer's hidden decision | Retained with its owner, implemented in the fused path through the map | A change to a layer's decision has a mapped fused fragment |
| Boundary crossings on the fused path | Removed for that path | The measured share, against the recorded budget |
| Independent replacement of one layer | Dropped on the fused path: replacing a layer means regenerating or rewriting its fragments; the layered path serves meanwhile | The fallback is exercised when a layer changes |
| Keep the fused path in step with the layers | Introduced for the fused path's owner | The comparison runs in every test run |

**Costs and failure modes.** More engineering work than the layered form. A
gain that is smaller than projected (Braun & Diot). A second implementation
whose agreement with the layers is a standing obligation: if it drifts, the
per-layer reasoning no longer describes the code that runs. Where a layer
changes, the fused path must change too. In the one reported case that states a
price, latency improved at 2–3.5 times the server CPU (Langley et al. 2017, via
DM-A §4.2); the survey does not attribute that ratio to fusion alone.

## Check and recovery

Check **preservation** by running the layered and fused paths on the same
recorded inputs, including errors, order and overload, before the fused path
serves anything, and again in every test run after. These are proposed checks,
not results.

Check **improvement** by re-measuring the fused path on the real workload: does
the crossing cost now meet the recorded budget? Falsifiers include a gain below
the recorded threshold, a fused fragment that nobody can map to a layer decision,
a layer change that landed in the layered path only, and a comparison input on
which the paths differ. A fused path that meets the budget only for inputs the
workload rarely sends has not gained.

**Inverse/recovery.** Route the path back through the layered implementation and
delete the fused one. Recovery is safe for as long as the layered path is
maintained and run, which this entry requires.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Merge units that change together](entry-merge-units-that-change-together.md) | The layers change together or one only forwards to the next, which are signals for comparing the merge, which removes the specification's boundary too; that entry's whole predicate decides, and where it is not shown to hold this move keeps the boundary |
| `alternative-to` | [Consolidate deployment, keep the logical boundary](entry-consolidate-deployment-keep-the-logical-boundary.md) | The cost is the deployment boundary between separately deployed units, not the crossing between layers of one implementation |
| `alternative-to` | [Place a function at the end points](entry-place-a-function-at-the-end-points.md) | A layer duplicates a function the end points must complete anyway, so the layer's version can be dropped instead of fused |
| `composes-with` | [Build the more powerful mechanism on the simpler one](entry-build-on-the-simpler-mechanism.md) | The levels exist on purpose, and a fused fast path beside them must agree with them |
| `alternative-to` | Baseline: leave as is | The measured crossing cost is small, or the fused path's upkeep exceeds its gain |

## Evidence

**Origin.** Adapted from the combined research's C71 transformation. The
routing predicate, the measured-cost, equivalence and map conditions,
preconditions, near miss, cases and field structure are our synthesis. They are
not quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Layering was blamed for protocol performance: "this RFC will argue that modularity is one of the chief villains in attempting to obtain good performance", and "realizing a layer as a process can be a very bad idea" | DM-A §4.2 reports Clark 1982 (RFC 817, R/A) and Clark 1985 (R) |
| Integrated layer processing was proposed as the remedy, with gains up to 50% in simple loop experiments; measured on a full stack, the gain fell "to 10-20% in contrast to the 50% gain achieved for simple loop experiments" | DM-A §4.2 reports Clark & Tennenhouse 1990 and Braun & Diot 1995 (X/M); DM-A §11's disagreement table records "Full-stack measurement favours the smaller figure" (the survey's reading of what settles it) |
| A formal layer-collapsing framework cut send overhead from 13 µs to 2 µs, and "Significantly more work is required to optimize one protocol stack using our formal framework than to do so by hand" | DM-A §4.2 reports Liu et al. 1999 (M) |
| QUIC collapsed the HTTPS stack because "layering enables modularity but often at the cost of performance", and improved latency at 2–3.5 times the server CPU | DM-A §4.2 reports Langley et al. 2017 (M). The survey states the motive and the cost only, and does not say whether a layered form was kept as a specification, so it is not treated here as a case of that part of the move |
| Implementations collapse layers for performance while layering remains the specification, and integrated layer processing gained less than claimed | DM-A §4.5 (R, M). The survey's protocol-layering row |
| The move rests on one survey's corpus | DM's grade for C71 is "A only" (X/M, R). The authors are independent groups, but only one underlying survey read them, and none is a comparison against a control on a system other than a protocol stack |
| The efficiency exception at its primary: code may be assembled differently from its modules, at a cost to how clear the separation is in that code | Parnas: "To achieve an efficient implementation we must abandon the assumption that a module is one or more subroutines", with "a tool by means of which programs may be written as if the functions were subroutines, but assembled by whatever implementation is appropriate.", and the limit "If such a technique is used, the separation between modules may not be clear in the final code." ("Efficiency and Implementation"; full). Via the catalogue-forces register, CF-71 (A). Supports the mechanism, an implementation assembled for efficiency that answers to the modular design, by an argument from outside protocol stacks; it does not establish transfer. The limit supports the cost that the per-layer reasoning may stop describing the code that runs. The map precondition remains this entry's own condition, since the source does not say how its tool relates the assembled code to the modules. Parnas's observation, how often control passes between modules, bears on the crossings the measured-cost signal names, not on their measurement |
| The measured-cost, equivalence and map conditions, the log-shipping and message-pipeline cases and the `no` routing answer | New synthesis from the sources' failure statements |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.9 row C71; the underlying survey
`docs/research/decomposition-moves-a.md` §3.4 (the end-to-end argument), §4.2
(protocol stacks, Clark, Braun & Diot, Liu et al., Langley et al.), §4.5
(the protocol-layering row), §11's disagreement table and row 63 of its move
table. Access is survey-mediated, not a fresh primary-source read. No primary
text is quoted beyond short phrases the survey quotes.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-71
and §1. Access was full for Parnas's 1972 paper. The quotations are the
register's. ACM's notice permits non-profit republication with reference, and
nothing here adapts the paper's wording. The register's other CF-71 sources
bear on the deployment entry, on another slice's candidate or on no field;
its disposition lists them.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The protocol-stack measurements remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-boundary-consolidation-k167`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted**: author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; the `no` answer
follows because the layers share no decision and the trigger is the crossing
cost; it is admitted where the merge entry's performance-only case is not
because this move keeps the layered specification and carries measured support
and measured counter-evidence; the message-pipeline near miss tests the
measured-cost condition (quality), distinct from the contrast's equivalence
condition (preservation). The evidence register holds the record. Revision 2's
author and admitter is the maintenance session `merge-hides-nothing-k577`, a
child of `merge-inverse-whole-predicate-k242`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf;
it remains self-admitted.

**Revision record.** Substantive revision 1, the first admitted text.
Substantive revision 2, by `merge-hides-nothing-k577` under
`merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material:
the contraindication and the `alternative-to` row to merging said that where
the layers change together or one only forwards to the next the boundary hides
nothing and merging removes it, or that the specification's boundary can go
too. Each now takes those facts as signals, lists merging's whole predicate in
the contraindication and hands the row to it, and says that where the
predicate is not shown to hold this move keeps the boundary. The opening, the
well-formedness cell that names merging as the question, the performance-only
pointer, routes, preconditions, near miss and other relations were read and
left, and no quotation was added. Revision 1 had no recorded application, so
no exposure is carried. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `forces-over-split-k263` merged Parnas's strand of the
catalogue-forces register's CF-71 as evidence for the mechanism and its cost,
with no alias. No claim changed.

**Agent premise.** The crossing costs are machine costs: DM-A's premise audit
lists performance and distribution costs as unchanged by who writes the code
(DM-A §5.8). What agents may change is the price of writing the fused path and
the equivalence harness, which is a hypothesis for the trials. The move spans
files, and the survey's two abstract-only agent-refactoring results (Gautam et
al. 2025; Liu et al. 2024, a different paper from the 1999 work above) report
that cross-file moves stay risky and need staging (DM-A §5.8). The layered
reference is what makes each step checkable.

## Examples

**Invented positive case.** In the log-shipping agent above, profiling on a
production sample shows that the copies and passes between the three stages,
not the stages' own work, take the largest share of the CPU, and the agent
misses its budget at the target rate. The three stages' contracts are stated
and tested. Write a single-pass path for the common record size beside the
layered path, keep the layered path for oversize records and as the reference,
map each fused fragment to the stage decision it implements, and run both paths
on recorded traffic in every test run. The agent meets its budget in the check,
and a later change to the framing rule has a mapped fragment to change.

**Invented contrast.** An invented image pipeline has resize, watermark and
encode stages, and a designer fuses them to save a copy. The layered version
streams tiles between the stages and applies backpressure; the fused version
buffers whole images. Under memory pressure the two behave differently: the
layered one slows down and the fused one runs out of memory. Unlike the near
miss, the crossing cost was measured and is large. The equivalence condition
fails instead: the fused path does not behave as the layered composition does
under overload. Fuse only the steps that keep the streaming behaviour, or keep
the layers.
