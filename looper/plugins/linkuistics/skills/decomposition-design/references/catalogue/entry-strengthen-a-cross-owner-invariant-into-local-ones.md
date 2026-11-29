---
id: strengthen-a-cross-owner-invariant-into-local-ones
substantive-revision: 13
title: Strengthen a cross-owner invariant into local invariants that imply it (segmented invariant confluence)
kind: re-conception
entanglements: [split-invariant, step-coordination]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [segmented invariant confluence]
conditional: [transition, requirement]
---

# Strengthen a cross-owner invariant into local invariants that imply it

Adapted from candidate CC-05 of the catalogue-coordination mining register
(`docs/research/catalogue-coordination-a.md` in the Grove repository), which
read Shapiro et al.'s study of replicated data types, Bailis et al.'s
invariant confluence in full, the named sections of Whittaker & Hellerstein's
segmented invariant confluence, and the 2018 encyclopedia overview of replicated
data types. All four are summarise-only, so this entry summarises them and quotes
only the register. The cases below are invented. They are not executions or
results. Selection comes first: read the route for your tag, its
preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules that
this entry answers to.

Several **owners**, such as replicas, regions or services, each accept
operations on shared data, and an invariant over that data, such as "no two
records share an identifier" or "the graph has no cycle", cannot be checked
from any one owner's state. So every operation that could break it
coordinates: it goes to a central allocator, or the owners agree before it
completes. The move replaces that invariant, for the purpose of accepting an
operation, with a **local condition** at each owner: a stronger rule that the
owner checks from its own state and any agreed **assignment**, such as its
portion of a namespace or the segment of the state space currently in force,
chosen so that any states that meet their owners' conditions merge into a
state that meets the invariant. An operation that its owner's condition admits
completes without agreement. A counter rule based on an owner's own increments
and decrements needs no transfer while it admits only spending that owner's
credit. Our graph variant uses an agreed fixed order; the source's monotonic
DAG instead adds edges along an existing path. Agreement remains for assignment
changes, segment crossings and any
exceptional operations that the chosen policy keeps coordinated.

The stronger rule refuses some operations that the invariant would allow: an
owner whose condition forbids an operation refuses it or waits for an agreed
change, unless a stated exception policy serves it through the coordinated
check. Sending every write on a named portion to that portion's writer is a
partition-and-route alternative, defined below without an admitted entry.
Forwarding a named exception to an owner that checks its own condition is
allowed here only within a named forwarding-frequency limit for the expected
arrival mix at each receiving owner and protected traffic class; routing every
write that way is outside this entry's scope. Any change to the complete
published outcome of an [affected operation](#outcome-scope) at any stage of
this move requires the contract owner's prior authorisation in the requirement
record. The
[requirement change](#requirement-change) branch earns no preservation credit
for a changed outcome. Choosing the condition is the designer's work, and no
source gives a method for it.

## Selection

**Entanglement.** An invented parcel carrier issues a tracking number for
every parcel at one of forty depots. The published promise is that no two
parcels share a tracking number. Every depot asks one central allocator for
the next number, so when the link to the allocator is slow or down, depots
stop accepting parcels, though no two depots ever needed the same number.

### Route: split-invariant

**Choose when:** An invariant constrains data that several owners update, and
no owner can check it from its own state; a required availability or latency
bound forbids routing every threatening operation through one owner; a local
condition can be stated for each owner, which that owner checks from its own
state and any agreed assignment alone, together with an argument that states
meeting their owners' conditions, merged as the owners' states are merged,
meet the invariant; the receiving owner decides locally and may refuse or
wait when its condition fails, with the expected fraction of operations
forwarded to another portion's writer, measured over all logical requests
received by each owner in each traffic class protected by the requirement
within the stated workload interval or scenario, within a named limit that leaves the
required local availability or latency benefit, rather than routing every write
to that writer; and refusals, agreed changes and coordinated
exceptions stay within named outcome and cost limits. Check
[the preconditions](#conditions), especially the implication condition and
the existing-state condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The local invariant that implies the global one, the counter rule and
the path-derived monotonic DAG rule are Shapiro et al.'s; our fixed-order graph
variant and its crossing protocol are synthesis. The namespace partition and
its membership are Bailis et al.'s; segments with
synchronisation only to cross them are Whittaker & Hellerstein's; all via the
register's CC-05. The limit on refusals, changes and exceptions, and the existing-state
condition, are our synthesis.

**Routing answer:** no.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. Where it can, a single owner is simpler, and the yes-stream
entries apply. Where it cannot, the move replaces the shared check with a
local one at each owner, so that each owner serialises only its own
operations against its own condition. Assignment changes, segment crossings
and any coordinated exceptions retain their agreed check.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: step-coordination

**Choose when:** Operations that could break an invariant over shared data
are agreed across owners, or sent to one allocator, before each completes;
the promise that callers rely on is that the invariant holds, not that each
operation is agreed with every owner; an invariant constrains data that several
owners update, and no owner can check it from its own state; a required
availability or latency bound forbids routing every threatening operation
through one owner; a local condition can be stated for each owner, which that
owner checks from its own state and any agreed assignment alone, together with
an argument that states meeting their owners' conditions, merged as the owners'
states are merged, meet the invariant; the receiving owner decides locally and
may refuse or wait when its condition fails, with the expected fraction of
operations forwarded to another portion's writer, measured over all logical
requests received by each owner in each traffic class protected by the
requirement within the stated workload interval or scenario, within a named
limit that leaves the required local availability or latency benefit, rather
than routing every write to that writer; and refusals, agreed changes and
coordinated exceptions stay within named outcome and cost limits. Check
[the preconditions](#conditions).

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; Whittaker & Hellerstein's servers that "act without any coordination"
within a segment and "synchronize only to transition across segment
boundaries".

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering or agreement is required by the external promise. The move applies
where it is not: the promise is the invariant, and agreement on each
operation was only how the invariant was checked. Agreement remains for changes
and any coordinated exceptions, rather than every operation. Where a caller is
promised agreement on each
operation itself, such as one global order of issued numbers, the yes-stream
entries apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent; the trigger is who holds the check
in the baseline. Where the owners check the invariant by agreeing among
themselves, no unit held it alone: each owner keeps the operations it
accepts, now under its own condition, and nothing is separated. Where one
unit, such as a central allocator or a central counter, checks every
threatening operation, its per-operation check is divided among the owners'
conditions, and a responsibility under one owner is separated; that unit, or
another, keeps any coordinated exceptions and changes. Where several baseline
units each hold a check for their group of owners, dividing those checks also
separates responsibilities: combining those current check-holding units under
one owner is the regroup alternative in Relations. An unknown baseline reserves
that counter until the holders are identified. No regroup is owed for a known
single check holder, since there are no baseline check-holding units to combine,
or for agreement among owners, since nothing is separated. Keeping one owner
for every threatening
operation is an ordinary alternative (see [Relations](#relations)), and
returning the check to one coordinator after the move is the inverse.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes.

<a id="outcome-scope"></a>
**Outcome scope.** An affected operation is any operation whose published
outcome depends, directly or transitively, on state, chosen values, admission
checks or coordination protocols that this move partitions, relocates or
changes. Include operations whether or not they threaten the invariant,
whether it allows or forbids them, and whether their outcomes are predicted
to change. Follow [inventory ordering](#inventory-order) for this scope.
Unknown dependency scope,
publication, proposed effect or owner decision prevents applicability; absence
of evidence does not establish an unchanged or unpublished promise.

<a id="forwarding-quality"></a>
**Forwarding quality.** For each receiving owner and each traffic class
protected by the named availability or latency requirement, state the workload
interval or scenario and the maximum forwarded fraction consistent with that
requirement. In each such scope, count each logical request once, with stable
identity and records that recognise retries throughout the published retry
scope. The denominator is every logical request received by that owner in that
class during that interval or scenario, including forwarded-in requests,
local waits and refusals. The numerator is those it sends to another portion's
writer at least once in that scope, including stale re-forwarding. A request
received by a different owner, or in another interval, is counted once in that
receiving scope too; records suppress duplicates within a scope, not receipts
in other scopes. Compare expected and measured fractions with each limit,
using [inventory ordering](#inventory-order) for experiments and live activity.
Pooling owners or classes cannot establish local benefit. Independently record
local completions, waits/refusals, latency and throughput in each required
scope against its named benefit. Repeat requests served by returning an
already completed operation's result, and retries of unfinished operations,
remain in the all-received service check wherever the requirement protects
them. Report repeat-result service separately from work newly admitted under
the local condition, without exempting either from applicable latency,
throughput and outcome limits. Returning an existing result establishes no
benefit for admitting new work. Any service
outside a required benefit scope needs evidence from that requirement; an
accounting classification is no exemption. Exceeding any required limit fails this condition even when an aggregate
passes; assess partition-and-route or keep coordination. No universal fraction
is acceptable, and the prototype's decrement-mix figure supplies none.

<a id="quality-verdict"></a>
**Quality verdict (both entries).** Identify each quality condition's applicable
scopes from the named requirement before observing the workload. Satisfaction
requires the evidence that condition calls for. Any absent required observation,
including an empty observation population, leaves that condition unknown; it
supplies no success and is not a measured failure. A measured zero event count
can satisfy a count limit, but supplies no per-event observation for events that
did not occur. An observed required-limit violation fails that condition.
Excluding a scope from a condition needs evidence from the requirement, not an
empty observation or accounting classification. A service-only scope can pass
when its service conditions are satisfied, without establishing a fraction or
benefit for newly admitted work; an absent required service observation still
leaves its condition unknown. Claim quality only when every applicable condition
is satisfied; otherwise retain each failed or unknown condition explicitly.
Quality alone remaining unknown permits only the [bounded quality probe](#quality-probe)
path.

<a id="inventory-order"></a>
**Inventory ordering (both this entry and Shares).** Begin the inventory from
the baseline dependencies and extend it as the proposed local rules,
assignments and protocols are specified, including mixed-state, pause and
recovery protocols. Complete it from all dependencies the proposed design
changes over every planned stage of application, migration and recovery before
making a finding that complete published outcomes are preserved or changed,
or applying any stage to the system. Provisional protocol choices, local
refusal analysis, quality estimates and isolated experiments may inform the
design while the inventory grows; they establish neither complete outcome
scope nor authority to change behaviour. An isolated experiment uses a model
or disposable test state and cannot affect the system or its published
outcomes. Any later design or protocol change reopens the inventory and
published-outcome comparison before a new finding or further application.
Every Application step describes proposed design until this rule and the
Authority conditions are discharged. Every experiment, scenario run,
measurement or probe prescribed below in either entry uses isolated state as
defined here, except an explicitly selected [bounded quality probe](#quality-probe).
Complete the inventory and published-outcome comparison before
crediting such a run as complete preservation evidence, then finish those
checks before the first live move. A live probe, fault injection or measurement
that changes behaviour is application and needs the same prior inventory,
comparison and Authority discharge; a test label supplies none of these.
Passive observation may inform estimates but supplies no authority to change
behaviour. Reopen the inventory also when baseline dependencies or published
contracts change during the campaign.

<a id="quality-probe"></a>
**Bounded quality probes (both entries).** Only a quality unknown, with
well-formedness, preservation and Authority already established, permits this
probe path. Choose isolated state when it can supply the needed evidence;
where live traffic is needed, explicitly name a bounded live quality probe.
Before its first changed behaviour, discharge [inventory ordering](#inventory-order)
and compare complete published outcomes, with prior owner authorisation for
any change. Discharge the Transition's mixed-state preservation check for
every composition the probe will expose, including its supported stopping
state and recovery protocol, before that first changed behaviour. Shares'
Transition includes disjoint unmoved allocation and exact custody under its
[request identity and accounting](entry-split-a-numeric-bound-into-shares.md#request-accounting).
Record the receiving owners/classes, traffic and duration bounds,
quality limits, observation, stopping condition and recovery protocol within
the campaign's work and judge limits. Stop and recover when a bound fails;
reopen inventory/comparison for any protocol or contract change. A probe
supplies observations in that scope, not prior preservation credit or blanket
applicability. Passive observation can inform quality without this live change.

**Signals:**

- `split-invariant`: a rule over values or a structure that several owners
  create, such as unique identifiers or a graph without cycles, is checked by
  one allocator or by agreement on every operation, though few pairs of
  operations could ever break it together.
- `split-invariant`: the operation–invariant table names a non-confluent pair
  over values or a structure that the owners create or change.
- `step-coordination`: issuing an identifier or adding a link takes a round
  trip to one allocator or a consensus round, and an outage of it stops
  operations at owners that would not have conflicted.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The invariant, every operation that can threaten it with its effect, and how the owners' states merge are written down | Well-formedness | List the operations from the code and the interfaces; state the merge, such as the union of issued identifiers or of added edges. An unlisted operation keeps coordinating |
| Each owner has a local condition, checked from its own state and any assignment alone, and an argument shows that states meeting their owners' conditions, merged as stated, meet the invariant | Well-formedness | Write the condition and the argument. A check that reads the invariant itself against an owner's possibly stale copy of the others' state is not such a condition: two owners can each pass it and merge into a violation (see the near miss). No source gives a method for finding a condition; where none is found, the move does not apply |
| Every change of assignment or common rule, segment crossing and coordinated exception keeps the argument true while it happens | Preservation | Name the participants, what their conditions can admit concurrently, and the protocol that excludes conflicting local admissions until the exception completes. A stale global check is insufficient. A portion transfer excludes further old-owner admissions and resolves in-flight work before the receiver acts; the receiver obtains the used identity set or equivalent exclusions as well as unused rights under the agreed assignment. A counter-credit transfer stops the giver spending what it gives before the receiver starts; an exceptional decrement spends transferred credit, never credit still spendable elsewhere. Without credit to transfer, that counter refuses or waits for new local credit. For our fixed-order graph, a contrary edge needs a crossing to a compatible order before admission, or is refused. A crossing stops old-segment admissions at all owners, accounts for in-flight operations and merges, agrees a new segment with a valid starting state, and only then resumes; mixing incompatible rules is forbidden. A forwarded identity exception requires its destination to own the portion and check its own condition under current agreed membership and assignment. An old destination admits nothing after handoff; a stale request is re-forwarded or refused under its stated policy and complete published outcome. Resolve accepted work under the outcome duty. Any change to the complete published outcome of an [affected operation](#outcome-scope) at any stage of this move requires the contract owner's prior authorisation in the requirement record. |
| Each owner is admitted before acting under its condition, and whoever agrees assignments or common rules knows the set of owners | Preservation | Name how a new owner is admitted and any assignment agreed. Reuse no departed owner's portion or rights while it may still act. For our fixed-order graph variant all owners use that order; for a segment all act under the agreed segment. A counter using only its owner's own credits needs no transfer; borrowed-credit exceptions add the transfer duty above |
| The state that exists when the move takes effect meets the local conditions, or the assignments exclude what it already uses | Preservation | Read the existing data against each condition. Exclude issued identifiers from available portions. Attribute any initial counter value as credit to named owners, without double counting it, before local decrements. Check existing graph edges against the chosen order and existing state against the starting segment. Otherwise the move is not ready |
| Every other invariant over the data is classified in a complete invariant table | Preservation | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) supplies the table. The conditions keep this invariant, not the others: identifiers that are unique need not be in sequence |
| Refusals, agreed changes and coordinated exceptions stay within named outcome and cost limits | Quality | Estimate from the operations' mix and arrival locations; apply [forwarding quality](#forwarding-quality) and [inventory ordering](#inventory-order) to protocol measurements. Include exception frequency and per-exception cost. Where most operations need agreement, the move buys nothing. A quality-only unknown permits [bounded quality probes](#quality-probe) |
| The coordination removed fails a named requirement, such as availability during a partition or latency | Quality | Name the bound. Without one, the conditions cost their argument and their assignments, and buy nothing |
| [Inventory ordering](#inventory-order) is discharged; complete published outcomes for all affected operations are established, compared with the proposed outcomes, and unchanged or authorised before any change | Authority | Any change to the complete published outcome of an [affected operation](#outcome-scope) at any stage of this move requires the contract owner's prior authorisation in the requirement record. Name the outcome with its timing, ordering and retry terms, including any promised accepting owner. Complete the [requirement change record](#requirement-change) before the changed behaviour. Unknown dependency scope, publication, proposed effect or owner decision prevents applicability; absence of evidence does not establish an unchanged or unpublished promise. Derive cases from the outcome, regardless of protocol or stage |
| Published properties of the values the owners choose are established and preserved, or their loss is authorised before choosing changed values | Authority | Any dropped published property of chosen values requires the contract owner's prior authorisation in the requirement record. Identify the property, such as sequence or absence of gaps, and complete the form branch of the [requirement change record](#requirement-change) before choosing values that lack it. Unknown dependency scope, publication, proposed effect or owner decision prevents applicability; absence of evidence does not establish an unchanged or unpublished promise. |

**Contraindications and alternatives.** If one owner can serialise every
threatening operation within the bounds, [give each datum a single
writer](entry-single-writer.md) or keep [one consistency unit per
invariant](entry-one-consistency-unit-per-invariant.md). If an operation names
a portion and all its writes can reach that portion's writer within the
published outcome, compare the unlinked partition-and-route alternative in
Relations. Its disjoint portions, agreed membership and safe reassignment must
imply the global invariant; neither linked entry above states that per-portion
contract for this invariant. This move
instead requires local conditions at the receiving owners, including a refusal,
wait or compatible coordinated exception when a condition fails. A forwarding
policy must meet the named fraction and outcome/cost limits for the arrival mix;
if it cannot, this move is unavailable under that policy. Naming an identity
alone does not decide between them. If the
invariant is a bound on one fungible quantity, read [split it into
shares](entry-split-a-numeric-bound-into-shares.md) first: that entry
`specialises` this one for the numeric case, with shares sized by demand and
transfers that debit before they credit. If the promise names a specific
value that the owners must agree, such as the next number in a sequence, no
local condition implies it: keep the coordination for it, or [weaken the
promise](entry-weaken-an-over-specified-promise.md) to some unique value
first, which is a requirement move. If no local condition can be found, or
its argument cannot be written, [keep the
coordination](entry-keep-the-coordination.md). If the invariant may be
crossed by a limited amount and repaired afterwards, [bound the violation and
compensate](entry-bound-the-violation-and-compensate.md) changes the
requirement instead; that is not this move, which keeps the invariant. If the
coordination fails no requirement, leave the design as it is.

**Near miss.** An invented company keeps its reporting lines in three
regional offices, and the rule is that no one reports, directly or through
others, to themselves. To stop every change waiting on head office, each
office is to add a reporting line only after checking, in its own copy of the
chart, that the line closes no loop. It looks like the entanglement and its
remedy: a cross-owner invariant, owners that act alone, and a check each makes
locally. But the check reads the invariant itself against a copy that may lack
another office's latest lines: one office adds "Ana reports to Ben" while
another adds "Ben reports to Ana", each copy passes, and the merge holds a
loop. The distinguishing fact is the implication condition: the check is not
a stronger rule whose holding at every office implies the invariant after the
merge. Our fixed-order variant, adding a line only from a lower grade to a
higher one, would be such a rule and would refuse lines against that order.
Shapiro et al.'s different rule adds an edge only along an existing path; it
needs no agreed fixed order or order crossing.

**Forces.** Operations within each owner's condition complete without
agreement, so an owner keeps working when the others are unreachable, and the
invariant holds by implication rather than by a check of the whole
(Shapiro et al., via the register, CC-05). Invariant confluence alone is all
or nothing for a pair; segments let a pair that is not confluent overall run
without coordination within each segment (Whittaker & Hellerstein, via the
register, CC-05 and CC-11). The price is operations refused that the
invariant allows, agreement for changes and coordinated exceptions, the set-up of
owners and assignments, and a condition that someone has to find and argue,
which Whittaker & Hellerstein call "an onerous process". Shapiro et al. report
that generalising their monotonic DAG to removals is problematic; this is a
limit of that graph, not of removals in general. The rest is our synthesis.

## Application

1. Write the invariant, every operation that can threaten it with its effect,
   and how the owners' states merge. Use the [outcome scope](#outcome-scope)
   and [inventory ordering](#inventory-order) throughout these steps.
2. Propose a local condition for each owner and any assignment it depends on,
   such as a portion of a namespace, our fixed-order variant that new links must
   follow, or a segment of the state space. Write the argument that states
   meeting their conditions merge into a state that meets the invariant, and
   list what the conditions refuse that the invariant allows. If no condition
   is found, stop and keep the coordination.
3. Name the owners and agree any assignments or common rules before they act.
   Define each change: exclude further admissions at a portion's old owner,
   resolve its in-flight work and give the receiver the used state or
   equivalent exclusions before agreeing its assignment and letting it act.
   Drain accepted work to completion. Any change to the complete published
   outcome of an [affected operation](#outcome-scope) at any stage of this move
   requires the contract owner's prior authorisation in the requirement record.
   Handle stale
   forwarded requests under that duty. A segment crossing stops admissions
   under the old rules, accounts for in-flight operations and merges before
   all owners agree the new segment and resume. Define how a new owner joins,
   and how a departed owner's rights are withheld until it can no longer act.
4. Check the existing state against the conditions, and exclude from the
   assignments what it already uses. Give initial counter credit to named
   owners exactly once, and check existing graph edges and the starting segment.
5. Let each owner accept an operation when its condition admits it;
   otherwise it requests an agreed change, waits or refuses, with the outcome
   named for the parties it serves. Where there is no assignment to change,
   it refuses or uses a named exception protocol that excludes conflicting
   local admissions. A counter-credit exception is a debit-before-credit
   transfer; with no credit to transfer, wait for local credit or refuse. A
   fixed-order graph exception is a crossing to an order that also admits the
   proposed edge; if none exists, refuse. Forwarding an identity exception
   lets the current destination owner check its own condition; apply
   [forwarding quality](#forwarding-quality) and
   [inventory ordering](#inventory-order) to estimates and measurements.
   Coordination or remote
   reachability retained for an exception is not credited as removed.
6. Add the invariant to the operation–invariant table as kept by local
   conditions, and classify the other invariants there.
7. Discharge [inventory ordering](#inventory-order) and both Authority
   conditions for the proposed design. Any change to the complete published outcome of an [affected
   operation](#outcome-scope) at any stage of this move requires the contract
   owner's prior authorisation in the requirement record. Compare the complete
   published and proposed outcomes
   for each affected operation before changing behaviour. In isolated state
   under [inventory ordering](#inventory-order), start from the baseline check
   and compare acceptances and refusals with the coordinated design under
   concurrent and partitioned scenarios, including a change of assignment cut
   off part way, initial counter credit and a segment crossing. Finish the
   preservation comparison and the Transition's mixed-state and supported
   stopping/recovery checks before any live activity, including a probe.
   Quality qualification or a [bounded quality probe](#quality-probe) follows
   its stated isolation/live branch and those prior checks. For rollout,
   move one owner at a time only where that mixed-state check holds;
   otherwise move the interacting owners together under a checked protocol.
8. Remove the old per-operation check only after every owner acts within its
   condition and the mixed-state obligations below are discharged. Retain
   the protocols for agreed changes and any coordinated exceptions.

**Transition (conditional field).** Apply [inventory ordering](#inventory-order)
to this protocol. Establish each local
rule and any agreed
assignment while the baseline check still holds every operation, so that each
owner starts from existing state that its condition admits. Owners outside the
change keep the baseline check. For portions or credits, reserve the unmoved
owners' allocation: its holder is the central checker, the several baseline
checkers for their groups, or the unmoved participants acting under their
existing agreement protocol. That protocol may use only the reserved
allocation, disjoint from the moved owners'. Name its temporary owner and
retire the reservation when the last unmoved owner stops using it. For a rule
without portions, such as a graph order or common segment, prove the mixed
protocol keeps the argument: unconstrained old writes can break a new order.
If it cannot, change the interacting owners together behind a coordinated
admission pause, accounting for in-flight operations before exposing the new
rules. Any change to the complete published outcome of an [affected
operation](#outcome-scope) at any stage of this move requires the contract
owner's prior authorisation in the requirement record. Apply that duty to the
mixed protocol and pause, including
timing, ordering and retry terms. No intermediate state is credited as
supported without that check. Callers keep their published outcome until any
requirement revision is authorised. A supported stopping state retains its
baseline participants, local owners and change/exception protocols; return to
coordination requires agreement over their actual state, not rollback of
operations already accepted.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on two branches. On the
operation-outcome branch, this move changes a complete published outcome for
an affected operation, whether the invariant allows or forbids it. Any change to
the complete published outcome of an [affected operation](#outcome-scope) at any
stage of this move requires the contract owner's prior authorisation in the
requirement record. Refusal, delay, cancellation of accepted work, a changed
accepting
owner and an admission pause illustrate effects to compare; neither the effect
nor the protocol causing it narrows the trigger. The
outcome is whatever the contract published, with its timing, ordering and
retry terms: its acceptance at the owner that received it, its success
within the call or within a stated wait, or another outcome as published;
these cases are not a complete list. On the form branch, a contract published
a property of the values the owners now choose that the local conditions do
not keep, such as identifiers issued in sequence or without gaps. Where no
published value property is dropped and every affected operation keeps its
complete published outcome throughout the move (including when the only
published promise is that the invariant holds),
record that finding instead and leave the rest empty. Apply
[inventory ordering](#inventory-order) to these findings and establish
publication and proposed effects. Unknown dependency scope, publication,
proposed effect or owner decision prevents applicability; absence of evidence
does not establish an unchanged or unpublished promise.
Keep the record with the campaign's requirement record, apart from the decomposition work, so that
changed outcomes do not pass for a simplification.

- **Current promise:** the complete published outcome for each affected
  operation, whether allowed or forbidden by the invariant, or the published
  property of the chosen values.
- **Proposed revision:** the exact changed outcome, with affected parties and
  timing, ordering, retry and accepting-owner terms compared with the current
  promise. Any change to the complete published outcome of an [affected
  operation](#outcome-scope) at any stage of this move requires the contract
  owner's prior authorisation in the requirement record. On the form branch,
  the values chosen keep the invariant and lose the named property.
- **Classification:** whether the outcome or property this branch drops is a
  required user outcome, an external compatibility constraint, an incidental
  choice or a proposed revision (DM C58), with the evidence. Classification
  alone does not authorise dropping a published promise; the owner must
  authorise the revision before this branch proceeds.
- **Affected consumers:** each party whose complete published operation outcome
  changes, or that relies on the named property.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** serve the operation through an
  agreed change or compatible coordinated exception within the published
  outcome; use a protocol whose every pause fits that outcome;
  keep the coordinated check for the
  operations or values concerned; or leave the design as it is.

## Result

**Contracts.** Each admitted owner accepts an operation that its local
condition admits, from its own state and any agreed assignment alone, without
agreement while admissions are open under that rule. Pauses obey the
complete-outcome duty below. Agreement remains for changes of assignment or
common
rule, segment crossings and named coordinated exceptions. A portion is not
reused while its former owner may still act; reassignment carries its used
state or equivalent exclusions after resolving in-flight work. Every merged
state meets the invariant; changes and exceptions must keep the argument valid
alongside local operations. Any change to the complete published outcome of an
[affected operation](#outcome-scope) at any stage of this move requires the
contract owner's prior authorisation in the requirement record.

**Preserved obligations.** Preserve the invariant, each other listed
invariant, and every published outcome outside the requirement branches.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Agree every threatening operation with every owner, or send it to one allocator | Removed for operations within each owner's condition; kept for agreed changes, segment crossings and named coordinated exceptions, with their protocol participants | Operations within a condition complete with the other owners unreachable; exceptions do not claim this availability |
| Keep the invariant | Kept by the local conditions, their argument and the agreed change/exception protocols | The merged state checked against the invariant under concurrent local operations, exceptions and changes, including an owner cut off part way through a change and no mix of incompatible segments |
| Find a local condition and argue that it implies the invariant | Created, with the designer; no source gives a method | The written argument, read by a second reader or checked against a model of the merge |
| Admit owners and keep any assignments or common rules | Created, with whoever agrees membership and changes | No admission before the agreed rule or assignment, no reuse while a departed owner may act, and initial counter credit counted once |
| Keep each other listed invariant | Kept by the invariant table's classification | The table, per pair |
| Deliver the complete published outcome for every affected operation, whether allowed or forbidden by the invariant | Kept wherever the complete outcome is delivered; dropped wherever it changes on the operation-outcome branch, with no preservation credit. Any change to the complete published outcome of an [affected operation](#outcome-scope) at any stage of this move requires the contract owner's prior authorisation in the requirement record. | Compare complete published and proposed outcomes and the requirement record for each affected party, including timing, order, retry and accepting-owner terms, regardless of effect, protocol or stage |
| Keep a published property of the chosen values that the conditions do not keep | Kept by coordination for those values; dropped on the form branch, on the owner's recorded authorisation, with no preservation credit | The requirement record |

**Costs and failure modes.** Refused operations that the invariant allows;
latency and agreement for changes, segment crossings and coordinated exceptions;
portions stranded at an idle or departed owner while it may still act; set-up of owners and
assignments; the designer's search for a condition and its argument; and
operations, such as removals, that a condition built for additions may not
admit. Whittaker & Hellerstein report that raising decrements from 0% to 1%
halves throughput on their prototype. CC-05 gives no further workload detail
or mapping from those decrements to segment exceptions; this figure supplies
no general threshold for acceptable exception frequency. The move fails where the argument does
not hold under the merge, where a change of assignment lets two owners use
the same part at once, where existing state lies outside the conditions,
where an owner acts before or after its assignment, and where an invariant
other than this one was assumed kept, or an exception or crossing invalidates
the local argument.

## Check and recovery

Check **preservation** in isolated state under
[inventory ordering](#inventory-order) by running concurrent operations and changes of
assignment and coordinated exceptions across owners, including an owner cut
off part way through a change, a new or departed owner, initial counter
credit, reassignment with already used identities and stale forwarded requests,
and a crossing with old-segment work in flight, and confirming that every merged state
meets the invariant. These are proposed checks, not results.

Check **improvement** with one recorded change in isolated state under
[inventory ordering](#inventory-order): cut one owner off from the others. Does it deliver the required local availability or latency benefit
for that owner's protected traffic classes, and which
operations does it refuse that the coordinated design would have accepted?
Falsifiers include a violation found after a merge, agreement on most
operations, refusals of operations that most callers make, and an exception
protocol with an observed violation of its named performance limit even at low frequency. Compare
expected and measured fractions and independent local benefit under
[forwarding quality](#forwarding-quality).
If quality alone remains unknown, choose an isolated or explicitly bounded live
probe under [bounded quality probes](#quality-probe), including its stop/recovery
limits; the isolated preservation check above supplies no live permission.

**Inverse/recovery.** Apply [inventory ordering](#inventory-order) to this
protocol. Any change to the complete published
outcome of an
[affected operation](#outcome-scope) at any stage of this move requires the
contract owner's prior authorisation in the requirement record. Compare recovery
and handoff outcomes
before changing behaviour. Agree the actual merged state, stop further local
admissions during handoff and return any assignments to one coordinator;
restore the coordinated check before resuming. Operations already accepted
stay; values already chosen under the conditions keep the invariant, and a
property they never had, such as a sequence, is not restored for them.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `requires` | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) | The local conditions keep one invariant; every other invariant over the data still needs its row in the table |
| `alternative-to` | [Give each datum a single writer](entry-single-writer.md) | One context can carry every threatening operation within the required bounds |
| `alternative-to` | [One consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) | One permanent owner can hold all the global invariant's state and serialise every threatening operation within the required bounds |
| `alternative-to` | Partition identities and route every write to its portion's writer (unlinked) | Every operation names a portion and can reach its current writer within the complete published outcome. Disjoint portions and local checks must imply the global invariant; agreed membership identifies all writers. Reassignment excludes new old-owner admissions, resolves in-flight work and carries the used identity set or equivalent exclusions before the new writer acts. Resolve accepted work under the outcome duty. Any change to the complete published outcome of an [affected operation](#outcome-scope) at any stage of this move requires the contract owner's prior authorisation in the requirement record. Stale requests are re-forwarded or refused under that duty. This is a named alternative, not a per-portion reading of the linked yes-stream predicates; this entry's named forwarding exceptions must stay within its per-receiving-owner and protected-traffic-class fraction limits |
| `alternative-to` regroup | Regroup the baseline check-holding units under one owner (unlinked) | Several baseline units each check for a group of owners; combine those current units so one owner discharges their shared invariant/protocol, if that grouping meets the required bounds. This is a baseline regroup, not the inverse that returns newly local checks to a coordinator |
| `alternative-to` | [Keep the coordination: a real or faster distributed transaction](entry-keep-the-coordination.md) | No local condition can be found or argued, or agreed changes and exceptions exceed the named limits |
| `alternative-to` | [Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md) | The promise names a specific value that the owners must agree, such as the next number in a sequence, which no local condition implies; weakening it to some unique value is a requirement move, after which this entry can be read again |
| `alternative-to` | [Bound the violation and compensate](entry-bound-the-violation-and-compensate.md) | The invariant may be crossed by a limited amount and repaired; a requirement move, not this one |
| `alternative-to` | Baseline: leave as is | The coordination fails no requirement |
| `inverse-of` | Return the check to one coordinator (unlinked) | The refusals or the changes of assignment cost more than the coordination; values already chosen keep the invariant |

## Evidence

**Origin.** Adapted from the catalogue-coordination register's CC-05, which
reads the move as new to the catalogue and as generalising
[splitting a numeric bound into
shares](entry-split-a-numeric-bound-into-shares.md), and leaves the choice
between a new entry and a generalisation of that one to admission. This
entry is new: that entry's predicate denies the move's non-numeric cases (see
Distinctions), and that entry now `specialises` this one. The routing
predicates, preconditions, near miss, cases, application steps and field
structure are our synthesis. They are not quotations or claims that the
cited authors endorsed this entry. No source code, diagram or long passage
is reproduced, and no source's wording is adapted.

| Claim | Support and limits |
|---|---|
| A global invariant that no owner can evaluate alone can be kept by a local invariant at each owner that implies it (the mechanism claim, the Contracts and Application step 2) | Shapiro et al.'s report, RR-7506, which the record names for the counter, the shape limit and the graph (T): "A correct approach is to enforce a local invariant that implies the global invariant: e.g., rule that a client may not originate more decrements than it originated increments", for a counter that must stay non-negative, which "is a global invariant, which cannot be evaluated based on local information only". Via the register, CC-05. The mechanism claim and the Entanglement's before-state |
| A monotonic DAG stays acyclic by adding an edge only along an existing path (source mechanism; distinct from our fixed-order variant) | Shapiro et al. (T): "In general, maintaining a particular shape, such as a tree or a DAG, cannot be done by a CRDT." and "Such a global invariant cannot be determined locally; maintaining it requires synchronisation."; the monotonic graph's rule that "an edge may be added only if it oriented in the same direction as an existing path", so that "the new edge can only strengthen the partial order defined by the DAG; it follows that the graph remains acyclic." Via the register, CC-05. The near miss's office-by-office loop check and its fixed-order contrast are our invented cases, not the source's algorithm |
| Uniqueness of identifiers that the system chooses can be kept by giving each owner a portion of the namespace, which rests on knowing the owners (the namespace example of Application step 2, the membership precondition and the positive case) | Bailis et al. 2014 (T): "If replicas assign unique IDs within their respective portion of the ID namespace, then merging locally valid states will also be globally valid", which rests on "a notion of replica membership". Via the register, CC-05. The record also names the paper's Escrow (§8) with no quotation. That the identifiers are unique but not in sequence is the register's reading, not a quotation; it is the form branch's case |
| The general form: segments of the state space, with coordination only to cross them (the alias, the `step-coordination` route, the segment assignment and Application step 3) | Whittaker & Hellerstein (T): "divide the set of invariant-satisfying states into segments, with a restricted set of transactions allowed in each segment. Within a segment servers act without any coordination; they synchronize only to transition across segment boundaries." Via the register, CC-05. Segmented invariant confluence is their name and gives the alias |
| Invariant confluence alone is all or nothing for a pair (the Forces) | Whittaker & Hellerstein: invariant confluence "is a very coarse-grained property ... There's no in-between." Via the register, CC-11, whose disposition left its remedy, segmentation, to this entry's slice. Consistent with the Forces, and no more |
| Operations outside a local rule retain coordination or can fail (Application step 5 and the first obligation row) | Shapiro et al. (T): "the remaining alternative is to synchronise. This might be only occasionally, e.g., by reserving in advance the right to originate a given number of decrements, as in escrow transactions". The 2018 overview of replicated data types (A), of the Bounded Counter: on exhaustion "a new decrement will either fail or require synchronizing with some replica that still can decrement." Via the register, CC-05. The overview summarises Balegas et al. 2015, whose primary the register did not read. Both are about the numeric case, which [splitting a numeric bound into shares](entry-split-a-numeric-bound-into-shares.md) holds. They do not show that every local rule has transferable assignments; our exception protocol condition states the remaining composition duty |
| Finding the condition is the designer's, with no method (the created obligation row, the implication precondition's enabling work and the Forces) | Whittaker & Hellerstein: "It is the responsibility of the programmer to think of a segmentation that is amenable to segmented invariant confluence. This can be an onerous process." Via the register, CC-05, whose §6 records that no source gives a method for finding a local rule, Whittaker & Hellerstein leaving it to the programmer and Shapiro et al. to the type designer |
| The stronger rule refuses operations that the invariant would allow (the opening paragraphs, the authority precondition, the requirement field and the dropped obligation row) | Shapiro et al., of their own counter rule: "However, this may be too strong." Via the register, CC-05 and §4.2, which reads every such removal as bought by refusing something and the requirement field as owed on each; that reading is the register's inference. The record names no published outcome refused in a case |
| Extending the monotonic DAG to removals is problematic (the Costs and the Forces) | Shapiro et al.: "Generalising monotonic DAG to removals proves problematic." Via the register, CC-05. Evidence for that graph only, not a general removal claim |
| The prototype's throughput halves when decrements rise from 0% to 1% (the Costs only) | Whittaker & Hellerstein (X, on their own prototype): "Increasing the fraction of decrements from 0% to 1% decreases throughput by a factor of 2." Via the register, CC-05. The record gives no more of the workload, and does not establish which decrements exceeded a segment rule. We do not adopt its "often exceeded" reading or derive an acceptable-frequency threshold |
| The routing answers, boundary effect, membership, existing-state, exception and crossing conditions, scoped forwarding fractions and local-benefit tests, outcome dependency scope and shared inventory ordering, the shared quality verdict for every applicable quality condition, bounded isolated/live quality probes with prior inventory/Authority and Transition qualification, and protected repeat-result/retry service, requirement branches (outcome and form), publication/effect qualification, accepted-work duties, near miss and the Transition | New synthesis, applying the requirement-field pattern settled by `seed-contract-weakening-k142`, scoped by publication and not by the consumer inventory, as the guide's Conditional fields rule requires. Our agreed fixed-order graph variant, its initial-order check and crossing protocol, initial credit attribution, exception compatibility and mixed-state migration are synthesis, not source-reported protocols. The source's path-derived DAG rule requires none of the agreed-order conditions |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Kinds considered.** The register types the candidate `split-invariant`,
and its record adds `step-coordination`, since the move removes agreement
from the operations that stay within the local conditions. Both are routed,
as for [splitting a numeric bound into
shares](entry-split-a-numeric-bound-into-shares.md), and answer `no` for the
same reasons.

**Distinctions.** [Splitting a numeric bound into
shares](entry-split-a-numeric-bound-into-shares.md) requires a bound on one
quantity and a fungible quantity, and its preconditions state that "A rule
about which item, not how many, has no shares" and that unique identifiers
are not fungible; its predicate denies uniqueness and acyclicity, which this
entry covers, and its shares, demand forecasts and debit-before-credit
transfers are the numeric case's own conditions. That entry `specialises`
this one. [Coordinating only the non-confluent
pairs](entry-coordinate-only-the-non-confluent-pairs.md) classifies pairs and
keeps coordination on the pairs that are not confluent; this move changes the
invariant that a non-confluent pair is checked against, so that within each
owner's condition the pair needs no agreement. [Weakening an over-specified
promise](entry-weaken-an-over-specified-promise.md) changes the promise and
leaves "the partitioning that the weaker promise allows" to a separate move;
this move keeps the promise and, where the promise is some unique value, can
be that separate move. [Giving each datum a single
writer](entry-single-writer.md) and [one consistency unit per
invariant](entry-one-consistency-unit-per-invariant.md) give the check one
owner for the whole invariant within the bounds; their predicates do not
state a partition-and-route contract for the global invariant. Our named,
unlinked partition-and-route alternative carries its own implication,
membership and reassignment duties. Here each receiving owner checks its local
condition and may refuse or wait, retaining coordination for named exceptions,
including forwarding to an owner that checks its own condition. A caller-chosen
identity alone distinguishes neither; the expected and measured forwarding
fraction must meet every named receiving-owner/traffic-class benefit limit. Routing every write to its portion's
writer is outside this entry's receiving-owner scope.
[Bounding the violation and
compensating](entry-bound-the-violation-and-compensate.md) lets the invariant
be crossed; this move does not. [Using a convergent replicated data
type](entry-use-a-convergent-replicated-data-type.md) and [making updates
commute](entry-make-updates-commute.md) make a merge converge; whether the
merged state keeps an invariant is this entry's question.

**What each source preserves.** Shapiro et al. and Bailis et al. preserve
the invariant by an argument over the merge and say what the stronger rule
costs; Whittaker & Hellerstein preserve it within each segment and
synchronise across segments. None states what happens to an operation
refused at one owner that another could have taken, beyond failing or
synchronising. The preservation condition for published outcomes is this
entry's.

**Mining provenance.** Exact material used: the catalogue-coordination
register `docs/research/catalogue-coordination-a.md`, CC-05, with its Scope
and use, §1 (access and licences), §2.1 (the quotation check), §4.1, §4.2,
§5.3, §6, §8.3 and §9, and CC-11 for Whittaker & Hellerstein's granularity
sentence. Access was full for Shapiro et al.'s report and its SSS paper, for
Bailis et al. 2014 in its extended version and for the 2018 overview, and
full for the sections of Whittaker & Hellerstein that the record names
(§1). The register's quotation check matched each quotation against a saved
text of the named source (§2.1); those texts are the passes' working copies
and are not in the repository, so this admission relies on the register's
account. Bailis et al. 2014 and Whittaker & Hellerstein carry licences that
allow no derivatives, and the others are summarise-only, so each is
summarised in our own words with short attributed quotations, which are the
register's. The record's other strands, and what was not adopted, are in the
evidence register's disposition for CC-05.



**Lifecycle/trial rationale.** Active after repeated full admission of revision
13, which returned to candidate for the material repairs of k441. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. The sources' counter, graph, namespace and prototype
are source evidence only.

**Admission record.** Historical revision 1, superseded by revision 2 in
`coordination-local-invariants-k420` below.
Author and admitter: the commissioned admission
session `coordination-local-invariants-k371`, acting
under the repository owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`). Historical independence: self-admitted — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form.
`split-invariant` answers `no` because the move serves where one owner cannot
serialise every threatening operation, and `step-coordination` answers `no`
because the promise is the invariant, not agreement on each operation. The
Boundary effect is parameter-dependent on who holds the check in the
baseline; revision 1 claimed no regroup under its two values, repaired in
revision 2. The `requirement` field
is triggered on the refusal and form branches, scoped by publication; the
`transition` field is triggered by owners and callers outside the change and
by existing state. The reporting-line near miss tests the implication
(well-formedness) condition; the contrast tests the limit (quality)
condition, a different fact. The evidence register holds the record. A
`review-impl` step follows this admission, since the entry carries a pattern
no admitted entry carries.

Historical revision 2, superseded by revision 3 in
`coordination-local-invariants-k422` below. Author and admitter:
`coordination-local-invariants-k420`, under the
same commission, also self-admitted. Repeated full admission checks both
positive predicates and their `no` implications at the unchanged question
revisions (2 and 1). The receiving-owner qualification distinguishes local
refusal from routing to a portion's writer; an identity itself does not.
The near miss still fails implication and the contrast still fails the
quality limit. Portion transfers, assignment-free rules and common segment
crossings now have scoped obligations, dischargers and checks. Several baseline
check holders owe a regroup; an unknown holder set reserves it. Both requirement
branches remain scoped by publication, including delay during a crossing;
the mixed Transition needs a preservation check before a stopping state is
credited. Records and examples state proposed checks, not executions or trial
evidence. The evidence register maps this revision; a follow-up review reads
these substantive repairs before the next admission slice.

Historical revision 3, superseded by revision 4 in
`coordination-local-invariants-k424` below. Author and admitter:
`coordination-local-invariants-k422`, under the
same commission. Historical independence: self-admitted. Repeated full admission reads
both routes against their unchanged necessary answers (`no`, question revisions
2 and 1), and retains the receiving-owner scope. The per-portion alternative
is explicitly unlinked and states its own global implication, membership,
reassignment and complete-outcome duties; forwarding is a named exception,
not routing every write. Counter exceptions transfer credit or wait/refuse;
fixed-order graph exceptions cross to a compatible order or refuse. The source
DAG is path-derived; the agreed-order variant is synthesis. Pauses that change
published outcomes need prior authorisation on the refusal branch. The near
miss fails implication; the contrast fails the quality limit. The four baseline
Boundary-effect cases and regroup duty remain. Transition and requirement
are mandatory; no other conditional field triggers. The added passing crossing
case preserves a non-empty graph without removal. These are proposed checks,
not applications. The evidence register holds the full record and a fresh
scheduled review reads this repair.

Historical revision 4, superseded by revision 5 in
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
Selection now tests forwarding frequency against a named arrival-mix limit
without claiming a universal cutoff. Reassignment excludes old admissions,
resolves in-flight work and transfers used state before new admission. Every
changed published outcome during the move requires prior authority, regardless
of its cause. The reporting-loop near miss still fails implication; the
meeting-room contrast fails quality. The non-extension graph check exposes both
omitted in-flight accounting and omitted admission exclusion; it is unexecuted
synthesis. Source attributions and evidence scope are unchanged. Shares revision
5 maps the inherited conditions into its loadable fields.

Historical revision 5, superseded by revision 6 in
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
The outcome duty is identical in the introduction, typed Authority,
Preservation protocol, Application, Transition, requirement record, Contracts,
obligation accounting, alternative and recovery. Any change to an
invariant-allowed operation's complete published outcome at any stage of this
move requires the contract owner's prior authorisation in the requirement
record. Cancellation, acceptance at a different owner,
bounded waits and pauses are cases, not an exhaustive trigger. Form-branch
value properties have their own typed Authority row. Forwarding is bounded per
receiving owner and protected traffic class, over all logical requests received
in a named interval/scenario, with retries identified; a passing aggregate
cannot hide a failing owner. Both predicates carry the clauses themselves.
The reporting-loop near miss still fails implication; the meeting-room contrast
fails quality. The skewed forwarding and graph crossing cases are unexecuted
synthesis, not proofs or performance evidence. Shares revision 6 maps inherited
duties into its own fields; the non-numeric form branch is inapplicable there.

Historical revision 6, superseded by revision 7 in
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
The outcome duty covers all affected operations, allowed or forbidden by the
invariant. Authority rows establish publication and proposed effects, with
preservation or prior owner authorisation; unknown publication, effect or
decision blocks applicability. Both outcome and value-form branches have that
qualification. A prompt definitive rejection changed to a non-final refusal or
wait needs authority too. The reporting-loop near miss still fails implication;
the meeting-room contrast fails quality. Receiving-owner forwarding limits,
used-state reassignment and graph crossings are unchanged. Shares revision 7
maps the inherited duties into its own loadable fields, including conditional
form authority. Cases remain unexecuted synthesis.

Historical revision 7, superseded by revision 8 in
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
The dependency inventory establishes outcome scope before comparing outcomes,
including non-threatening operations and transitive consumers. Any change to the
complete published outcome of an [affected operation](#outcome-scope) at any
stage of this move requires the contract owner's prior authorisation in the
requirement record.
The reporting-loop near miss still fails implication; the meeting-room contrast
fails quality. Forwarding limits, used-state reassignment and graph crossings
are unchanged. Shares revision 8 maps inherited Authority and quality into
loadable fields; its coverage-at-arrival numerator is independent of handling.
Evidence names outcome scope, qualification, accepted-work and scoped-forwarding
duties as synthesis. Cases remain unexecuted illustrations.

Historical revision 8, superseded by revision 9 in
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
The reporting-loop near miss still fails local implication; the meeting-room
contrast fails quality, a different fact. Receiving-owner forwarding limits,
used-state reassignment, assignment-free counter rules and fixed-order crossings
are unchanged. Shares revision 9 maps inherited Authority and quality into its
loadable fields. Cases remain unexecuted synthesis.

Historical revision 9, superseded by revision 10 in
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
Every current inventory-ordering use points to the shared
[inventory ordering](#inventory-order), including Authority, Application,
Transition, requirement findings and recovery. It distinguishes provisional
protocol choices, local refusal analysis, quality estimates and isolated
experiments from published-outcome findings and live application. The whole
planned inventory still covers migration, pauses and recovery; later changes
reopen it. The outcome scope, duty and unknown qualification are unchanged.
The reporting-loop near miss fails local implication; the meeting-room contrast
fails quality. Forwarding limits, used-state reassignment, assignment-free
counter rules and fixed-order crossings retain their existing contracts.
Shares revision 10 maps inherited conditions into its loadable fields.
Illustrations remain unexecuted synthesis.

Historical revision 10, superseded by revision 11 in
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
[Inventory ordering](#inventory-order) owns isolation by effect at every
experiment use, preservation comparison before the first live move, and prior
Authority for live probes or fault injection. [Forwarding quality](#forwarding-quality)
owns per-receiving-owner/class/interval counts, including forwarded-in and
stale re-forwarded work, stable retries and independent local benefit. Every
current measurement use points there. The reporting-loop near miss fails
implication; the meeting-room contrast fails quality. Assignment-free counter
rules, fixed-order crossings and used-state reassignment are unchanged.
Shares revision 11 maps inherited conditions into its loadable fields and
narrows quality to numeric capacity-check cohorts and service-interval benefit.
Illustrations remain unexecuted synthesis.

Historical revision 11, superseded by revision 12 in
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
[Inventory ordering](#inventory-order) retains isolated experiments as the
default; [bounded quality probes](#quality-probe) explicitly permits a bounded
live quality probe only after prior preservation and Authority discharge,
with observation, scope, stop and recovery limits. [Forwarding quality](#forwarding-quality)
retains the all-received service gate, including protected replay/retry service;
separate accounting grants no exemption or new-admission credit. The reporting-
loop near miss still fails local implication; the meeting-room contrast fails
quality. Forwarding fractions, assignment/used-state transfer, assignment-free
counter rules, graph crossings and all alternative predicates are unchanged.
Shares revision 12 states the inherited duties and narrower numeric conditions.
Cases remain unexecuted synthesis.

Historical revision 12, superseded by revision 13 in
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
[Inventory ordering](#inventory-order), [bounded quality probes](#quality-probe)
and the Transition require mixed-state preservation and supported stopping/
recovery qualification before any live probe or rollout. [Forwarding quality](#forwarding-quality)
states protected repeat-result/retry service in this entry's operation vocabulary;
[quality verdict](#quality-verdict) keeps empty required evidence populations
unknown and distinguishes observed violations and requirement-grounded service-
only scopes. The reporting-loop near miss still fails implication and the
meeting-room contrast fails quality. Forwarding fractions, assignments,
used-state transfer, graph crossings and alternative predicates are unchanged.
Shares revision 13 inherits these rules and adds its numeric custody duties.
Illustrations remain unexecuted synthesis.

**Current admission, revision 13.** Author and admitter: `coordination-local-invariants-k442`, under the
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
The [quality verdict](#quality-verdict) governs every applicable quality
condition and distinguishes absent required observations from observed limit
violations; scope exclusions require requirement evidence established before
observation. [Inventory ordering](#inventory-order), [bounded quality probes](#quality-probe)
and the Transition retain their prior live-qualification duties. [Forwarding
quality](#forwarding-quality) retains protected repeat-result/retry service
and independent local benefit. The Evidence synthesis row now maps these
duties in this entry's vocabulary. The reporting-loop near miss fails local
implication; the meeting-room contrast fails quality. Forwarding fractions,
assignment/exception/crossing and alternative predicates are unchanged.
Shares revision 14 inherits these rules with its numeric narrowing. Cases
remain unexecuted synthesis.

**Revision record.** Substantive revision 1, the first admitted text.
Revision 2 by `coordination-local-invariants-k420`: receiving-owner selection
and no redirect; assignment-free rules, coordinated exceptions and segment
crossings; initial-state and mixed-transition checks; stranded portions;
several-holder regroup and unknown-baseline reservation; scoped source claims.
Material revision, with full admission repeated and no exposure carried.
Revision 3 by `coordination-local-invariants-k422`: unsupported per-portion
links replaced by a named unlinked alternative; forwarding-exception scope;
counter and graph exception reductions; pause authority before migration and
recovery; fixed-order synthesis attribution; passing and failing crossing
illustrations; and scoped prototype evidence. Material revision, with full
admission repeated and no exposure carried.
Consumers identify this text by its enclosing VCS commit or export digest.

Revision 4 by `coordination-local-invariants-k424`: named forwarding-fraction
limit in selection and checks; outcome-derived refusal/delay and pause authority;
used-state reassignment and explicit treatment of in-flight/stale requests;
non-extension crossing illustration; history labels where reached. Material
revision, with full admission repeated and no exposure carried.

Revision 5 by `coordination-local-invariants-k426`: outcome-based authority
duty across all current fields; a typed form-branch
Authority condition; per-owner/protected-class forwarding denominators and a
skewed illustration; a self-contained step-coordination predicate. Classification
alone cannot authorise dropping a published promise.
Material revision, with full admission repeated and no exposure carried.

Revision 6 by `coordination-local-invariants-k428`: all-affected-operation
outcome duty; established publication/effect/authority qualification and explicit
unknown consequences; conditional inherited form authority in Shares. Shares
also carries per-unit/protected-class transfer-dependent request limits and
local-benefit tests; current evidence labels and the admission index are repaired.
Material revision, with full admission repeated and no exposure carried.

Revision 7 by `coordination-local-invariants-k430`: outcome scope is inventoried
from direct/transitive dependencies before comparison, independently of
invariant-threatening effects or predicted changes; every current duty links
to that scope. History paragraphs and synthesis labels are repaired editorially.
Material revision, with full admission repeated and no exposure carried.

Revision 8 by `coordination-local-invariants-k432`: dependency inventories
are extended as protocols are specified and completed/reopened before outcome
comparison and execution, including migration and recovery. The repeated unknown
rule includes dependency scope. Material revision, with full admission repeated
and no exposure carried. Locator/disposition labels are editorial repairs.

Revision 9 by `coordination-local-invariants-k434`: one shared inventory
ordering contract distinguishes provisional design analysis and isolated
experiments from published-outcome findings and live application, with references
from every current duty. Material revision with
full admission repeated and no exposure carried. Historical record labels are
editorial repairs; source support and route predicates are unchanged.

Revision 10 by `coordination-local-invariants-k436`: explicit isolated
experiment uses and preservation comparison before the first live move. Canonical forwarding quality defines each receiving owner/class/interval,
including forwarded-in and stale re-forwarded requests.
Material revision with full admission repeated and no exposure carried.
Locator-table structure and historical record labels are editorial repairs;
source support, question revisions and route predicates are unchanged.


Revision 11 by `coordination-local-invariants-k438`: explicit isolated/live bounded-quality-probe branch and all-received protected replay-service gate. Material revision with repeated full admission and no exposure carried. Source support, question revisions and route/alternative predicates are unchanged.

Revision 12 by `coordination-local-invariants-k440`: mixed-state and supported
stopping/recovery qualification before live probes; a canonical verdict for
empty required quality evidence. General operation vocabulary and inherited
reporting are editorial clarifications. Material revision with repeated full
admission and no exposure carried; source support and predicates are unchanged.

Revision 13 by `coordination-local-invariants-k442`: a requirement-scoped
quality verdict for every applicable quality condition, including absent
required observations beyond fractions/local benefit. Falsifier wording and
synthesis attribution are editorial alignments. Material revision with full
admission repeated and no exposure carried; predicates/source grades unchanged.

Editorial update by `coordination-local-invariants-k445`: historical
admission labels name their immediate substantive successor under the
evidence register's admission-record rule. Substantive revision 13 is retained.
No recorded exposure exists to carry; active, self-admitted and untested
remain. The external editorial locator record identifies the exact text.

**Agent premise.** The argument that local conditions imply the invariant
concerns the operations, the invariant and the merge, not who writes the
code (register §8.3; evidence, T). The register's hypothesis is that an agent
can enumerate candidate conditions or segmentations and check each against a
model, which changes the economics of a choice that a person makes once by
judgement. That is a hypothesis for the trials. Whether a refusal is
acceptable is the published contract's owner's decision, not something an
agent supplies.

## Examples

**Invented positive case.** In the parcel carrier above, the published
promise is only that tracking numbers are unique; consumers use a number as
a handle and never compare two. Each depot is assigned a block of the number
space, excluding every number the central allocator has already issued, and
issues numbers from its block without asking anyone. When a depot's block
runs low, it asks head office for another block, and head office records
each block against one depot before handing it out. A new depot receives its
block before it opens. A depot cut off from head office keeps issuing numbers
until its block runs out.

**Invented segment check.** A replicated dependency graph admits edges along
one common order. A proposed new segment reverses that order. An edge A→B
accepted under the old order and B→A accepted under the new one each meets its
own segment's rule, but their union is a cycle. A crossing therefore stops
old-rule admissions at every owner, accounts for old work in flight and checks
the merged starting graph against the new order before resuming. If A→B
persists, that crossing fails the starting-state check and does not proceed.
There is no giving and receiving owner. Refusing this crossing keeps the
accepted edge; it does not propose its removal.

A passing crossing starts with A→B and the order A<B<C<D. B→C has already
been accepted under that order but is still in flight to another owner. A
proposed A<C<B<D order looks valid against A→B alone. Stop old admissions and
merge all accepted work: B→C makes that proposal invalid. Instead all owners
agree D<A<B<C, which admits both accepted edges and is not an extension of the
old order. They resume and may add D→A locally. No accepted edge is removed.
Without the in-flight accounting, accepting the first proposal and then C→B
would merge with B→C into a cycle; without stopping old admissions, a late
C→D under the old order could merge with D→A and the retained path into a cycle.
Both cases are illustrative checks of the crossing obligation, not
executed results or source-reported segmentations.

**Invented forwarding check.** Forty owners receive caller-chosen identities.
Apply [forwarding quality](#forwarding-quality). Suppose the campaign has
justified a forwarding fraction limit of one tenth
for every receiving owner in one protected traffic class during the stated
interval, against its required local availability benefit. Count logical
requests once per receiving owner/class/interval, including forwarded-in
requests, local refusals and waits; a stale re-forward enters that owner's
numerator, and repeated attempts in that scope do not add another request.
Uniform arrivals unrelated to the portions forward about thirty-nine requests
in forty at each owner and fail that limit. Arrivals that reach their portion's
owner in thirty-nine cases in forty at each owner meet the fraction limit, but
still owe the local-benefit, latency, cost and complete-outcome checks.
With equal received volume, let thirty-nine owners receive only their own
identities and owner A receive only other owners' identities. The aggregate
fraction is one in forty, but A's fraction is one: A fails the required
per-owner limit and accepts nothing locally when cut off. The aggregate passes
no judgement of A's availability.
The limit is a case assumption, not a source threshold or a measured result.

**Invented contrast.** An invented two-office firm books six shared meeting
rooms, and the rule is that no room is double-booked. A designer proposes that
each office books only three of the rooms. The rule would be kept, unlike the
near miss's loop check. But staff in both offices book every room, so most
requests at an office are for a room that the other office holds, and each
is refused or waits for the room to be reassigned. The failing condition is
the limit condition: changes of assignment would come on most bookings, and
one shared booking calendar is the better choice.
