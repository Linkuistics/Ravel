---
id: split-a-numeric-bound-into-shares
substantive-revision: 14
title: Split a numeric bound into locally owned shares (escrow, reservations)
kind: re-conception
entanglements: [split-invariant, step-coordination]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [split a numeric invariant into shares, escrow, numeric reservations, locally owned shares]
conditional: [transition, requirement]
---

# Split a numeric bound into shares

Adapted from row C38 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries it as row EK3.6. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route for your tag,
its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to.

A numeric bound over shared data, such as stock that must not go below zero
or a balance that must not be overdrawn, is threatened by operations that
several units accept. Checking the bound needs the global value, so every
threatening operation coordinates. The move divides the bound's remaining
capacity into **shares**, each owned by one unit. A unit accepts an operation
locally when its own share covers it, and coordinates only to move capacity
between shares. The source names escrow and withdrawal limits for this move
(Brewer 2012, via DM-A §2.2); a related technique grants units reservations
of the right to perform an operation (Balegas et al. 2015, via DM-A §2.2).

The resulting contract is local: "each site acts locally within its share"
(DM C38). The costs are the source's: latency when rights move, capacity
stranded in one unit's share while another unit refuses, and violations that
remain possible (DM C38).

## Selection

**Entanglement.** An invented festival sells 20,000 general-admission passes
through three regional box offices. Every sale checks one central counter so
that the passes are never oversold, and when the link to the counter is slow
or down, every box office stops selling, although each sells only a few
hundred passes an hour.

### Route: split-invariant

**Choose when:** A numeric bound constrains a quantity that several units
decrease or increase; a required availability or latency bound forbids
routing every threatening operation through one owner; the quantity is
fungible, so any unit's capacity serves any request; and demand at each unit
is predictable enough that shares can be sized and moved before they strand
much capacity. Check [the preconditions](#conditions), especially the
fungibility condition and the stranded-capacity condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The per-site escrow, reservations and limits are DM C38 (Brewer 2012;
Balegas et al. 2015); the fungibility and demand conditions are our synthesis
from its stranded-capacity cost.

**Routing answer:** no.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. Where it can, a single owner is simpler and the yes-stream
entries apply. Where it cannot, the move partitions the bound itself, so that
each unit owns and serialises its share of the threatening operations; this
is the escrow reading the question's `no` contrast names.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: step-coordination

**Choose when:** Operations that approach a numeric bound are agreed across
units before each completes; the promise callers rely on is that the bound
holds, not that each operation is agreed with every unit; a required
availability or latency bound forbids routing every threatening operation
through one owner; the quantity is fungible, so any unit's capacity serves any
request; and demand at each unit is predictable enough that shares can be
sized and moved before they strand much capacity. Check
[the preconditions](#conditions).

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; DM C38's resulting contract, "each site acts locally within its
share".

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
agreement is required by the external promise. The move applies where it is
not: the promise is the bound, and agreement per operation was only how the
bound was checked. Agreement remains, but only when capacity moves between
shares. Where a caller is promised agreement on each operation itself, such
as a globally ordered record of sales, the yes-stream entries apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent; the trigger is who holds the check
in the baseline, as in the entry this one specialises. Where the units agree
each threatening operation among themselves, no unit held the check alone:
each keeps the operations it accepts, now within its share, and nothing is
separated. Where one unit, such as a central counter, checks every
threatening operation, its per-operation check is divided among the shares,
and a responsibility under one owner is separated; that unit, or another,
keeps the agreement on transfers. Where several baseline checkers each serve
a group of units, dividing their checks also separates responsibilities;
combining those current check-holding units under one owner is the regroup
alternative in Relations. An unknown baseline reserves that counter until
the holders are identified. No regroup is owed for a known single check
holder, since there are no baseline check-holding units to combine, or for
agreement among units, since nothing is separated. Keeping one owner for every
threatening operation is an
ordinary alternative (see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes.

<a id="outcome-scope"></a>
**Outcome scope.** An affected operation is any operation whose published
outcome depends, directly or transitively, on state, chosen values, admission
checks or coordination protocols that this move partitions, relocates or
changes. Include operations whether or not they threaten the invariant,
whether it allows or forbids them, and whether their outcomes are predicted
to change. Use General's shared
[inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order)
throughout this entry. Unknown dependency scope,
publication, proposed effect or owner decision prevents applicability; absence
of evidence does not establish an unchanged or unpublished promise.

<a id="local-quality"></a>
**Local-share quality.** For each receiving unit and protected traffic class
in a stated workload interval or scenario, compare expected and measured
locally uncovered fractions with a named limit justified by the required local
availability or latency benefit. The capacity-check cohort consists of logical
requests whose first local admission check at that unit occurs in that scope,
including waits and refusals at the check. Resolve prior commitment or hold
under [request identity and accounting](#request-accounting) first: a committed
effect replays its result, and a live hold continues at its established accounting
holder without a new capacity check. An unresolved former attempt blocks before
the check. Only a request needing a new admission, with any former attempt safely
resolved, reaches a first capacity check. Classify at
that first capacity check before acquiring capacity or choosing transfer,
wait or refusal for the request, in serialized admission order, using
currently spendable capacity after earlier debits and request holds and before
acquiring capacity for it. A request is locally uncovered if that capacity
cannot cover its effect, whether transferred, left waiting or refused. A covered
request's capacity is held or atomically committed and debited in that same
check under [request identity and accounting](#request-accounting).

The denominator is the whole capacity-check cohort and the numerator its
uncovered requests, each logical identity once per receiving unit's first-check
scope. Retain the classification and its cohort on same-unit retries, even in
a later interval; they add no new first check there. A request that reaches a first check at another
unit under this identity-resolution rule has that unit's own classification and cohort. A committed-result replay
performs no capacity check and belongs to neither numerator nor denominator;
report replay-only receipts and service blocked before a first capacity check
separately. An empty cohort has
no fraction and establishes no quality success. Apply General's shared
[inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order)
to all estimates, experiments and probes.

Actual transfer counts/costs and local benefit are independent of classification.
Transfers completed before the first check affect available capacity; later
transfers or handling do not reclassify. For the local-benefit check in each
required service interval/scenario, count every logical request received there
that needs an uncommitted effect admitted or completed once, including effects
already held, carry-over retries from earlier cohorts, waits and refusals.
These are the admission-requiring receipts used below. Report local completions
of those requests against that
denominator, latency and throughput against their named benefit limits, and
carry-over work separately from new first checks. Replay-only completions
cannot establish admission benefit. Count retry attempts and their costs
separately so deduplication hides neither work nor delays. Apply General's
[quality verdict](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#quality-verdict)
to every applicable quality condition, including the separate transfer and
lifecycle limits below; pooling units/classes cannot establish local quality. A retained classification grants no capacity, and an empty
share or no admission-requiring receipts establishes no local benefit.

Alongside that admission-benefit test, retain General's all-received service
check under [forwarding quality](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#forwarding-quality).
Compare every received logical request's service with the named requirement's
applicable benefit and outcome limits, including replay-only service, carry-over
and service blocked before a first check. Report replay latency, throughput and
cost separately; any protected replay-service limit must pass. A replay-only
interval can meet its service limit but establishes no admission benefit or
capacity-check fraction. Excluding a service from a benefit scope requires
evidence from the named requirement, not its replay classification. Violating
an observed applicable service or admission-benefit limit fails quality. Apply General's
[quality verdict](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#quality-verdict)
to each applicable scope: an empty first-check cohort or admission-requiring
population leaves its required fraction or benefit condition unknown, while
protected replay service can pass or fail independently.

<a id="request-accounting"></a>
**Request identity and accounting.** Specify a stable logical-request identity
and how retries are recognised across receiving units, including retention and
handoff of identity, commitment, hold and terminal-result records throughout the
published retry scope. A retry resolves existing commitment or hold before any
new admission; an already committed effect consumes no further capacity and
replays its result under the published contract. Before another holder admits
an uncommitted effect, the handoff protocol excludes commitment at the former
holder and transfers its live hold under the allocation-change rule below,
or establishes safe release before a new capacity check. Identity resolution
and eligibility for that check follow [local-share quality](#local-quality);
a timeout alone does not resolve a former attempt. Quality records follow that
rule, not the accounting holder.

The **accounting holder** is the unit with the allocated share, the baseline
participant holding an unmoved allocation, or the central counter holding the
returned allocation during recovery. Its allocation
comprises free spendable capacity and uncommitted **request holds**, counted
inside that allocation once and unavailable to other work or free-capacity
transfers. Allocated shares, the disjoint **unmoved allocation**, any returned
central allocation are disjoint; together with capacity in transit they equal
remaining capacity. Every remaining amount has exactly one custody record in
an allocation or in transit, including amounts withheld under uncertainty;
losing that record fails preservation even if the numeric bound is not crossed.
Commitment atomically converts a hold to
consumption and records the
effect/result, reducing its current holder's allocation and remaining capacity
by the effect once. Never debit a held effect again at commitment.

A **direct debit** is permitted only when that serialized admission check
atomically commits the effect, its debit and the durable commitment/result
record. It is the committed state, with no unresolved hold or unfinished effect
to re-admit or release. If those actions cannot be atomic, use a request hold
until commitment; acceptance alone is not a debit commitment. Any committed
effect that restores capacity follows the capacity-change rule below;
a committed debit is never released as a hold.

On cancellation, failure or timeout, release an uncommitted hold to its current
holder's free capacity only after establishing that the effect did not commit
and no old attempt can later commit it. Keep uncertain holds unavailable.
After release, replay the terminal result or retry admission as the published
retry terms require; a new admission rechecks capacity and holds it or commits
a direct debit under this contract. Its retained quality classification grants
no capacity. Handoff carries holds and records exactly once, excludes further
effect commitment and hold release under the former custody, and makes the new
holder responsible for subsequent commitment or safe release by these same
rules and the [successor-authority rule](#hold-successor) below. Every handoff follows the allocation-change rule below. Returning an
allocation neither adds its holds again nor treats them as free. A request hold
and the unmoved allocation are distinct; stopping unmoved admissions releases
neither, and retirement follows that rule.

Each capacity transfer has a stable identity and one settlement record. Debit
the giver before crediting the receiver, count unresolved debited capacity as
in transit once, and apply either its destination credit or its agreed return
once. Before any transfer return or further handoff, resolve any applied credit
and exclude further old debit/credit application for that identity, including
late messages and retries. If settlement or exclusion is uncertain, retain
that capacity unavailable in transit rather than crediting it again. Transfer
and request records survive handoff throughout their retry/message scope.

**Capacity changes, allocation changes and retirement.** Every change in
remaining capacity has a stable effect identity and a once-only commitment
record under the request lifecycle. A permitted restoring effect increases
remaining capacity once at commitment and, in that same accounting step,
either credits a named active allocation once or records the restored amount
unavailable in transit pending that credit. Pending credits use the identified
settlement and exclusion rules above; retries and late messages create no
second increase or credit. Name the active destination or successor before
crediting it; a departed or retired holder cannot receive that credit. Resolve
any earlier credit and exclude its further application before redirecting to
a successor. Unknown settlement or destination leaves the amount counted once
and unavailable in transit, subject to the published-outcome duty. This
custody rule covers every capacity increase or decrease, not just transfers.

Every change of accounting holder,
including a live-hold handoff, departure, migration and recovery, uses the
identified transfer and request lifecycle above. Name the source and successor
allocations. Move free capacity and held capacity without allocating either
again: after its source debit and before settlement, each amount is counted
once in transit; a carried hold remains unavailable there and is credited as
held capacity at its successor, never free capacity. Carry its request identity,
commitment/result and hold records with the transfer settlement. For a held
amount, establish exclusion of commitment and release under the former custody
and reconcile any prior commitment before its source debit into transit; the
exclusion remains effective through settlement and subsequent retries.
Exclude old-holder debit/credit actions, including late messages, before the
successor acts. If that exclusion or prior commitment is unresolved,
keep the amount counted once and unavailable at its recorded holder or, after
a known debit, in transit; do not create another hold or destination credit.
After settlement apply the following successor-authority rule.

<a id="hold-successor"></a>
**Successor authority for held capacity.** Every settled held transfer, whether
credited at its destination or returned by agreement, names an active allocation
as successor custody and credits the hold and its request records there once,
never as free capacity. An agreed return may name the source allocation only
if it remains active. The settlement establishes the current holder's authority
to commit or safely release under the request lifecycle above; it must
identify that authority separately from every superseded source or destination
attempt and keep those attempts and their late/retried actions excluded. Return
to the same unit does not re-enable the former attempt. Before a return,
resolve any applied destination credit and exclude its further application under
the identified settlement rule. If successor custody, exclusion or authority
cannot be established, retain the hold once and unavailable in its recorded
allocation or transit custody; there is no commitment/release permission.
Define and check the protocol that establishes this authority before using it;
a settlement record alone supplies no proof. The published-outcome duty still
applies to withheld holds.

A departed holder's inability to spend again does not establish that earlier
effects did not commit. Reconcile their commitment once or carry unresolved
holds unavailable under this rule; only resolved free capacity is reusable.
When the last unmoved unit stops spending, retain the named unmoved holder for
its remaining free capacity, holds and unsettled transfers. Transfer each to
named successor allocations or resolve consumption/safe release there. Retire
an allocation only when it contains no free capacity or holds and no unsettled
transfer remains charged to it; retain request/transfer records for their
retry/message scope after retirement. The originally agreed allocation is
transferred, not divided from remaining capacity a second time. Failure to
retain or establish a safe holder is failed preservation, not permission to
reclaim capacity. Withholding also remains subject to the published-outcome duty.

**Signals:**

- `split-invariant`: a counter, stock level or balance must stay within a
  bound, and several units' operations change it.
- `split-invariant`: the operation–invariant table names a numeric bound as a
  non-confluent pair.
- `step-coordination`: every sale, debit or allocation takes a round trip to
  one counter, and an outage of that counter stops operations far from the
  bound.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The invariant is a bound on one quantity that operations increase or decrease by known amounts | Well-formedness | Write the bound and each operation's effect on it. A rule about which item, not how many, has no shares |
| The quantity is fungible: a unit of capacity in one share serves a request at any unit | Well-formedness | Name what a unit of capacity is. Assigned seats, named accounts and unique identifiers are not fungible |
| Every capacity change and all allocation/transit records obey [request identity and accounting](#request-accounting) throughout migration and recovery | Preservation | Define once-only consumption, restoration, custody and settlement under that rule. A transfer that credits before it debits oversells; an uncertain settlement supplies no free capacity |
| Each unit is admitted and its share agreed before it accepts operations; whoever agrees shares knows the set of units | Preservation | Name the admission and transfer participants. A new unit accepts nothing before its share is agreed. Departure, reuse and allocation retirement follow [request identity and accounting](#request-accounting): exclude former actions and reconcile past commitment or carry holds unavailable, then transfer resolved capacity once |
| Initial shares count only remaining capacity after existing operations and holdings | Preservation | Account for existing consumption and in-flight operations once before dividing capacity. The partly moved composition keeps the unmoved units' remaining capacity in a disjoint unmoved allocation (Transition); [request identity and accounting](#request-accounting) distinguishes it from request holds |
| Every other invariant over the data is classified in a complete invariant table | Preservation | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) supplies the table. Shares keep this bound, not the others |
| Each unit's demand can be forecast well enough that stranded capacity and share moves stay within named outcome and cost limits | Quality | Record demand per unit and capacity stranded at the bound's approach. Apply [local-share quality](#local-quality), including its inherited all-received service gate and separate admission-benefit test under [request identity and accounting](#request-accounting). Measure transfer counts, latency, throughput and per-transfer cost against their named limits. Include capacity withheld under uncertainty, record retention/handoff costs, and refusals/delays throughout the accounting lifecycle against named limits. Where demand is skewed or the quantity is usually near its bound, share moves happen on most operations and the move buys nothing. A quality-only unknown permits General's [bounded quality probes](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#quality-probe) |
| The coordination removed fails a named requirement, such as availability during a partition or latency | Quality | Name the bound. Without one, shares cost their transfer protocol and buy nothing |
| Published properties of chosen values are established and preserved, or their loss is authorised before the move | Authority | Any dropped published property of chosen values requires the contract owner's prior authorisation in the requirement record. Identify any published running-total or sale-number property; dividing fungible capacity alone does not establish its absence. Complete the form branch below before dropping one. Unknown dependency scope, publication, proposed effect or owner decision prevents applicability; absence of evidence does not establish an unchanged or unpublished promise. |
| General's shared [inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order) is discharged; complete published outcomes for all affected operations are established, compared with the proposed outcomes, and unchanged or authorised before any change | Authority | Any change to the complete published outcome of an [affected operation](#outcome-scope) at any stage of this move requires the contract owner's prior authorisation in the requirement record. Here the invariant is the numeric bound. Name the complete outcome with its timing, ordering and retry terms, including accepted sales still in flight. Complete the [requirement change record](#requirement-change) before changed behaviour. Unknown dependency scope, publication, proposed effect or owner decision prevents applicability; absence of evidence does not establish an unchanged or unpublished promise. Derive cases from the outcome, including while global capacity remains in transit or withheld and while shares are established, moved or recovered |

**Contraindications and alternatives.** If one owner can serialise every
threatening operation within the bounds, [give each datum a single
writer](entry-single-writer.md) or keep [one consistency unit per
invariant](entry-one-consistency-unit-per-invariant.md). If the rule concerns
identity, such as a unique name or an assigned seat, the quantity is not
fungible. Read [strengthen a cross-owner invariant into local invariants
that imply it](entry-strengthen-a-cross-owner-invariant-into-local-ones.md)
for receiving-owner conditions with refusal/wait and named exceptions,
including forwarding to an owner that checks its own condition within its
named per-receiving-owner and protected-traffic-class fraction limits. Its named,
unlinked partition-and-route alternative covers sending every write to its
portion's writer, with global implication, membership, reassignment and
published-outcome conditions. The linked single-writer entry applies only
where one context carries the whole invariant's operations. If
demand is skewed or the quantity usually sits near its bound, [keep the
coordination](entry-keep-the-coordination.md). If the bound may be crossed by a limited amount and
repaired afterwards, [bound the violation and
compensate](entry-bound-the-violation-and-compensate.md) changes the
requirement instead; that is not this move, which keeps the bound.

**Near miss.** An invented theatre sells reserved seats through three box
offices, and each office is given a share of the house. It looks like the
entanglement: a capacity bound, several selling units and a slow central
check. But the promise is that no seat is sold twice, and a customer asks for
a particular seat, not for one of a count. The distinguishing fact is the
fungibility condition: a share of 100 seats at one office cannot serve a
request for a seat held in another office's share. The move is unavailable
as stated; dividing the seat map itself among offices is a partition of
identities, with its own refusals.

**Forces.** Shares let each unit accept operations within its share without
agreement, so a unit keeps working when others are unreachable (DM C38). The
costs are a transfer protocol for capacity, latency when rights move,
stranded capacity near the bound, and forecasts of per-unit demand. The
[request identity and accounting](#request-accounting) lifecycle also costs
capacity withheld under uncertainty and retention/handoff of request and
transfer records; include these costs in the quality limits. These additional
cost dimensions are synthesis, not costs attributed to the source. The
combined survey records that "violations remain possible" (DM C38) without
naming the mechanism; the transfer precondition above is the synthesis's
reading of where one arises. The original DM-A survey support was one practitioner essay
(Brewer 2012) and one system paper (Balegas et al. 2015), both from DM-A
only. Revision 2 added Shapiro et al.'s report (T) and the 2018 replicated-data
types overview (A) through the catalogue-coordination register's CC-05. Their
local-invariant, escrow and exhaustion statements support the mechanism, not
share sizing or transfer ordering; the overview summarises the Bounded Counter
without a fresh read of Balegas et al. 2015. Evidence remains survey/register-
mediated, with the limits stated in [Evidence](#evidence).

## Application

1. Write the bound, the quantity and each operation's effect on it. Separately
   use the [outcome scope](#outcome-scope) and General's shared
   [inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order)
   throughout these steps.
2. Confirm that the quantity is fungible, and record per-unit demand. Apply
   [local-share quality](#local-quality) under
   [request identity and accounting](#request-accounting). Measure transfer
   counts, latency, throughput and per-transfer cost in isolated state under
   General's shared [inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order)
   against named outcome and cost limits, together with stranded/withheld
   capacity and record retention/handoff costs under
   [request identity and accounting](#request-accounting).
3. Account for existing consumption and in-flight operations, then divide only
   the remaining capacity into agreed shares, one per admitted unit, sized by
   demand; keep the capacity accounting within its bound under
   [request identity and accounting](#request-accounting). A unit accepts nothing before its
   share is agreed. Admit new units through the same protocol, and reuse a
   departed unit's share only under that contract's allocation-change rule,
   which governs past commitments and held capacity as well as future spending.
4. Define the transfer: the giving unit debits its share before the receiving
   unit credits its own, with identity, settlement and recovery exclusion
   under [request identity and accounting](#request-accounting). Define and
   check held settlement by credit or agreed return under that rule's
   [successor authority](#hold-successor) before using the protocol.
5. Specify the serialized local admission protocol under
   [local-share quality](#local-quality) and
   [request identity and accounting](#request-accounting). A covered request
   holds available capacity or atomically commits and debits the effect in
   that check; an uncovered request requests a transfer, waits or is refused.
   Resolve retries, commitment, hold release and handoff under that contract;
   a committed-result replay makes no new admission or debit. Eligibility for
   a capacity check and its cohort follows [local-share quality](#local-quality)
   after identity resolution, independently of free capacity.
6. Add the bound to the operation–invariant table as kept by shares, and
   classify the other invariants there. Specify which published value properties
   the proposal must preserve and any proposed form requirement revision;
   qualify these at step 7. Unknown dependency scope,
   publication, proposed effect or owner decision prevents applicability;
   absence of evidence does not establish an unchanged or unpublished promise.
7. Discharge General's shared
   [inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order)
   and both Authority conditions for the proposed design. Any change
   to the complete published outcome of an [affected
   operation](#outcome-scope) at any stage of this move requires the contract
   owner's prior authorisation in the requirement record. Compare complete
   published and proposed outcomes for every
   operation in the inventory before
   changing behaviour, including for accepted sales. In isolated state under
   that inventory rule, compare sales and refusals with the baseline under
   concurrent scenarios, including admission of a new unit and a departed unit
   that may still spend. Finish the preservation comparison and the Transition's
   mixed-state and supported stopping/recovery checks before any live activity,
   including a probe; quality qualification or General's
   [bounded quality probe](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#quality-probe)
   follows its stated isolation/live branch and those prior checks. For rollout,
   move one unit at a time from the baseline check to its share only where
   that mixed-state check holds.
8. Remove the old per-operation check once every unit acts within its share
   and the unmoved allocation is retired; keep the transfer protocol and
   [request identity and accounting](#request-accounting).

**Transition (conditional field).** Apply General's shared
[inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order)
to this protocol. Divide the remaining
capacity while the
baseline check still holds every operation, so that the shares start from an
agreed value that accounts for in-flight work. Units outside the change keep
that check, restricted to their disjoint unmoved allocation: its holder is the
central counter, each baseline checker for its group, or the unmoved units
acting under their existing agreement protocol. Name the temporary holder; its
unmoved allocation, moved shares and in-transit capacity must be disjoint
and account exactly for remaining capacity under [request identity and accounting](#request-accounting).
Check that partly moved composition before calling it a supported stopping
state. Stop unmoved admissions, settle or transfer the allocation's free/held
capacity to named successors, and retire it only under the allocation-change
rule in [request identity and accounting](#request-accounting); the last unit
stopping admissions alone is insufficient. Any change to the complete published outcome of an [affected
operation](#outcome-scope) at any stage of this move requires the contract
owner's prior authorisation in the requirement record. Apply that duty to
establishing the
agreed value and to the partly moved composition; a record alone supplies no
authority. Already accepted sales remain counted on return to coordination;
their accounting does not discharge their completion promise.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on two branches. On the
operation-outcome branch, this move changes a complete published outcome for an
affected operation, whether the numeric bound allows or forbids it, including
accepted work. Any change to the complete published outcome of an [affected
operation](#outcome-scope) at any stage of this move requires the contract
owner's prior authorisation in the requirement record. Here the
invariant is the numeric bound. This duty also reaches accepted sales still in
flight: keeping a sale counted preserves the bound, not a promise to complete it.
Insufficient capacity at one unit, capacity in transit or withheld at a departed
unit that may still spend, cancellation of accepted work and admission pauses
are cases derived from the
published outcome, not a limit on the trigger. A request may exceed a non-empty
share; exhaustion is not required. Name whatever outcome was published, with
its timing, ordering and retry terms: acceptance, completion within the call
or by a later event, and order among requests are cases, not a complete list.
On the form branch, the move drops a published property of chosen values,
such as consecutive sale numbers or running totals. Any dropped published
property of chosen values requires the contract owner's prior authorisation in
the requirement record.
A published order among requests remains an operation-outcome duty. Apply
General's shared
[inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order)
to these findings and establish publication and proposed effects. Unknown
dependency scope, publication, proposed effect or owner decision prevents
applicability; absence of evidence does not establish an unchanged or
unpublished promise.
Only where no published value property is dropped and every affected operation
keeps its complete published outcome throughout the move, including when the
only promise is the bound, record that finding and leave the rest empty. Keep the record
with the campaign's requirement record, apart from the decomposition work, so
that stranded refusals do not pass for a simplification.

- **Current promise:** the complete published outcome of each affected
  operation, whether allowed or forbidden by the bound, or a published property
  of chosen values.
- **Proposed revision:** the exact changed outcome, with timing, ordering and
  retry terms compared with the current
  promise, including any accepted work. Any change to the complete published
  outcome of an [affected operation](#outcome-scope) at any stage of this move
  requires the contract owner's prior authorisation in the requirement record.
  On the form branch, name the published value property lost while the bound
  remains kept.
- **Classification:** whether the outcome or value property this branch drops is a
  required user outcome, an external compatibility constraint, an incidental
  choice or a proposed revision (DM C58), with the evidence. Classification
  alone does not authorise dropping a published promise; the owner must
  authorise the revision before this branch proceeds.
- **Affected consumers:** each party whose complete published operation outcome
  changes, including during migration or recovery and for accepted work, or that relies
  on the named value property.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** transfer capacity before refusing,
  or choose a migration/recovery protocol, within the complete published
  outcome; keep the coordinated check near the bound; retain coordination for
the chosen values whose published property needs it;
  or leave the design as it is.

## Result

**Contracts.** Each unit owns a share of the bound's remaining capacity and
accepts operations within it without agreement. Capacity moves between shares
by an agreed transfer that debits before it credits. A unit spends only after
admission under its agreed share. Every capacity change, including restoration, and every allocation handoff,
departure, reuse and retirement follows the custody rule in
[request identity and accounting](#request-accounting), including unresolved
past commitment, not just exclusion of future spending. All allocations and in-transit capacity obey
[request identity and accounting](#request-accounting), including during
recovery; request holds remain inside their current holder's allocation and
unavailable to other work.
Any change to the complete published outcome of an [affected
operation](#outcome-scope) at any stage of this move requires the contract
owner's prior authorisation in the requirement record.

**Preserved obligations.** Preserve the bound, each other listed invariant and
every published promise outside the requirement branches.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Agree every threatening operation with every unit | Removed within a share; kept for transfers between shares | Operations within a share complete with other units unreachable |
| Keep the numeric bound | Kept by the shares and the transfer protocol | All allocations, holds, consumption and in-transit capacity conserved under [request identity and accounting](#request-accounting), including commitment/release and transfer settlement at the current holder; use the complete [preservation check](#preservation-check) |
| Admit units and keep agreed shares | Created, with the admission and transfer participants | No spending before agreement; every allocation handoff, departure, reuse and retirement follows [request identity and accounting](#request-accounting), with existing/in-flight consumption counted once |
| Identify retries and resolve request effects, holds and transfer settlement | Created, with each admitting unit and the handoff participants under [request identity and accounting](#request-accounting) | Same-unit retry, cross-unit failover and cancellation/timeout retain request records; no duplicate effect/debit/credit, premature release or reuse of uncertain holds; carried commitment and release use the current accounting holder; use the complete [preservation check](#preservation-check) |
| Forecast and size shares | Created, with the owner of the shares | Stranded capacity recorded at the bound's approach |
| Keep each other listed invariant | Kept by the invariant table's classification | The table, per pair |
| Deliver the complete published outcome for every affected operation, allowed or forbidden by the bound, including accepted work | Kept wherever the complete outcome is delivered; dropped wherever it changes, with no preservation credit. Any change to the complete published outcome of an [affected operation](#outcome-scope) at any stage of this move requires the contract owner's prior authorisation in the requirement record. | Compare complete published and proposed outcomes and the requirement record for each affected party, regardless of effect, protocol or stage; include accepted work, capacity in transit or withheld at a departed unit, and timing, order and retry terms |
| Keep a published property of chosen values that shares do not keep | Kept by coordination for those values; dropped on the form branch on the owner's recorded prior authorisation, with no preservation credit | Established publication and effects, and the form requirement record |

**Costs and failure modes.** A transfer protocol; latency when rights move;
stranded capacity; demand forecasts; capacity withheld under uncertainty and
retention/handoff of request and transfer records under
[request identity and accounting](#request-accounting). Its lifecycle can fail
through duplicate effect/debit/credit, premature hold release or allocation
reuse/retirement, lost records or unsafe late settlement. Correct withholding
can still fail quality or a published completion promise. The move also fails
where the quantity is not fungible, a unit spends before agreement, demand
makes most operations wait for transfers, or another invariant was assumed kept.

## Check and recovery

<a id="preservation-check"></a>
Check **preservation** in isolated state under General's shared
[inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order)
by running concurrent operations and transfers across
units, including a unit cut off mid-transfer, a unit admitted mid-run and a
departed unit that may still spend, and a request larger than a non-empty
share. Check published outcomes while capacity is in transit or withheld and
during migration/recovery; confirm
[request identity and accounting](#request-accounting), including committed restoration and pending credit, cancellation,
timeout, late commitment, live-hold handoff, departure, allocation retirement
and cross-unit retries. These are proposed checks,
not results.

These scenarios do not limit preservation scope: check every capacity and
custody transition under [request identity and accounting](#request-accounting),
including its [successor authority](#hold-successor), and identity resolution
and cohort eligibility under [local-share quality](#local-quality). Unknown
authority permits no commitment or release; an unresolved former attempt
permits no new capacity check or cohort entry, regardless of free capacity.
Use these rules in the Preservation and request-lifecycle checks in Result
as well as the Application steps; the records alone prove no protocol.

Check **improvement** with one recorded change in isolated state under that
inventory rule: cut one unit off from the others. Does it deliver the required local availability or latency benefit for
that unit's protected traffic classes, and what capacity is stranded when
another unit's share runs out? Falsifiers include a bound crossed after
reconnection, transfers on most operations, and refusals while most capacity
sits unused in other shares. Lifecycle falsifiers are withheld capacity or
record retention/handoff costs exceeding named limits, and any protected
service (including replay service) with an observed violation of its benefit/outcome limit. Apply [local-share quality](#local-quality) under
[request identity and accounting](#request-accounting). Record
local completions and stranded capacity against the required benefit; compare
transfer counts, latency, throughput and per-transfer cost with their named
limits. An observed limit violation falsifies the quality claim even at low transfer
frequency. An absent required observation remains unknown under General's
[quality verdict](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#quality-verdict).
If quality alone remains unknown, use General's
[bounded quality probes](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#quality-probe),
choosing isolated or explicitly bounded live activity with its prior checks
and stop/recovery limits.

**Inverse/recovery.** Apply General's shared
[inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order)
to this protocol. Any change to the complete published
outcome of an
[affected operation](#outcome-scope) at any stage of this move requires the
contract owner's prior authorisation in the requirement record. Compare recovery
outcomes for pending
requests and accepted sales before changing behaviour. Exclude further local
admissions and account for in-flight work under
[request identity and accounting](#request-accounting). Return each allocated
share, the unmoved allocation and in-transit capacity to one central counter
under agreement and the allocation-change rule in
[request identity and accounting](#request-accounting). The counter becomes the accounting holder of the returned
allocation and its holds/records; commitment and safe release continue there
under [request identity and accounting](#request-accounting). Settle transfers
and exclude old debit/credit application before returning their capacity;
uncertain capacity remains unavailable in transit. Restore the central check
before resuming, with unresolved holds unavailable and existing commitments
counted. Operations already accepted stay counted.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `specialises` | [Strengthen a cross-owner invariant into local invariants that imply it](entry-strengthen-a-cross-owner-invariant-into-local-ones.md) | Inherited and stated in Selection/Application: the bound and effects supply the written invariant and operations; shares, [request identity and accounting](#request-accounting) and debit-before-credit give the local condition and its merge argument; agreed transfers under [request identity and accounting](#request-accounting), including [successor authority](#hold-successor), give the change protocol; admission before spending and the allocation-change rule for departure, handoff and retirement give membership; initial remaining-capacity accounting gives existing state; the invariant table keeps the other invariants; the named requirement justifies removing coordination. Contracts retains the general complete-published-outcome guarantee or prior authority for each changed outcome. Narrowed: one fungible quantity, a receiving unit checking its own share, demand forecasts bounding stranded capacity, expected and measured locally uncovered request fractions, and actual transfer frequency, latency, throughput and per-transfer cost against named outcome and cost limits rather than arbitrary exceptions. Apply [local-share quality](#local-quality), with its inherited all-received service gate, including protected replay service and separate repeat-result/retry reporting. Added numeric quality tests: first-check cohorts and admission-benefit measurements that replay-only receipts cannot satisfy, numeric carry-over/cohort reporting, and lifecycle cost limits under [request identity and accounting](#request-accounting). Inherited [quality verdict](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#quality-verdict) governs every applicable quality condition in Selection and Check/recovery. Inherited [bounded quality probes](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#quality-probe), used in Selection, Application step 7 and Check/recovery, require inventory/comparison and Authority discharge and qualification of the Transition's mixed composition, supported stopping state and recovery before the first changed behaviour. Inherited [inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order) and Authority cover every affected operation, allowed or forbidden by the bound, and published chosen-value properties, with established publication/effects and prior authority for any loss. The form branch is inapplicable only on evidence that no published value property is dropped; fungible capacity alone does not establish that fact. A published order among requests remains an operation-outcome duty. The general exception policy here is transfer, wait or refuse, never an unaccounted global decrement; identity forwarding and segment crossings do not apply. Added: shares sized by forecast demand. Stranded capacity is this numeric instance of the general stranded-portion cost |
| `requires` | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) | Shares keep one bound; every other invariant over the data still needs its row in the table |
| `alternative-to` | [Give each datum a single writer](entry-single-writer.md) | One context can carry every threatening operation within the required bounds |
| `alternative-to` | [One consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) | One unit can serialise the bound's operations within the required bounds |
| `alternative-to` regroup | Regroup the baseline check-holding units under one owner (unlinked) | Several baseline checkers each serve a group of units; combine those current units so one owner discharges their shared bound/protocol, if the grouping meets the required bounds. Not the inverse that returns newly created shares to a central counter |
| `alternative-to` | [Bound the violation and compensate](entry-bound-the-violation-and-compensate.md) (bounded risk plus compensation, DM C63) | The bound may be crossed by a limited amount and repaired; a requirement move, not this one |
| `alternative-to` | [Keep the coordination: a real or faster distributed transaction](entry-keep-the-coordination.md) | Demand is skewed, or the quantity usually sits near its bound |
| `alternative-to` | Baseline: leave as is | The central check fails no requirement |

## Evidence

**Origin.** Adapted from the combined research's C38 transformation. The
routing predicates, fungibility and demand conditions, transfer ordering,
near miss, cases and field structure are our synthesis. They are not
quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| A global numeric bound can be split into locally owned shares, as with escrow or withdrawal limits | DM C38 and DM-A row 33: Brewer 2012 (A), cited in DM-A §2.2. One survey's corpus (A only) |
| A related technique uses reservations | DM C38 and DM-A §2.2: Balegas et al. 2015 (X). One survey's corpus (A only). The catalogue-coordination register did not read the primary; its 2018 overview of replicated data types summarises the paper's Bounded Counter (next row), so this row stays the survey's |
| Shares are a local invariant that implies the bound, and what a share does not cover moves to occasional agreement (the `specialises` row and Application step 5) | Shapiro et al.'s report, RR-7506 §3.1.4 (T), for "A correct approach is to enforce a local invariant that implies the global invariant: e.g., rule that a client may not originate more decrements than it originated increments"; Shapiro et al. (T), without a report/section locator for the next quotation in the register: "the remaining alternative is to synchronise. This might be only occasionally, e.g., by reserving in advance the right to originate a given number of decrements, as in escrow transactions". The 2018 overview (A), of the Bounded Counter: on exhaustion "a new decrement will either fail or require synchronizing with some replica that still can decrement." Via the catalogue-coordination register, CC-05. Consistent with the mechanism claim and Application step 5 (transfer, wait or refuse), and no more: neither sentence sizes shares or orders a transfer, and the register reads the Bounded Counter through the overview only |
| Each site acts locally within its share; latency when rights move; stranded capacity; violations remain possible | DM C38's contract and cost columns; DM-A row 33. The survey does not name the mechanism of the violations |
| Designers who give up coordination must list every invariant | Brewer 2012, via DM-A §1.3 and DM C39 |
| The routing answers, fungibility, demand, first-check cohorts, replay/carry-over benefit and inherited all-received service and quality verdict for every applicable quality condition, bounded isolated/live quality probes with prior inventory/Authority and Transition qualification, lifecycle costs, exact custody and committed restoration, exclusion before a held source debit and successor authority including agreed returns, identity resolution before first-check cohort entry, allocation changes/retirement, atomic direct commitment, accounting-holder handoff and transfer-settlement conditions, scoped locally uncovered request fractions, their expected/measured and local-benefit checks, request identity/hold lifecycle, outcome dependency scope and shared inventory ordering, requirement branches (outcome and form), publication/effect qualification, accepted-work duties, near miss and boundary effect | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.5 rows C38 and C39, and §8.8 row
C63, which it is distinguished from; `docs/research/decomposition-moves-a.md` row 33
(§7.5), §2.2's "State ownership and invariants" paragraph citing Brewer 2012
and Balegas et al. 2015, and §1.3's Brewer quotation on listing invariants.
At admission, access was survey-mediated, not a fresh primary-source read,
and short quotations were the surveys'.

Revision 2 used `docs/research/catalogue-coordination-a.md` CC-05, with the
register's §1 and §9. That register read Shapiro et al.'s report and the 2018
overview of replicated data types in full, and not Balegas et al. 2015. Both
are summarise-only, so they are summarised with short attributed quotations,
which are the register's checked quotations. The record's other strands are
in the evidence register's disposition for CC-05.



**Lifecycle/trial rationale.** Active after repeated full admission of revision
14, which returned to candidate for the material repairs of k441. Untested,
because no actual application of this
entry has been recorded. Known uses of this exact entry: none.

**Admission record.** Historical revision 1, superseded by revision 2 in
`coordination-local-invariants-k371` below. Author: the commissioned seed session
`seed-operation-restructuring-k152`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Historical independence: self-admitted — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; `split-invariant`
answers `no` because the move serves where one owner cannot serialise the
bound's operations, and `step-coordination` answers `no` because the promise
is the bound, not per-operation agreement; the reserved-seat near miss tests
the fungibility condition. Historical revision 2, superseded by revision 3 in
`coordination-local-invariants-k420` below. Author and admitter of revision 2: the admission
session `coordination-local-invariants-k371`, acting under the repository
owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`), also self-admitted. Revision 2 adds the
`specialises` row to the entry admitted from CC-05 in the same session, which
names two conditions this entry inherits and did not state, and makes the
Boundary effect parameter-dependent on who holds the check in the baseline,
as that entry's is, with no regroup owed under either value. No route,
routing answer, question revision, signal or precondition row changes; the
near miss still fails the fungibility condition. The evidence register holds
the record.

Historical revision 3, superseded by revision 4 in
`coordination-local-invariants-k422` below. Author and admitter:
`coordination-local-invariants-k420`, under the
same catalogue-breadth commission, also self-admitted. Repeated full admission
reads the numeric routes against revision 2 of the general entry: bound/effects,
share sum and transfers establish the local implication, and admission,
departed-unit and existing-state conditions now have their own loadable rows
and steps. Demand and exhausted-share authority are narrowed general conditions,
not independent ones. Both `no` implications and question revisions (2 and 1)
remain unchanged. Reserved seats still fail fungibility; the flash-sale contrast
fails demand. Several baseline check holders owe a regroup and unknown holders
reserve it; the mixed Transition names its holder and check. Transition and
requirement remain mandatory; no checkability or replacement claim is added.
No application evidence exists for either earlier revision, so none is carried.
The follow-up review reads this material repair with the general entry.

Historical revision 4, superseded by revision 5 in
`coordination-local-invariants-k424` below. Author and admitter:
`coordination-local-invariants-k422`, under the
same commission. Historical independence: self-admitted. Repeated full admission reads
both numeric predicates and unchanged `no` implications (question revisions
2 and 1) against revision 3 of the general entry. The receiving unit checks its
own share; exceptions here are transfers, waits and refusals. Membership,
initial accounting, sum and transfer rules supply every inherited preservation
condition. Demand narrows the general cost limit; the Authority and requirement
trigger now reach all changed outcomes while global capacity remains, including
transit, withheld capacity, insufficient non-empty shares and migration/recovery.
Identity alternatives refer to the general entry's scoped, unlinked alternative,
not a per-portion reading of the single-writer predicate. Reserved seats still
fail fungibility; flash-sale demand still fails the quality limit. Four baseline
Boundary-effect values, regroup, Transition and requirement remain; no other
conditional field triggers. Escrow attribution is limited to the register's
locator. No exposure is carried. The evidence register holds the full record;
a fresh scheduled review reads these material repairs.

Historical revision 5, superseded by revision 6 in
`coordination-local-invariants-k426` below. Author and admitter:
`coordination-local-invariants-k424`, under the
same catalogue-breadth commission. Historical independence: self-admitted. Repeated
full admission reads both complete positive predicates and their necessary
`no` implications at question revisions 2 and 1, including unknown retrieval.
Unknown well-formedness, preservation or authority still prevents applicability;
unknown quality permits only a bounded probe. Transition and requirement remain
mandatory; no replacement, checkability, process or retirement field triggers.
The four baseline Boundary-effect cases and regroup duty remain. No recorded
application or exposure is carried. A scheduled fresh review reads this repair.
Against general revision 4, bound/effects, the share-sum argument, ordered
transfers, admission and departed-unit rules, initial-state accounting and the
invariant table supply inherited preservation. Fungibility and demand narrow
the context; measured transfer frequency, latency, throughput and per-transfer
cost now narrow the general quality condition explicitly. Contracts carries the
complete-outcome guarantee or prior authority, and the outcome-derived trigger
covers every stage. Identity forwarding and segment crossings do not apply to
numeric shares. Reserved seats still fail fungibility; flash-sale demand still
fails quality. Source support remains register/survey-mediated.

Historical revision 6, superseded by revision 7 in
`coordination-local-invariants-k428` below. Author and admitter:
`coordination-local-invariants-k426`, under the
catalogue-breadth commission. Historical independence: self-admitted. Returned to
candidate for the material repair of k425, read in full against the guide's
Entry form, Conditional fields, Routing questions and Maintenance, and the
specification's Entry contract, Typed relations, Regrouping and Mining admission.
Both complete positive predicates imply `no` at unchanged question revisions
2 and 1; unknown retrieval remains the union. Unknown well-formedness,
preservation or authority prevents applicability; unknown quality permits only
a bounded probe. Transition and requirement remain mandatory; no replacement,
checkability, process or retirement field triggers. The four baseline
Boundary-effect cases and current-unit regroup duty remain. No recorded
application or
exposure is carried. Admission supplies no independent validation; source
attribution remains register/survey-mediated. A scheduled fresh review reads
this material repair before the next admission slice.
Against general revision 5, bound/effects, the share-sum argument, ordered
transfers, admission and departed-unit rules, initial/in-flight accounting and
the invariant table supply inherited preservation. Fungibility and demand
narrow the context; measured transfer frequency, latency, throughput and cost
narrow quality. The same outcome Authority duty covers bound-allowed requests,
including accepted work even after it has consumed the last available capacity;
keeping a sale counted does not preserve its completion promise. No published
property of chosen values is dropped by this numeric-capacity move, so the form
branch is inapplicable, not exempt from authority. Identity forwarding and graph
crossings do not apply. Both numeric predicates carry their own availability,
fungibility and demand clauses. Reserved seats fail fungibility; flash-sale
demand fails quality. Forces distinguishes the original DM-A pair from the
later Shapiro/2018-overview support without upgrading its access or scope.

Historical revision 7, superseded by revision 8 in
`coordination-local-invariants-k430` below. Author and admitter:
`coordination-local-invariants-k428`, under the
catalogue-breadth commission. Historical independence: self-admitted. Returned to
candidate for k427's material findings and read in full against the guide's
Entry form, Conditional fields, Routing questions and Maintenance, and the
specification's Entry contract, Typed relations, Regrouping and Mining admission.
Both complete positive predicates imply `no` at unchanged question revisions
2 and 1; unknown retrieval remains the union. Unknown well-formedness,
preservation or authority prevents applicability; unknown quality permits only
a bounded probe. Transition and requirement remain mandatory; no replacement,
checkability, process or retirement field triggers. Four baseline Boundary-effect
cases and the current-unit regroup duty remain. No application or exposure is
recorded or carried. Source attribution stays survey/register-mediated; no
primary access, proof, efficacy or performance claim is upgraded. A scheduled
fresh review precedes the next admission slice; no in-session reviewer was spent.
Against general revision 6, bound/effects, the share-sum argument, ordered
transfers, admission/departed-unit rules, initial/in-flight accounting and the
invariant table supply inherited preservation. Fungibility narrows context;
demand and scoped transfer-dependent fractions narrow quality. Outcome Authority
covers all affected requests, allowed or forbidden by the bound, including
accepted work. Form Authority establishes whether a published chosen-value
property is kept or dropped; it is inapplicable only on evidence of no loss,
never because capacity is fungible. Both rows block unknown publication, effects
or owner decisions. Reserved seats still fail fungibility; flash-sale demand
fails quality. The four-unit skew and empty-share checks expose a pooled limit
and vacuous local acceptance; they are unexecuted synthesis. Evidence labels the
requirement branches, qualification and accepted-work duties as new synthesis.

Historical revision 8, superseded by revision 9 in
`coordination-local-invariants-k432` below. Author and admitter:
`coordination-local-invariants-k430`, under the catalogue-breadth commission.
Historical independence: self-admitted. Returned to candidate for the material repairs
of k429 and read in full against the guide's Entry form, Conditional fields,
Routing questions and Maintenance, and the specification's Entry contract,
Typed relations, Regrouping and Mining admission. Both complete predicates
imply `no` at unchanged question revisions 2 and 1; unknown retrieval remains
the union. Unknown well-formedness, preservation or authority prevents
applicability; unknown quality permits only a bounded probe. Transition and
requirement remain mandatory; no replacement, checkability, process or
retirement field triggers. Four baseline Boundary-effect cases and the
current-unit regroup duty remain. No application or exposure is recorded or
carried. Source attribution remains survey/register-mediated; no primary access,
proof, efficacy or performance claim is upgraded. A scheduled fresh review
precedes the next admission slice; no in-session reviewer was spent.
Against general revision 7, bound/effects, the share-sum argument, ordered
transfers, admission/departed-unit rules, initial/in-flight accounting and the
invariant table supply inherited preservation. The same dependency inventory
establishes outcome scope before comparison, including non-threatening
operations and transitive consumers. Any change to the complete published
outcome of an [affected operation](#outcome-scope) at any stage of this move
requires the contract owner's prior authorisation in the requirement record.
Fungibility narrows context; demand and expected/measured locally uncovered
request fractions narrow quality. Coverage is classified at arrival before
handling, so waiting or refusing without attempting transfer cannot shrink the
numerator. Actual transfers remain separate. Form Authority stays conditional
on established publication/effects, not fungibility. Reserved seats fail
fungibility; flash-sale demand fails quality. The four-unit arithmetic and
empty-share checks are unexecuted synthesis, not measured thresholds.

Historical revision 9, superseded by revision 10 in
`coordination-local-invariants-k434` below. Author and admitter:
`coordination-local-invariants-k432`, under the catalogue-breadth commission.
Historical independence: self-admitted. Returned to candidate for k431's material
findings and read in full against the guide's Entry form, Conditional fields,
Routing questions and Maintenance, and the specification's Entry contract,
Typed relations, Regrouping and Mining admission. Both complete positive
predicates imply `no` at unchanged question revisions 2 and 1; unknown retrieval
remains the union. Unknown well-formedness, preservation or authority prevents
applicability; unknown quality permits only a bounded probe. Transition and
requirement remain mandatory; no replacement, checkability, process or retirement
field triggers. The four baseline Boundary-effect cases and current-unit regroup
duty remain. No application or exposure is recorded or carried. Source support
remains survey/register-mediated; no primary access, proof, efficacy or
performance claim is upgraded. A scheduled fresh review precedes the next
admission slice; no in-session reviewer was spent.
The dependency inventory begins with the baseline, extends as local rules,
assignments and protocols are specified, and is completed or reopened before
outcome comparison and any execution, including mixed-state migration, pauses
and recovery. Unresolved dependency scope shares the canonical Authority unknown
rule. Complete published outcomes still require preservation or prior owner
authorisation, independently of threatening effects or predicted changes.
Against General revision 8, bound/effects, the share-sum argument, ordered
transfers, admission/departed-unit rules, initial/in-flight accounting and the
invariant table supply inherited preservation. Fungibility narrows context;
demand and per-scope expected/measured uncovered fractions narrow quality.
The first serialized admission check uses currently spendable capacity after
earlier reservations/debits, before transfer or handling for that request, and
reserves/debits covered capacity in that check. Retries retain its classification;
completed prior transfers affect capacity and later transfers do not reclassify.
Actual transfer costs and independent local benefit remain separate. Reserved
seats fail fungibility; flash-sale demand fails quality. Form Authority remains
conditional on established publication/effects. The illustrations are unexecuted
synthesis, not proof, measured thresholds or results.

Historical revision 10, superseded by revision 11 in
`coordination-local-invariants-k436` below. Author and admitter:
`coordination-local-invariants-k434`, under the repository owner's commission
for catalogue-breadth admission leaves (`catalogue-breadth-k20`).
Historical independence: self-admitted. Returned to candidate for k433's material
findings and read in full against the guide's Entry form, Conditional fields,
Routing questions and Maintenance, and the specification's Entry contract,
Typed relations, Regrouping and Mining admission. Both complete positive
predicates imply `no` at unchanged question revisions 2 and 1; unknown retrieval
remains the union. Unknown well-formedness, preservation or authority prevents
applicability; unknown quality permits only a bounded probe. Transition and
requirement remain mandatory; no replacement, checkability, process or retirement
field triggers. The four baseline Boundary-effect cases and current-unit regroup
duty remain. No application or exposure is recorded or carried. Source support
remains survey/register-mediated; no primary access, proof, efficacy or
performance claim is upgraded. A scheduled fresh review precedes the next
admission slice; no in-session reviewer was spent.
General revision 9's shared
[inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order)
governs every current use. Against that revision, the bound/effects,
[request identity and accounting](#request-accounting), ordered transfers,
admission/departed-unit rules, initial/in-flight accounting and invariant table
supply inherited preservation. Fungibility narrows context; demand and
[local-share quality](#local-quality) narrow quality. Stable logical identity
and per-unit first-check records identify retries; a new receiving unit has
its own classification, and handoff excludes duplicate commitment. Request
holds are inside allocated shares, unavailable to other work, committed or
safely released once, and carried through recovery with request records.
Classification grants no capacity on retry after release; local benefit still
requires observed completions and accounts for later waits/refusals.
Reserved seats fail fungibility; flash-sale demand fails quality. Form Authority
is conditional on publication/effects. Accounting cases are unexecuted
illustrations, not model checks, proofs, measured thresholds or results.

Historical revision 11, superseded by revision 12 in
`coordination-local-invariants-k438` below. Author and admitter:
`coordination-local-invariants-k436`, under the repository owner's commission
for catalogue-breadth admission leaves (`catalogue-breadth-k20`).
Historical independence: self-admitted. Returned to candidate for k435's material
findings and read in full against the guide's Entry form, Conditional fields,
Routing questions and Maintenance, and the specification's Entry contract,
Typed relations, Regrouping and Mining admission. Both complete positive
predicates imply `no` at unchanged question revisions 2 and 1; unknown retrieval
remains the union. Unknown well-formedness, preservation or authority prevents
applicability; unknown quality permits only a bounded probe under the shared
inventory and Authority rule. Transition and requirement remain mandatory; no
replacement, checkability, process or retirement field triggers. The four
baseline Boundary-effect cases and current-unit regroup duty remain. No
application or exposure is recorded or carried. Source support remains
survey/register-mediated; no primary access, proof, efficacy or performance
claim is upgraded. A scheduled fresh review precedes the next admission slice;
no in-session reviewer was spent.
General revision 10's shared
[inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order)
governs experiments and live application. Bound/effects, disjoint allocations,
[request identity and accounting](#request-accounting), ordered/settled transfers,
admission/departed-unit rules, initial/in-flight accounting and the invariant
table supply inherited preservation. Fungibility narrows context; demand and
[local-share quality](#local-quality) narrow quality. First-check cohorts
exclude replay-only receipts and retain retry classification/cohort; service-
interval benefit includes admission-requiring carry-over work and reports
attempt costs. A direct debit atomically commits the effect and durable result;
deferred effects use holds. Holds remain inside the current holder's allocation,
including returned central allocations, and commit/release once after old-holder
actions are excluded. Transfer settlement excludes late debit/credit before
return; uncertainty supplies no free capacity. Reserved seats fail fungibility;
flash-sale demand fails quality. Form Authority depends on publication/effects.
These are semantic admission judgments and unexecuted accounting illustrations,
not model checks, protocol proofs, measured thresholds or results.

Historical revision 12, superseded by revision 13 in
`coordination-local-invariants-k440` below. Author and admitter: `coordination-local-invariants-k438`, under the
repository owner's commission for catalogue-breadth admission leaves
(`catalogue-breadth-k20`). Historical independence: self-admitted. Returned to candidate
for k437's material findings and read in full against the guide's Selection,
Entry form, Conditional fields and Maintenance and the specification's Entry
contract, Typed relations, Regrouping and Mining admission. Both complete
positive predicates imply `no` at unchanged question revisions 2 and 1;
unknown retrieval remains their union. Unknown well-formedness, preservation
or Authority prevents applicability; quality alone may remain unknown only
for the bounded-quality-probe path. Transition and requirement remain
mandatory; no replacement, checkability, process or retirement field triggers.
Four baseline Boundary-effect cases and the current-unit regroup duty remain.
No application or exposure is recorded or carried. Evidence remains survey/
register-mediated; no primary access, protocol proof, efficacy or performance
claim is upgraded. A scheduled fresh review precedes the next admission slice;
no in-session reviewer was spent.
General revision 11's [inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order)
and [bounded quality probes](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#quality-probe)
govern experiments and the explicit live quality-only branch. Bound/effects,
disjoint allocations, [request identity and accounting](#request-accounting),
agreed transfers, membership, existing/in-flight accounting and the invariant
table supply inherited preservation. Every allocation change/end uses one
identified transfer/hold lifecycle; departure resolves past commitments as well
as excluding future actions, and retirement requires zero free/held capacity
and no charged unsettled transfer. Uncertainty retains custody and withholds
capacity. Fungibility and demand narrow context/quality. [Local-share quality](#local-quality)
retains General's all-received service gate (including protected replays) and
adds admission-benefit/first-check tests without admitting replay dilution.
Quality weighs withheld capacity and record retention/handoff costs. Reserved
seats still fail fungibility; flash-sale demand fails quality. Form Authority
remains conditional on established publication/effects. Illustrations are
unexecuted accounting, not verified protocols or measured benefits.

Historical revision 13, superseded by revision 14 in
`coordination-local-invariants-k442` below. Author and admitter: `coordination-local-invariants-k440`, under the
repository owner's commission for catalogue-breadth admission leaves
(`catalogue-breadth-k20`). Historical independence: self-admitted. Returned to candidate
for k439's material findings and read in full against the guide's Selection,
Entry form, Conditional fields and Maintenance and the specification's Entry
contract, Typed relations, Regrouping and Mining admission. Both complete
positive predicates imply `no` at unchanged question revisions 2 and 1;
unknown retrieval remains their union. Unknown well-formedness, preservation
or Authority prevents applicability. Only quality unknown permits a bounded
probe, under the canonical prior checks. Transition and requirement remain
mandatory; no replacement, checkability, process or retirement field triggers.
The four baseline Boundary-effect cases and current-unit regroup duty remain.
No application or exposure is recorded or carried. Support remains survey/
register-mediated; no primary access, protocol proof, efficacy or performance
claim is upgraded. A scheduled fresh review precedes the next admission slice;
no in-session reviewer was spent.
General revision 12's [inventory ordering](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#inventory-order),
[bounded quality probes](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#quality-probe)
and [quality verdict](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#quality-verdict)
govern activity and empty required evidence populations. [Local-share quality](#local-quality)
inherits protected service and separate reporting, while first-check cohorts
and admission-benefit populations narrow numeric quality. [Request identity
and accounting](#request-accounting) requires exact custody of all remaining
capacity, exclusion/reconciliation before a held source debit, and once-only
committed restoration to an active holder or unavailable pending credit in
transit. Its rule covers every capacity change and holder change/end; unknown
settlement withholds capacity without releasing the published-outcome duty.
Transition qualification precedes live probes and rollout. Fungibility/demand,
route and alternative predicates are unchanged. Reserved seats still fail
fungibility; flash-sale demand fails quality. Illustrations remain unexecuted
arithmetic, not a verified protocol or measured benefit.

**Current admission, revision 14.** Author and admitter: `coordination-local-invariants-k442`, under the
repository owner's commission for catalogue-breadth admission leaves
(`catalogue-breadth-k20`). Independence: **self-admitted**. Returned to candidate
for k441's material findings and read in full against guide Selection, Entry
form, Conditional fields and Maintenance and specification Entry contract,
Typed relations, Regrouping and Mining admission. Both complete positive
predicates imply `no` at unchanged question revisions 2 and 1; unknown
retrieval remains their union. Unknown well-formedness, preservation or
Authority prevents applicability; quality alone unknown permits only the
canonical bounded probe. Transition and requirement remain mandatory; no
replacement, checkability, process or retirement field triggers. The four
Boundary-effect cases and baseline regroup duty remain. No application or
exposure is recorded or carried. Evidence remains survey/register-mediated;
no primary access, protocol proof, efficacy or performance claim is upgraded.
A scheduled review precedes the next admission slice; no in-session reviewer
was spent.
General revision 13's [quality verdict](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#quality-verdict)
governs every applicable quality condition, including transfer and lifecycle
observations. [Local-share quality](#local-quality) owns identity resolution
before cohort entry and separate protected service/admission benefit.
[Request identity and accounting](#request-accounting) retains exact custody,
exclusion before held debit and committed restoration. Its [successor authority](#hold-successor)
rule covers held settlement by destination credit or agreed return, including
return to an active source with old attempts still excluded. Unknown authority
withholds the recorded hold; it does not authorise commit/release. The
`specialises` row maps the inherited verdict and [bounded quality probes](entry-strengthen-a-cross-owner-invariant-into-local-ones.md#quality-probe)
to Selection, Application and Check, including prior Transition qualification;
Evidence identifies authored duties as synthesis. Fungibility/demand, route
and alternative predicates are unchanged. Reserved seats fail fungibility;
flash-sale demand fails quality. Cases remain unexecuted arithmetic, not a
verified protocol or measured benefit.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `seed-transactional-coordination-k153` linked the now-admitted
keep-the-coordination (DM C41) alternative; no claim changed. An editorial
change by `seed-accepted-anomalies-k158` linked the now-admitted
bound-the-violation-and-compensate entry (DM C63), in the contraindication
and in Relations; no claim changed. Revision 2, by
`coordination-local-invariants-k371`, merging the catalogue-coordination
register's CC-05: the `specialises` row to
strengthen-a-cross-owner-invariant-into-local-ones, inheriting that entry's
predicate and naming the two conditions not stated here before (a unit
accepts nothing before its share is agreed, and a departed unit's share is
not reused while that unit may still act); the Boundary effect, which
revision 1 gave as none, though a central counter's per-operation check is
divided among the shares; an evidence row for Shapiro et al.'s local
invariant and escrow sentences and the overview's Bounded Counter; a note on
the Balegas et al. row; and, editorially, a link to that entry in the
identity contraindication. Revision 1 had no recorded application, so no
exposure is carried.

Revision 3 by `coordination-local-invariants-k420`: the inherited admission,
departed-unit and initial-state conditions now appear in Selection, Application,
Contracts and checks; the `specialises` mapping distinguishes narrowed conditions
and the general stranded-portion cost; the exhausted-share requirement branch
names every changed published outcome, with timing, ordering and retry terms;
identity alternatives distinguish local
refusal from routing to a writer; the Boundary effect includes several baseline
holders with a regroup, and an unknown baseline reserves it; the Transition
names the holder of unmoved capacity in each baseline shape. Material revision,
with full admission repeated and no exposure carried.

Revision 4 by `coordination-local-invariants-k422`: complete global-capacity
refusal/delay scope, including transit, withheld rights, insufficient non-empty
shares and migration/recovery; identity alternatives no longer reinterpret
the single-writer predicate per portion; escrow attribution scoped to the
register. Material revision with full admission repeated and no exposure carried.

Revision 5 by `coordination-local-invariants-k424`: measured transfer latency,
throughput, frequency and per-transfer cost in loadable quality/application/check
fields; complete published outcomes or prior authority in Contracts;
outcome-derived refusal/delay trigger and corrected specialises mapping. Material
revision, with full admission repeated and no exposure carried.

Revision 6 by `coordination-local-invariants-k426`: the same outcome-based
authority duty as general revision 5, including
accepted work; explicit form-branch inapplicability; a self-contained
step-coordination predicate; original versus later support distinguished in
Forces. Classification alone cannot authorise dropping a published promise.
Material revision, with full admission repeated and no exposure carried.

Revision 7 by `coordination-local-invariants-k428`: all-affected-operation
outcome duty; established publication/effect/authority qualification and explicit
unknown consequences; conditional inherited form authority in Shares. Shares
also carries per-unit/protected-class transfer-dependent request limits and
local-benefit tests; current evidence labels and the admission index are repaired.
Material revision, with full admission repeated and no exposure carried.

Revision 8 by `coordination-local-invariants-k430`: the inherited dependency-based
outcome scope uses operation consistently; scoped quality compares expected
and measured locally uncovered request fractions, classified by share coverage
at arrival before any handling decision, independently of actual transfers.
History continuations/index labels are repaired editorially. Material revision,
with full admission repeated and no exposure carried.

Revision 9 by `coordination-local-invariants-k432`: dependency inventories
are extended as protocols are specified and completed/reopened before outcome
comparison and execution, including migration and recovery. The repeated unknown
rule includes dependency scope. Locally uncovered requests use currently spendable
capacity in the first serialized admission check, with atomic debit/reservation
and stable retry classification; prior transfers affect capacity and later ones
do not reclassify the request. Material revision, with full admission repeated
and no exposure carried. Locator/disposition labels are editorial repairs.

Revision 10 by `coordination-local-invariants-k434`: one shared inventory
ordering contract distinguishes provisional design analysis and isolated
experiments from published-outcome findings and live application, with references
from every current duty. Stable request identity, per-receiving-unit retry
classification, commitment/handoff and request-hold lifecycle/accounting are
explicit; holds differ from the unmoved allocation. Material revision with
full admission repeated and no exposure carried. Historical record labels are
editorial repairs; source support and route predicates are unchanged.

Revision 11 by `coordination-local-invariants-k436`: explicit isolated
experiment uses and preservation comparison before the first live move. Canonical local-share quality defines first-check cohorts, separate replay
and carry-over reporting and service-interval benefit. Direct debits require
atomic effect/debit/result commitment; deferred effects use holds. Commitment
and release follow the current accounting holder, including the central counter;
transfer settlement excludes late old debit/credit before return.
Material revision with full admission repeated and no exposure carried.
Locator-table structure and historical record labels are editorial repairs;
source support, question revisions and route predicates are unchanged.


Revision 12 by `coordination-local-invariants-k438`: one allocation-change/end rule covers live-hold handoff, departure, retirement and recovery; capacity and records retain custody under uncertainty. Inherited all-received replay-service gate and separate admission benefit; explicit isolated/live quality-probe branch; lifecycle costs in Selection, Forces, Costs and falsifiers. Material revision with repeated full admission and no exposure carried. Source support, question revisions and route/alternative predicates are unchanged.

Revision 13 by `coordination-local-invariants-k440`: exclusion/reconciliation
before a held source debit, exact capacity custody including committed
restoration and pending credits, transition qualification before live probes,
and a canonical empty-required-evidence verdict. Inherited reporting is an
editorial clarification. Material revision with repeated full admission and
no exposure carried; source support and predicates are unchanged.

Revision 14 by `coordination-local-invariants-k442`: successor authority for
held settlement by credit or agreed return, identity resolution before cohort
entry, and General's verdict for every applicable quality condition. Inherited
relation mapping, falsifier wording and synthesis attribution are editorial
alignments. Material revision with full admission repeated and no exposure
carried; predicates/source grades unchanged.

Editorial update by `coordination-local-invariants-k445`: historical
admission labels name their immediate substantive successor under the
evidence register's admission-record rule. Substantive revision 14 is retained.
The allocation example explicitly returns B's three free credits before
retirement; Application and preservation summaries point to the existing
successor-authority and identity/cohort contracts. These clarify existing
duties without adding a mechanism, scope or guarantee.
No recorded exposure exists to carry; active, self-admitted and untested
remain. The external editorial locator record identifies the exact text.

**Agent premise.** Sizing shares from demand and checking a transfer protocol
under concurrent scenarios are enumerable work that an agent could do
repeatedly as demand shifts. That is a hypothesis for the trials. The
fungibility of the quantity and the owner's acceptance of refusals at an
exhausted share are facts of the domain, not things an agent supplies.

## Examples

**Invented positive case.** An invented cloud-credit service lets customers
spend prepaid compute credits in four regions. Each region holds a share of a
customer's balance, sized by that customer's recent use there, and spends
from it without asking the others. When a share runs low, the region requests
a transfer from the region with the most unused credit. Credits are fungible,
use is steady, and the published promise is only that spending never exceeds
the balance.

**Invented scoped-transfer check.** Four units receive equal request volumes
in one protected class during a stated interval. Suppose the campaign justifies
a locally uncovered request fraction limit of one third at each unit. Fractions
0, 0, 0 and 1 pool to one quarter, yet the fourth unit fails its limit and
provides no local completions when cut off. Fractions of one quarter at each
unit pass that fraction test but still owe the local-benefit, latency, cost and
published-outcome checks. A unit with an empty share accepts nothing locally;
that establishes no required local benefit. These are unexecuted arithmetic
illustrations, not measured thresholds or results.

**Invented first-check classification.** A unit has five spendable credits and
receives two concurrent requests to spend five each. Its first serialized check
covers one and holds five (or atomically commits and debits the effect); the
other is locally uncovered, even if
it is refused without requesting a transfer. A later transfer lets the second
request complete, but its retries retain the uncovered classification. In a
separate case, a transfer completed before the first check increases the balance
that check uses and may make a request covered. A transfer after that check does
not reclassify it. These are unexecuted illustrations of the measurement rule,
not an implementation, model, performance result or source case.

**Invented retry and hold accounting.** A unit has an allocated share of eight
credits. Holding five for request R leaves three spendable; the allocated
share remains eight. A same-unit retry of R uses its existing identity and
hold, not another five credits. If R commits, its hold becomes five consumed
credits, the share becomes three, and remaining capacity falls by five once.
If instead R is cancelled before commitment and all old attempts are excluded,
release the hold: the share is still eight and all eight are spendable.
A timeout without that exclusion leaves five held and only three spendable.
Returning the share to the counter counts eight, with the five-credit hold
still unavailable, rather than eight plus five or only three.

After a safe release, another request may consume the eight free credits.
If the published retry terms allow R to try again, it must check the now-empty
balance. Its original covered classification remains a first-check observation;
its later wait/refusal is recorded against local completion and benefit.
If R arrives at a different unit while its former attempt is unresolved,
[local-share quality](#local-quality) keeps it outside that unit's first-check
cohort, regardless of its free capacity; its service is still recorded. If the
former hold is safely released and R then needs a new admission at a unit with
no spendable credit, that unit records its own uncovered first check once. These are unexecuted accounting illustrations,
not a protocol implementation, proof or performance result.

**Invented allocation handoff and retirement.** The unmoved holder has eight
credits: five held for R and three free; successor B initially has no capacity.
Stopping its last unit's admissions
leaves that allocation intact. An identified three-credit transfer debits its
free capacity, counts three in transit and credits successor B once; five
remain held at the old holder. R's live-hold handoff transfers five from the
old allocation only after former commitment/release is excluded and prior
commitment reconciled; then five are held in transit and credited as held
at B, carrying request records and excluding late transfer actions. If that
exclusion is unknown, five stay held at the source; no transit debit occurs.
Uncertain earlier commitment withholds that five and permits no second
admission, including after the former unit departs. Only after settlement,
with the old allocation empty and no transfer charged to it, can it retire;
its retry/message records survive. B then commits R once (three free remain)
or safely releases it (eight free), never both. In an alternative branch before
the held credit, exclude credit to B and return B's three free credits to the
still-active source in an identified transfer: debit B, count three in transit,
then settle the source credit once. B now has no free capacity or holds and
no unsettled transfer charged to it, so it can retire; its records survive.
The source has three free credits and five remain held in transit. An agreed
return then settles the five held at the still-active source
under [successor authority](#hold-successor): three free plus five held remain
eight. The source may commit once under the newly established custody (three
remain) or safely release (eight free); its superseded attempt stays excluded.
If that authority is unknown, five remain held in transit and three free at the
source; no commit or release is authorised. These are alternative unexecuted
accounting branches, not a verified implementation.

**Invented direct commitment and recovery.** A unit's eight-credit allocation
direct-debits five only in the atomic transaction that commits R's effect and
result: three remain. A timeout after that transaction replays R's result,
including at another unit, without another debit or release; an effect still
awaiting commitment instead holds five and leaves three free. If that held
allocation returns to the counter, eight return including the hold. A later
commit consumes five there and leaves three; a safe release instead leaves
eight free there. The former unit can do neither after handoff. A returned
three-credit transfer is credited once only after old receiver credit is
excluded; a late copy cannot add three again. Uncertain settlement stays
unavailable. These are unexecuted illustrations, not a verified protocol.

**Invented replay and interval accounting.** Unit B receives 100 committed-
result replays and ten fresh requests against an empty share. Its first-check
cohort has ten requests, all uncovered: 10/10, not 10/110. Replays are reported
separately and establish no fresh-admission benefit. A same-unit retry in the
next interval retains its old cohort/classification, adds no new first-check
observation, but is counted in that interval's admission-requiring receipts
and benefit, with its attempt costs separately. If that interval has only
carry-over work, the first-check fraction is undefined; its service benefit
still needs observation. If the requirement protects replay latency, a replay-only interval with slow
responses fails its service gate even though replays make no capacity cohort.
A fast replay-only interval can pass its service gate; if admission benefit
or a first-check fraction is required there, those conditions remain unknown
under General's quality verdict. If neither applies on requirement evidence,
the service-only scope can pass without that admission claim.
If the requirement excludes that service, cite that scope evidence; separate
reporting alone supplies none. These are unexecuted arithmetic illustrations.

**Invented contrast.** An invented flash-sale site sells 500 units of one
product, and nearly all buyers arrive at one region in the first minute. The
quantity is fungible, unlike the near miss's seats. The failing condition is
the stranded-capacity condition: the busy region exhausts its share at once
and waits for a transfer on almost every sale, while the other regions' shares
sit unused. Keeping one coordinated counter is the better choice.
