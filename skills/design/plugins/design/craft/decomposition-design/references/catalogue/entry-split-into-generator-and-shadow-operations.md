---
id: split-into-generator-and-shadow-operations
substantive-revision: 3
title: Split an operation into a side-effect-free generator and a commuting shadow operation (RedBlue)
kind: re-conception
entanglements: [step-coordination]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [generator and shadow operations, RedBlue consistency, red and blue operations]
conditional: [transition, requirement]
---

# Split into generator and shadow operations

Adapted from row C25 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries it as row EK3.4. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

An operation reads shared state and then writes a result computed from it, so
units that accept it concurrently must agree on an order: the value it reads
decides what it writes. The move splits the operation in two. A
**generator** runs once, at the unit that accepted the request, reads that
unit's state, computes what should change and has no side effect. A
**shadow operation** carries that change, as a value rather than a
computation, and is applied at every unit. The source's example computes
accrued interest first and then applies it "as a deposit" (Li et al. 2012,
via DM-A §2.2).

Shadow operations that commute with every other shadow operation, and that
cannot break an invariant, need no agreement; the source calls them blue.
Those that can must still coordinate; the source calls them red. In the
source's evaluation only 2 of 29 TPC-W shadow operations "must be red", and
labelling three applications took "about one week" (Li et al. 2012, via DM-A
§2.2).

## Selection

**Entanglement.** An invented savings platform runs in two regions. A monthly
job reads each account's balance, computes interest and writes the new
balance; deposits and withdrawals run concurrently in both regions. Every one
of these operations reads and then overwrites the balance, so the regions
agree on an order for each account, and a region cut off from the other stops
paying interest and taking deposits.

### Route: step-coordination

**Choose when:** Operations on shared data are ordered across units because
each reads the current state and writes a result computed from it; the
promise callers rely on is the combined result and a set of listed
invariants, not the order of the operations; the state-dependent part of
each operation can be computed once, at the accepting unit, without side
effects; the change it produces can be carried as a value that commutes with
every other operation's change; and the published promise is met by a change
computed from the accepting unit's state. Check [the preconditions](#conditions),
especially the origin-state condition and the invariant-table condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The generator and shadow split, the red and blue labelling and the
measured cost are DM C25 (Li et al. 2012); the origin-state condition is our
synthesis from that mechanism.

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering is required by the external promise. The move applies where it is
not: the order existed because each operation computed its write from the
state it read. Once the computation happens at one unit and only its commuting
change travels, the units need no agreement on order. Operations whose
change can still break an invariant stay red, and keep their coordination;
where the promise itself names the order, the yes-stream entries apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The units that accept operations keep them. The
move splits each operation's computation from the change it produces; it
separates no responsibility from its current owner, so the current-unit
regroup counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

**Signals:**

- `step-coordination`: operations read a value, compute from it and write the
  result back, and every such operation takes a cross-unit lock or ordering
  round although most of them never conflict.
- `step-coordination`: an operation cannot be restated as a fixed delta
  because the delta depends on the current state, such as a percentage, an
  interest accrual or a price computed from a basket.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each operation's reads and computation can run at the accepting unit with no side effect | Well-formedness | Separate the computation from every write and external effect. A generator that writes, sends or charges is not side-effect-free, and the split does not apply to that part |
| Each shadow operation carries its change as a value, and any two shadow operations applied in either order give the same result | Well-formedness | Write each shadow operation and argue commutativity for every pair. A shadow operation that still overwrites does not commute |
| Each shadow operation is labelled blue or red against a complete invariant table | Preservation | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) supplies the table. A shadow operation that could break a listed invariant is red and keeps its coordination |
| The operation's promised meaning is satisfied by a change computed from the accepting unit's state, not from an agreed current state | Preservation | State each operation's intended result. Where the promise names the agreed current state, such as "10% of the final total", the [requirement change](#requirement-change) branch applies |
| Each shadow operation is applied once at each unit, or applying it again changes nothing | Preservation | Give each shadow operation an identity, or make it idempotent |
| The coordination removed fails a named requirement, such as availability or latency | Quality | Name the bound. Without one, the split costs the labelling and buys nothing |
| Changing when an operation's meaning is fixed is authorised | Authority | Where a published operation promised a result computed from the agreed current state, the owner decides, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** If each operation's change is already
independent of the state it reads, such as a fixed credit, [make updates
commute](entry-make-updates-commute.md) directly; the generator adds nothing.
If a shadow operation still overwrites, it does not commute, and the move
leaves it red. If most operations come out red, the labelling buys little:
[keep the coordination](entry-keep-the-coordination.md), or [give each datum a single
writer](entry-single-writer.md) where one context can carry the writes. If
the red operations threaten a numeric bound, [split the bound into
shares](entry-split-a-numeric-bound-into-shares.md) so that each unit can
accept them within its share.

**Near miss.** An invented checkout service applies a "10% off the final
basket" promotion. A designer proposes a generator that computes the discount
at the accepting region and a shadow operation that subtracts it everywhere.
It looks like the entanglement: the operation reads the basket and writes a
total. But items added concurrently in the other region are not in the basket
the generator read, so the applied discount is 10% of a basket that was never
final, and the promise names the final basket. The distinguishing fact is the
origin-state condition: the change's meaning must be fixed at the accepting
unit, and here it cannot be. The operation stays coordinated, or the
promotion is recomputed at a late, agreed point.

**Forces.** The split removes agreement from every operation whose change
commutes and threatens no invariant, and the source measured a "3.7x speedup"
with most operations blue (Li et al. 2012, via DM-A §2.2). The costs are the
labelling effort, shadow operations the domain must accept, an operation
meaning fixed at the accepting unit's state, idempotent application, and a
red residue that keeps coordinating. The surveyed support is one
experience-and-measurement paper (Li et al. 2012) from DM-A only, reported by
its own authors on their chosen applications; the limits are the source's and
the survey's.

## Application

1. List the operations on the shared data, and the invariants from the
   operation–invariant table.
2. For each operation, separate the reads and computation (the generator)
   from the change it produces (the shadow operation).
3. Write each shadow operation as a value: a delta, an insertion or another
   change whose result is independent of order.
4. Check commutativity for every pair of shadow operations.
5. Label each shadow operation blue or red against the invariant table; keep
   coordination for the red ones.
6. Give each shadow operation an identity or make it idempotent.
7. Move one operation at a time to the split form; replay concurrent
   scenarios in several orders and compare results and invariants.
8. Remove the ordering for blue operations once none of them overwrites.

**Transition (conditional field).** Where stored data holds only the current
value, keep it as the starting value to which shadow operations apply. Where
writers outside the change still send read-then-write operations, keep them
ordered with every operation until the last of them sends shadow operations;
an overwrite interleaved with shadow operations loses them. Readers and
callers outside the change keep the agreed-state operation until the
origin-state branch's requirement record is complete.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on two branches. On the
origin-state branch, a published operation promised a result computed from the
agreed current state, and it now computes its change from the accepting unit's
state. On the recovery branch, the split published an outcome that restoring
the ordering stops offering, such as accepting a blue operation while a unit is
disconnected, or a result that no longer waits for the other units; the
recovery withdraws that outcome whichever operations' meaning the forward move
kept. Where every published operation's meaning is satisfied by the accepting
unit's state or the operation keeps an agreed path, and no published outcome
of the split is withdrawn, record that finding instead and leave the rest
empty. Keep the record with the campaign's requirement record, apart from the
decomposition work, so that the changed meaning, or the withdrawn outcome, does
not pass for a simplification.

- **Current promise:** the published operation and the state its result is
  computed from; on recovery, each outcome the split published, such as
  acceptance during disconnection.
- **Proposed revision:** the result is computed from the accepting unit's
  state, which may lack concurrent operations; on recovery, each published
  outcome that restoring the ordering ends, named as dropped.
- **Classification:** whether the agreed-state computation is a required user
  outcome, an external compatibility constraint, an incidental choice or a
  proposed revision (DM C58), with the evidence. The promise is published, so
  its contract owner decides, even if the computation is labelled incidental.
  Only an evidenced never-published incidental choice, or an authorised
  revision, lets this branch proceed. An owed never-published outcome still
  needs its accounting and its owner's approval for a drop.
- **Affected consumers:** each caller that relied on the agreed-state result;
  on recovery, each caller that relies on the outcome the split published. An
  empty inventory authorises no change: the promise was published whoever
  relied on it.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** keep the operation red, so that it
  coordinates; or leave the design as it is.

## Result

**Contracts.** Each operation is a generator that runs once, at the accepting
unit, with no side effect, and a shadow operation applied at every unit.
Blue shadow operations apply in any order and reach one result; red ones keep
their coordination. Invariants are kept by the labelling, not by the split.

**Preserved obligations.** Preserve the combined result, each listed
invariant, and each operation's promised meaning.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Apply operations in one agreed order | Removed for blue operations: their shadow operations commute; kept for red operations | Concurrent scenarios replayed in several orders give one result |
| Keep each listed invariant | Kept by the red and blue labelling against the table | The table, per shadow operation |
| Compute each change once, without side effects | Created, with the generator | A generator run twice on the same state writes nothing |
| Apply each shadow operation once | Created, with the unit that applies them: identities or idempotent changes | Replayed duplicates change nothing |
| Compute a result from the agreed current state | Kept for red operations; dropped on the origin-state branch, on the owner's recorded authorisation, with no preservation credit | The operation inventory and the requirement record |
| On recovery, each outcome the split published, such as acceptance while a unit is disconnected | Dropped by restoring the ordering, on the owner's recorded authorisation, with no preservation credit, whoever has moved | The requirement record, one line for each such outcome, dated no later than the restoration |

**Costs and failure modes.** Labelling effort; shadow operations the domain
must accept; meaning fixed at the accepting unit; idempotence; a coordinated
red residue. The move fails where a generator hides a side effect, where a
shadow operation still overwrites, where an invariant missing from the table
lets a red operation run blue, and where callers expected a result computed
from state the accepting unit had not seen.

## Check and recovery

Check **preservation** by applying the same shadow operations in several
orders and comparing each result with the ordered design's, by replaying the
invariant table's scenarios against every blue label, and by running each
generator twice on one state. These are proposed checks, not results.

Check **improvement** with one recorded change: cut one unit off and let it
accept operations. Do the blue operations complete without the other unit,
and do all units reach the ordered design's result on reconnection? Record
how many operations remain red. Falsifiers include a blue operation that
breaks an invariant after a merge, a result that depends on arrival order,
a published operation whose result now comes from the accepting unit's state
with no requirement record because every known caller accepts it, an outcome
the split published withdrawn on recovery with no record because no known
caller relies on it, and a red
residue so large that the coordination removed was negligible.

**Inverse/recovery.** Restore the ordering for the affected operations and
recombine each generator with its shadow operation. Changes already applied
are kept in the state they produced. Where the split published an outcome the
ordering does not give, such as acceptance while a unit is disconnected,
restoring the ordering withdraws it: that is the requirement branch above, on
the owner's decision whoever has moved. Recombining the computation and
keeping the past changes retain neither that outcome nor its availability.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `requires` | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) | Each shadow operation's red or blue label is a row of the operation–invariant table |
| `alternative-to` | [Make updates commute](entry-make-updates-commute.md) | Each update's change is already independent of the state it reads, so no generator is needed |
| `alternative-to` | [Split a numeric bound into shares](entry-split-a-numeric-bound-into-shares.md) | The red operations threaten a numeric bound, which each unit can then keep within its share |
| `alternative-to` | [Give each datum a single writer](entry-single-writer.md) | One context can carry every write, and most operations would come out red |
| `alternative-to` | [Keep the coordination: a real or faster distributed transaction](entry-keep-the-coordination.md) | Most operations are red, or the labelling costs more than the coordination |
| `alternative-to` | Baseline: leave as is | The ordering fails no requirement |

## Evidence

**Origin.** Adapted from the combined research's C25 transformation. The
routing predicate, the origin-state condition, the near miss, the cases and
the field structure are our synthesis. They are not quotations or claims that
the cited authors endorsed this entry. No source code, diagram or long
passage is reproduced.

| Claim | Support and limits |
|---|---|
| An operation can be split into a side-effect-free generator and a shadow operation carrying its change, as with interest computed and then applied as a deposit | DM C25 and DM-A row 22: Li et al. 2012 (X), quoted in DM-A §2.2. One survey's corpus (A only) |
| Only red operations coordinate; 2 of 29 TPC-W shadow operations were red; "3.7x speedup"; about one week to label three applications | DM C25 and DM-A §2.2, the source's own evaluation of its chosen applications. Not an independent replication |
| Some operations stay red | DM-A row 22's counterexample cell; the synthesis's EK3.4 limit |
| Commuting changes alone do not keep every business constraint, so labelling needs the invariant table | DM-B M14 and its tension paragraph, via DM C39 |
| The routing answer, origin-state condition and branch, near miss and boundary effect | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.4 row C25 and §8.5 row C39;
`docs/research/decomposition-moves-a.md` row 22 (§7.4) and §2.2's
"Algorithms and operations" paragraph quoting Li et al. 2012; and
`docs/research/decomposition-moves-b.md` row M14 and its tension paragraph on
coordination avoidance. Access is survey-mediated, not a fresh primary-source
read. Short quotations are the surveys' quotations of their sources.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-operation-restructuring-k152`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Revision 2 by the maintenance session
`publication-scoping-incidental-label-c-k554`, its author and admitter, under
the commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`).
Author and admitter of revision 3: the integration session
`publication-scoping-incidental-label-c-k574`, integrating review
`publication-scoping-incidental-label-c-k573`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision's author and admitter are one
session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; `step-coordination`
answers `no` because the ordering existed only for state-dependent writes, not
for the promise; the promotion near miss tests the origin-state condition.
The evidence register holds the record.

**Revision record.** Substantive revision 3 follows revisions 1 and 2. Revision 1 was the first
admitted text. Consumers identify this text by its enclosing VCS commit or
export digest. An editorial change by `seed-transactional-coordination-k153`
linked the now-admitted keep-the-coordination (DM C41) alternative; no claim
changed. Revision 2, by `publication-scoping-incidental-label-c-k554`, repairs
the requirement branch's Classification bullet under the guide's Conditional
fields rule: the agreed-state promise is published, so its contract owner
decides even if the computation is labelled incidental; only an evidenced
never-published incidental choice or an authorised revision lets the branch
proceed; and an owed never-published outcome still needs its accounting and
approval for a drop. The route's last clause now asks whether the published
promise is met by a change computed from the accepting unit's state, not
whether callers accept it, which the origin-state precondition already said;
the routing answer, question revision and boundary effect are unchanged. The
Affected consumers bullet says an empty inventory authorises no change, and a
falsifier names the unrecorded change. The Transition's ordering end condition
concerns when ordering may stop, not the retirement of a published form, and
was read and left. Revision 1 had no recorded application, so no exposure is
carried.

Revision 3, by `publication-scoping-incidental-label-c-k574` integrating
review `publication-scoping-incidental-label-c-k573` (F2), gives the
recovery's withdrawal of a published outcome a field to rest on. The field was
mandatory only on the origin-state branch, so restoring the ordering after the
split had published acceptance during disconnection, a result that no longer
waits for other units, left that outcome unrecorded whichever operations'
meaning the forward move kept. The field now has a recovery branch, and its
Current promise, Proposed revision and Affected consumers lines, an obligation
row, a falsifier and the recovery paragraph agree; recombining the computation
and keeping the past changes retain neither that outcome nor its availability.
The route, the preconditions, the Transition and the origin-state branch were
read and left, and no quotation was added. Revision 2 had no recorded
application, so no exposure is carried.

**Agent premise.** The labelling took the source's authors about one week for
three applications. That labour is the part an agent might cheapen: splitting
each operation, writing its shadow and checking pairs for commutativity and
for invariant safety are enumerable steps. That is a hypothesis for the
trials; the invariant list the labels rest on, and the owner's acceptance of
meaning fixed at the accepting unit, are not things an agent supplies.

## Examples

**Invented positive case.** An invented loyalty programme awards members
points worth 2% of each purchase. The purchase region's generator reads the
purchase amount, computes the points and emits "add 14 points"; every region
applies that addition. Additions commute, no rule bounds the total, and the
award is defined against the purchase, which the accepting region always
has. Redeeming points, which must not overdraw the total, stays red and
coordinates.

**Invented contrast.** An invented stock-trading ledger computes each
account's margin requirement from its whole portfolio and writes it on every
trade. A generator could compute the margin at the accepting region, but the
requirement's promise is that no trade is accepted while the whole
portfolio's margin is short. That is an invariant over state the other
region may be changing, so the shadow operation is red, and so are nearly all
the others: the labelling finds almost nothing blue, and the quality
condition fails. Keeping the coordination is the better choice.
