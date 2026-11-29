---
id: make-updates-commute
substantive-revision: 2
title: Make updates commute (commuting deltas; associative, commutative combiners)
kind: re-conception
entanglements: [step-coordination]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [rewrite overwrites as commuting deltas, operation-centric updates, use associative commutative combiners, commutative and associative reduce]
conditional: [transition, requirement]
---

# Make updates commute

Adapted from rows C24 and C27 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries them together as row EK3.2. The cases below are invented; they are
neither executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

Concurrent updates to shared data must be applied in one order, because each
update overwrites the value or folds into an order-dependent result. The move
restates each update as a change that gives the same result in any order. It
has two deliveries of one guarantee:

- **Deltas in place of overwrites.** "WRITES to a database are not
  commutative! … operation-centric work can be made commutative (with the
  right operations and the right semantics)" (Helland & Campbell 2009, via
  DM-A §2.2). A balance set to a new value becomes a debit or credit applied
  to it.
- **Associative, commutative combiners.** An aggregate folded in arrival order
  becomes one combined by a function that is "commutative and associative", as
  MapReduce requires of its combiners (Dean & Ghemawat 2004, via DM-A §2.2), so
  the computation can be partitioned and its parts combined in any grouping.

Either way the resulting contract is the same: units apply updates in any
order and reach one result. Commuting keeps the result, not every invariant
over it; a bound such as "the balance never goes negative" needs its own
argument ([Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md)).

Where no published read promised the agreed current value, or a read that did
keeps an agreed path, and the overwrite form that writers use was never
published or stays offered, the move keeps every promise. Where a published
read promised the agreed current value, the move stops delivering it, whether
or not any known reader would notice the lag; and where the move retires a
published overwrite form, it drops that form whoever has moved off it.
Publication and the current reader and writer inventory are different facts.
Either branch earns no preservation credit and proceeds only once its
[requirement change](#requirement-change) record is complete.

## Selection

**Entanglement.** An invented loyalty-points service runs in three regions.
Each purchase reads a member's points, adds to them and writes the total back,
so the regions must agree on the order of writes to each member, and a region
that cannot reach the others stops awarding points.

### Route: step-coordination

**Choose when:** Updates to shared data are ordered across units only because
each overwrites the value or folds in order; the promise callers rely on is
the combined result, not the order of the updates; each update can be
restated as a change whose application in any order gives the same result;
and no listed invariant over the result is broken by applying the changes
without agreement. Check [the preconditions](#conditions), especially the
restatement condition and the invariant-table condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. Deltas in place of overwrites are DM C24 (Helland & Campbell 2009); the
combiner requirement is DM C27 (Dean & Ghemawat 2004).

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering is required by the external promise. The move applies where it is
not: the promise is the result, and the order was needed only because the
updates did not commute. Where the promise names the order, such as a history
consumers read in sequence, commuting the updates would drop it, and the
yes-stream entries apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The units that accept updates keep them; the move
changes the form of each update so that the units need not agree on an order.
Nothing is separated from its current owner, so the current-unit regroup
counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

**Signals:**

- `step-coordination`: concurrent writers read a value, compute a new one and
  write it back, and lost updates or retries on conflict appear under load.
- `step-coordination`: an aggregation must run on one node, or in arrival
  order, although its inputs arrive at many.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each update can be restated as a change whose meaning is independent of when it is applied, such as an increment, a set insertion or a combine step | Well-formedness | Write each change. "The domain's semantics must allow it" (DM C24): an update whose meaning is "set to this value" has no commuting form |
| Any two changes, applied in either order, give the same result; for a combiner, any grouping gives the same result | Well-formedness | Argue or test commutativity and associativity for every pair of change types |
| Each operation–invariant pair over the result is confluent in a complete invariant table | Preservation | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) supplies the table. A bound on the result is not kept by commuting alone |
| Each change is applied once, or applying it again changes nothing | Preservation | Name each change's identity or make it idempotent; side effects "must be atomic and idempotent" (DM C27) |
| Each published read promised no more than a unit's result before other units' changes arrive, or keeps an agreed path | Preservation | Name each read and read its published contract for the freshness it promised, not whether its known readers would notice the lag; a read that promised the agreed current value takes the [requirement change](#requirement-change) branch whoever reads it |
| The coordination removed fails a named requirement, such as availability or throughput | Quality | Name the bound. Without one, the restatement costs its change types and buys nothing |
| Serving reads before changes have merged, and retiring a published overwrite form, are authorised | Authority | Where a published read promised the agreed current value, or the overwrite form was published, the owner decides even when no known reader or writer is affected, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** If an update cannot be restated so
that it commutes, it "stays coordinated" (DM C24): keep its coordination, or
[split it into a generator and a shadow operation](entry-split-into-generator-and-shadow-operations.md), which leaves a
coordinated residue. If the result carries a numeric bound, [split the bound
into shares](entry-split-a-numeric-bound-into-shares.md) or coordinate the operations that approach it. If the
data is replicated and needs merge rules for richer structures than counters
and sets, use [a convergent replicated data type](entry-use-a-convergent-replicated-data-type.md).
If one context can carry every update, [give each datum a single
writer](entry-single-writer.md) instead. A commuting restriction also
"restricts which algorithms fit" (DM C27): an order-dependent aggregate, such
as a median over a stream, has no such combiner and stays in one place.

**Near miss.** An invented document service stores each document's title, and
concurrent edits overwrite it. A designer proposes restating edits as deltas.
It looks like the entanglement: concurrent writers race on one value. But a
title has no commuting change: two users setting two different titles cannot
both win in any order. The distinguishing fact is the restatement condition,
so the move is unavailable, and a stated conflict rule or coordination
remains.

**Forces.** Updates that commute need no agreement on order, so replicas and
partitions can apply them independently, and an aggregation can be split
across workers (DM C24, C27). The costs are domain changes that must mean the
same in any order, a restriction on which computations fit, idempotent
application, reads that lag, and invariants over the result that commuting
does not keep. The surveyed support is one argument essay (Helland & Campbell
2009) and one experience report (Dean & Ghemawat 2004), both from DM-A only;
the limits are the sources' and the survey's, with no reported failure case.

## Application

1. Name the shared data, its updates and the units that apply them, and which
   reads and which overwrite forms are published.
2. Restate each update as a change: a delta, an insertion or a combine step.
3. Check commutativity, and associativity for a combiner, for every pair of
   change types.
4. Add each operation to the invariant table and confirm every pair is
   confluent; give any other pair its coordination.
5. Give each change an identity or make it idempotent.
6. Move one update type at a time to the commuting form; replay concurrent
   scenarios in several orders and compare results.
7. Remove the ordering once no update of the data overwrites it. Retire a
   published overwrite form only as the requirement record drops it.

**Transition (conditional field).** Where stored data holds only the current
value, keep it as the starting value to which changes apply. Where writers
outside the change still overwrite, keep the ordering until they send changes;
an overwrite interleaved with deltas loses them. The end condition says when
the owner of a published overwrite form may retire it, never whether a record is
owed, since retiring it drops the form whoever has moved. Published reads keep
an agreed read until the lagging-read branch's requirement record is complete.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on two branches. The
lagging-read branch: a published read promised the agreed current value, and a
unit now serves it before other units' changes have arrived. The overwrite-form
branch: the move retires a published overwrite form, a set-to-this-value
operation or write access, once writers send changes instead. Each is mandatory
even when every known reader or writer is inside the change or none is known,
and even when every reader known would tolerate the lag, since the promise was
published whoever currently uses it or notices. Where the read never promised
the agreed value, keeps an agreed path, or the overwrite form was never
published, record that finding for that element instead and leave the rest
empty. Keep the record with the campaign's requirement record, apart from the
decomposition work, so that the lag and a lost overwrite form do not pass for a
simplification.

- **Current promise:** the published read and its agreement; the published
  overwrite form and what it guarantees.
- **Proposed revision:** the read returns the serving unit's result, which may
  lack changes still in transit; the overwrite form is named as dropped where
  it is retired.
- **Classification:** whether the agreed value, and the overwrite form, are each
  a required user outcome, an external compatibility constraint, an incidental
  choice or a proposed revision (DM C58), with the evidence. A still-published
  read promise or overwrite form needs its contract owner's decision even if
  labelled an incidental choice. Only an evidenced never-published incidental
  choice, or an authorised revision, lets this branch proceed. A never-published
  outcome the data was owed to deliver still needs its accounting and its
  owner's approval for a drop.
- **Affected consumers:** each reader that relied on the agreed value and each
  writer that overwrites, and whether the merged result or a change meets its
  need; also any whose use the inventory cannot see, or the finding that none is
  known, which does not retract the promise.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** serve that read through an agreed
  path; keep the overwrite form offered, where an update can be implemented as
  a change that preserves what the overwrite guaranteed; or leave the design as
  it is.

## Result

**Contracts.** Each update is a change whose result is independent of order
(and of grouping, for a combiner). Units apply changes as they arrive and
reach the same result once they have the same changes. Invariants over the
result are kept by the confluence argument or by coordination, not by
commuting. Where a published read or overwrite form was dropped, the
requirement record names it and who authorised it.

**Preserved obligations.** Preserve the combined result, each listed
invariant, and every published read and overwrite form unless its drop is
authorised.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Apply updates in one agreed order | Removed: changes commute | Concurrent scenarios replayed in several orders give one result |
| Keep each listed invariant over the result | Kept by the confluence table's argument or by coordination for the pairs that need it | The table, per pair |
| Apply each change once | Created, with the unit that applies changes: identities or idempotent changes | Replayed duplicates change nothing |
| Restrict computations to those with a commuting form | Created, with the designer | Each change type's argument |
| Read the agreed current value | Where no published read promised it, nothing is owed. Where a published read promised it, kept through an agreed read, or dropped on the lagging-read branch, on the owner's recorded authorisation, with no preservation credit, whoever reads it | The published read contracts and the requirement record, then the reader inventory |
| Offer the published overwrite form | Kept while it stays offered; retired only as dropped on the overwrite-form branch, on the owner's recorded authorisation, with no preservation credit, whoever has moved off it | The published overwrite forms and the requirement record, then the writer inventory |

**Costs and failure modes.** Change types that the domain must accept;
restricted algorithms; idempotence; lagging reads. The move fails where an
update's meaning is "set to this value", where an invariant over the result is
missed, where a duplicated or lost change silently alters the result, and where
a published read promised the agreed value or an overwrite form was published
and the move drops it with no recorded decision, whether or not a consumer
noticed.

## Check and recovery

Check **preservation** by applying the same set of changes in several orders
and groupings and comparing the result with the ordered design's, and by
replaying the invariant table's scenarios. These are proposed checks, not
results.

Check **improvement** with one recorded change: cut one unit off, let it
accept changes, then reconnect it. Do all units reach the ordered design's
result with no conflict to resolve? Falsifiers include an overwrite still
reaching the data, a result that depends on arrival order, a bound on the
result found broken after a merge, a published read that promised the agreed
value and is served a lagging one with no requirement record because no reader
is known to notice, and a published overwrite form retired once writers had
moved, with no record.

**Inverse/recovery.** Restore the ordering and apply overwrites again. Changes
already applied are kept in the value they produced. A dropped agreed read or
overwrite form returns only as a new offer under its owner's decision; the
requirement record stays.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `requires` | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) | The rewritten operations must be confluent with every listed invariant; commuting keeps the result, not a bound over it |
| `alternative-to` | [Use a convergent replicated data type](entry-use-a-convergent-replicated-data-type.md) | The data is replicated and needs merge rules for richer structures, with one convergence argument reused |
| `alternative-to` | [Give each datum a single writer](entry-single-writer.md) | One context can carry every update, and readers need the current value |
| `alternative-to` | [Split into generator and shadow operations](entry-split-into-generator-and-shadow-operations.md) | An update cannot commute as stated, but a side-effect-free computation can produce a commuting change |
| `alternative-to` | [Split a numeric bound into shares](entry-split-a-numeric-bound-into-shares.md) | The result carries a numeric bound that concurrent changes could cross |
| `alternative-to` | Baseline: leave as is | The ordering fails no requirement |

## Evidence

**Origin.** Adapted from the combined research's C24 and C27 transformations,
merged because both deliver one guarantee: a result independent of the order
of updates. The routing predicate, preconditions, near miss, cases and field
structure are our synthesis. They are not quotations or claims that the cited
authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| Overwrites can be restated as commuting operations, given the right operations and semantics | DM C24 and DM-A row 21: Helland & Campbell 2009 (A), quoted in DM-A §2.2. DM C24 also cites Li et al. 2012 (X), whose measured result belongs to the generator-and-shadow move. One survey's corpus (A only) |
| Combiners must be commutative and associative; side effects atomic and idempotent; algorithms restricted | DM C27 and DM-A row 24: Dean & Ghemawat 2004 (R), quoted in DM-A §2.2. One survey's corpus (A only) |
| Non-commuting operations stay coordinated | DM C24's cost column |
| Commuting updates alone do not keep every business constraint | DM-B M14 and its tension paragraph, via DM C39 |
| Restating an overwrite as a delta gives up the overwrite's idempotence, so the restatement creates the apply-once obligation | The catalogue-coordination register infers, against this entry, that a message carrying an absolute value makes its handler idempotent and does not commute, while a delta commutes and is not idempotent (its §4.12 and CC-30, which it calls a conflict in part). Its record gives Richardson's case in its own words: an event carrying the current balance is idempotent, and one carrying only the debit is not; Richardson's "Whether or not a message handler is naturally idempotent depends on the details of the business logic." is the record's quotation of his post (A). Evidence for the apply-once precondition and the created "Apply each change once" row, which already ask for each change's identity or its idempotence, and no more: by our reading this entry records the obligation that the conflict names. Where the absolute value stays and is repeated without a key, the consequence is [put distribution in the interface](entry-put-distribution-in-the-interface.md)'s, whose alternative of stating that an operation is safe to repeat is narrowed for it. No precondition, cost or relation is added here |
| The routing answer, near miss, boundary effect, the lagging-read and overwrite-form branches, and their keying on what was published rather than on what known readers tolerate | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.4 rows C24 and C27;
`docs/research/decomposition-moves-a.md` rows 21 and 24 (§7.4) and §2.2's
"Algorithms and operations" paragraph quoting Helland & Campbell 2009 and Dean
& Ghemawat 2004; and `docs/research/decomposition-moves-b.md` row M14 and its
tension paragraph on coordination avoidance. Access is survey-mediated, not a
fresh primary-source read. Short quotations are the surveys' quotations of
their sources.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-30 and its §4.12. Access was full for Richardson's page and post, which are
summarise-only; the quotation is the register's, which it checked against
its saved source texts, and the case is paraphrased. The evidence register's
disposition for CC-30 lists the rest.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-coordination-avoidance-k151`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Author and admitter of revision 2: the maintenance
session `publication-scoping-consistency-reads-k551`, acting under the
repository owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Independence: **self-admitted** — each revision's
author and admitter are one session, so admission supplies no independent
support.
Rationale: the full entry was read against the entry form; `step-coordination`
answers `no` because the ordering existed only for non-commuting updates, not
for the promise; the document-title near miss tests the restatement condition.
The evidence register holds the record.

**Revision record.** Substantive revision 2. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. Revision 2, by `publication-scoping-consistency-reads-k551`, repairs the
entry's requirement scoping under the guide's Conditional fields rule. Changed
as a material claim: the lagging-read branch no longer exempts itself when every
published read tolerates the lag, since tolerance is a fact about the known
readers and the trigger is what the published read promised; the preservation
and Authority preconditions, the opening paragraphs, the requirement paragraph
with its Classification, Affected consumers and Alternatives bullets, the
Preserved obligations, the failure modes, the falsifiers and the
Inverse/recovery paragraph follow. The incidental-label sentence is replaced by
the contract owner's decision for any still-published promise. The Transition's
end condition for writers that still overwrite said when the last had moved,
and so let a published overwrite form retire on an empty inventory; it now says
when the owner may retire the form, and a new overwrite-form branch records the
drop whoever has moved. The route, routing answer, signals, near miss, contrast,
relations and source rows are unchanged, and no quotation was added. Revision 1
had no recorded application, so no exposure is carried. Before revision 2, an
editorial change by `seed-operation-restructuring-k152` linked the now-admitted
generator-and-shadow (DM C25) and shares (DM C38) alternatives; no claim
changed. An editorial change by `coordination-receiver-and-trust-edge-k368`
recorded the catalogue-coordination register's conflict between idempotent
absolute values and commuting deltas (CC-30) as evidence for the apply-once
precondition and obligation row. No alias, precondition, cost, route or
relation was added. No claim changed in either.

**Agent premise.** Whether updates commute is a property of the operations,
not of who writes them. DM-B's row states that cheap agents expand the
alternative operations worth trying; an agent could restate and test many
candidate change types for commutativity. That is a hypothesis for the
trials; the domain's acceptance of the restated changes is not something an
agent supplies.

## Examples

**Invented positive case.** An invented event-ticket counter records how many
tickets each venue gate has scanned. Each gate sends "one more scan" rather
than the new total, and the dashboard sums the gates' counts. The counts are
the same whatever order the scans arrive in, no rule bounds them, and a gate
that loses its network keeps counting and sends its scans later. The dashboard
states that its total can lag by the gates' reporting delay. The dashboard's
published contract promises only that the total lags by that delay, and no
writer was offered an overwrite of a gate's count, so neither branch's record is
owed; a dashboard that had promised the agreed total would owe the
lagging-read record even if no viewer noticed.

**Invented contrast.** An invented gift-card service wants to apply
redemptions as debits in each region without agreement. Debits commute, unlike
the near miss's titles. The failing condition is the invariant-table
condition: "the balance never goes negative" is not confluent under concurrent
debits, so the redemptions that could cross it keep coordination, or the
balance is split into regional shares.
