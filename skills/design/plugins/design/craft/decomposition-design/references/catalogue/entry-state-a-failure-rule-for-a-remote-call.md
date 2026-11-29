---
id: state-a-failure-rule-for-a-remote-call
substantive-revision: 5
title: State a failure rule for a remote call (a bound on the wait and the outcome past it)
kind: re-conception
entanglements: [missing-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
conditional: [requirement, transition]
---

# State a failure rule for a remote call

Adapted from candidate CS-81 of the catalogue-smells mining register
(`docs/research/catalogue-smells-a.md` in the Grove repository), which read
Neri et al.'s multivocal review of microservice smells and Tighilt et al.'s
catalogue in full, the detector code of Neri's group, and Nygard's *Release
It!* through the author's slides and the publisher's extracts. Neri et al.,
Tighilt et al. and Nygard are summarise-only, so this entry summarises them
and quotes only the register. The cases below are
invented. They are not executions or results. Selection comes first: read the
route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules that
this entry answers to.

A caller calls a supplier that can fail apart from it, and waits for the
answer. Nobody has decided how long it waits, or what its own work ends in if
no answer comes. The move makes that decision: it chooses a bound on the wait
from what the caller owes its own consumers, and names the outcome of the
caller's work when the bound passes, such as a reported failure or a stated
degraded result. A slow or silent supplier then reaches the caller's consumers
as that outcome, and stops reaching them as the caller's own slowness or
failure.

Where the caller's work is published, the outcome past the bound replaces
what the work gave when the supplier answered late, whether or not a known
consumer relied on it. That branch earns no preservation credit, and proceeds
only once its [requirement change](#requirement-change) record is complete.

## Selection

**Entanglement.** A caller makes a call across a network, process or host
boundary and waits for the answer before it can finish the work the call
serves. Neither the call's contract nor the caller's design says how long the
caller waits, or what its work ends in when no answer comes. While the
supplier is healthy nothing shows. When it becomes slow or stops answering,
the caller waits with it: it holds the threads, connections or request slots
that its other work needs, and its own consumers wait or fail. A failure of
the supplier has become a failure of the caller, and no party decided that it
should. Neri et al. call such an interaction wobbly, and Nygard calls the
result a cascading failure (via the register, CS-81).

### Route: missing-decision

**Choose when:** A caller makes a named call across an independent-failure
boundary, so the supplier can be slow, silent or failed while the caller
runs; the caller waits for the call's answer before it can finish the work
that the call serves; no bound on that wait has been chosen for the call or
for a set of calls that includes it, in the call's contract or in the
caller's code, configuration or design record, so the caller waits as long as
the supplier takes, or as long as a default that nobody set for it; the wait
costs a party other than the supplier something it is owed, either a consumer
owed the work's outcome within a stated time or the caller's other work,
which needs what the wait holds; the caller can stop waiting at a bound and
release what the wait holds; and an outcome of the work past a bound can
be named that the caller's consumers can be told: a reported failure, a
stated degraded result or the work deferred, or, for a call with an effect,
an unknown outcome. Where the caller's work is published and what it gives
past the bound would change, the caller's owner also authorises the recorded
[requirement change](#requirement-change). Check
[the preconditions](#conditions), especially the waiting, chosen-bound,
stop-and-release and outcome conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The before-state is Neri et al.'s wobbly interaction and Nygard's
cascading failure, and the bound and the caller's readiness for an outcome
past it are Nygard's timeouts, all via the register's CS-81. The
chosen-bound, waiting, cost and stop-and-release conditions are our
synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `missing-decision` question asks whether the
missing decision concerns composition between parties. The missing decision
here is how a failure of the supplier, a party that fails apart from the
caller, reaches the caller and its consumers, so it concerns their
composition, and the route requires the independent-failure boundary. Where
the two fail together there is no such composition to decide, and the entry
is outside the `yes` stream; it is not offered under `no`. The answer does
not tell this move from revising a bound already chosen; the route's
chosen-bound clause does, since the vocabulary's `missing-decision` key
excludes a known but costly or contradictory decision.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The caller and the supplier are already distinct
parties on either side of an independent-failure boundary, and the move adds
no boundary. The decision that no party held, what the caller's work ends in
when the supplier does not answer, is placed with the caller, which owns the
work and its promise to its consumers. No responsibility now under one owner
is separated, so the current-unit regroup counter-move is not owed.
Co-locating the two parties remains a named alternative (see
[Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `missing-decision`: an incident or a trace shows a supplier becoming slow
  or ceasing to answer, followed by its caller becoming slow or failing,
  though nothing in the caller itself failed.
- `missing-decision`: while one supplier is slow, a caller's threads,
  connections or request slots are all held by calls waiting on it, and work
  of the caller's that never calls that supplier stalls too.
- `missing-decision`: a call across a network or process boundary has no time
  limit set in its contract, the caller's code or its configuration, and none
  is recorded for it.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The call crosses an independent-failure boundary: the supplier can be slow, silent or failed while the caller keeps running | Well-formedness | Name the boundary, such as a network, a process or a host. If any failure of either aborts both, as with two components in one process inside one transaction, the supplier cannot fail or become unreachable apart from the caller, and the move does not apply. Such a supplier can still be slow or block; a wait on it is outside this entry, which neither covers it nor shows that it is harmless |
| The caller waits for the call's answer before it can finish the work the call serves | Well-formedness | Trace the work from its start to its outcome and name the point at which it waits. If the caller only hands work on and finishes without the answer, there is no wait to bound; see the contraindication for a caller that only hands work on |
| No bound on the wait has been chosen for the call, or for a set of calls that includes it | Well-formedness | Read the call's contract, the caller's code, the configuration in force and the design record. A default of a library, a platform or a connection that nobody set for this call or for a set that includes it is not a chosen bound: it may limit the wait, but it was not decided against what the caller owes. A chosen bound fails this condition whether or not the outcome past it is named, and whether or not it fits the caller's promise: revising it is a known decision, which the guide's vocabulary distinguishes from a missing one, and it is outside this entry. Where the record cannot tell whether a bound was set, the condition is unknown; read the configuration that the running caller uses |
| The wait costs a party other than the supplier something it is owed | Quality | Name the consumer owed the work's outcome within a stated time, or the caller's other work that needs the threads, connections or request slots the wait holds. Observe the caller with the supplier made slow and then silent. If nobody is owed a time and nothing else needs what the wait holds, the bound removes no harm. An unsupported prediction makes this a probe candidate |
| The caller can stop waiting at the bound and release what the wait holds | Well-formedness | Name how: a time limit on the whole call, enforced by the client or the platform, that ends the wait and frees the thread, connection or request slot it held; an interruption or cancellation of the waiting work that does the same; or a call whose answer is awaited without holding them. Returning the outcome to the consumers from other work while the original call still holds its thread and connection does not meet this condition. Stopping the wait does not need the supplier's effect to be cancelled; that may stay unknown, as the outcome condition states. Read the client's documentation and test it with a silent supplier. If the client gives no way to stop and release, the enabling work is a client, or a wrapper around it, that can; until one exists, the move does not apply as stated |
| An outcome of the work past the bound can be named that the caller's consumers can be told | Well-formedness | Name it: a failure reported to the consumers, a degraded result whose content is stated, or the work deferred, with how its consumers learn when it ends. For a call with an effect, the supplier may have applied the effect when the bound passes, so the outcome is unknown and must be stated so, not as a failure. If no outcome but the supplier's answer will do for the consumers, the coupling comes from what they are owed, and a bound only exchanges one failure for another; see the contraindication for consumers that will take nothing but the answer |
| Whenever the supplier answers within the bound, the work ends as it did before | Preservation | Compare the work's outcomes before and after with the supplier answering within the bound, including its failures that come back in time |
| Changing a published outcome is authorised | Authority | Where the caller's work is published and what it gives when the supplier is slow or silent changes, the caller's owner decides, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** If the caller and the supplier fail
together, the supplier cannot fail or become unreachable apart from the
caller, and this entry does not apply; a call in one failure domain that is
slow or blocks is outside it. If the call is remote only because of where the
two parts were deployed, and neither needs its own failure domain,
[co-locate them](entry-consolidate-deployment-keep-the-logical-boundary.md)
on that entry's own conditions, in one process, so that the call is local and
the boundary that this route requires is gone. Co-location does not make the
supplier fast or sure to finish: an in-process call that can block or run long
keeps that wait, which this entry does not take. If the caller only hands work
on and need not wait for the answer, put a queue between the two
([insert an intermediary](entry-insert-an-intermediary.md)), or, where the
caller must record its own state and send the message together,
[write the message in the state change's transaction](entry-transactional-outbox.md):
the caller can then finish independently of a slow or down supplier only
where the intermediary's actual buffering, delivery, ordering and failure
reporting discharge the baseline promises. A queue alone establishes none. A
caller that waits today can meet that entry's route too, where the work
pending between the two needs an owner and the caller's owner can let the
work complete later, on that entry's requirement branch for every published
outcome actually dropped, including completion, order, delivery or failure
reporting, with the responsible contract owner's prior decision: the queue
removes the wait, where this move bounds it. Both
entries can then apply; compare them, each on its own predicate. If no
outcome but the supplier's answer will do for the caller's consumers, leave
the call and record that the caller's promise depends on the supplier's. If a
bound has already been chosen, this entry does not apply: revise that bound
against the caller's promise as the known decision it is. If nobody is owed
the work's outcome within a time and nothing else needs what the wait holds,
leave the design as it is.

**Near miss.** An invented order service records each shipping request in
its own database, in the transaction that records the order, and a relay
process sends the requests to a shipping service later. Neither the order
service nor its design says how long anything waits for the shipping service,
or what happens when it is down, which looks like a remote interaction with
no failure rule. But the order service never waits on the shipping service:
it finishes taking the order whatever the shipping service does, so the
waiting condition fails for that interaction. The relay's call to the
shipping service, and the order service's call to its own database, are other
calls, and each is asked this entry's question on its own.

**Forces.** The caller stops waiting at the bound, releases what the wait
held and gives its consumers a stated outcome, so a slow or silent supplier
reaches them as that outcome rather than as the caller's own slowness or
failure. The price is the answers that come after the bound, an outcome that
consumers must handle, and a bound that has to be chosen and kept: one that is
too short fails work that the supplier would have answered, and one that is
too long leaves the caller's promise broken. A degraded outcome can change a
business rule, which is the owner's to decide. A bound does not stop many
calls, each waiting within it, from holding all of a resource that the
caller's other work needs. (The business rule and the shared resource are
Nygard's and Neri et al.'s, via the register, CS-81; the rest is our
synthesis.)

## Application

1. The designer names the call, the boundary it crosses, the work the caller
   waits to finish, and the parties that the wait costs: the consumers owed
   an outcome within a time, and the other work that needs what the wait
   holds.
2. The designer confirms that no bound has been chosen, by reading the
   contract, the code, the configuration in force and the design record, and
   names any default that applies.
3. The designer chooses the bound from what the caller owes: the time that
   the consumers' stated time leaves for this call after the caller's own
   work, or, where the cost is held resources, the time past which a waiting
   call holds what other work needs. The reason is recorded with the bound.
4. The designer names the outcome of the work past the bound. Where the
   caller's work is published, the requirement change record is completed
   first. Where the call has an
   effect, the outcome is unknown and is stated so: the effect may have been
   applied. Where the whole predicate of [putting distribution in the
   interface](entry-put-distribution-in-the-interface.md) holds, including a
   supplier that can keep a caller's key for as long as a caller may retry,
   that move can make a repeat safe, and it changes the supplier as that
   entry states. Where it does not hold, the outcome tells the consumers that
   the call must not be repeated, and neither the caller nor a consumer
   repeats it.
5. The caller stops waiting at the bound, releases what the wait held and
   gives the named outcome. A time limit on the whole call delivers this,
   through the means that the stop-and-release condition named. A circuit
   breaker, which after repeated failures refuses calls without making them,
   and a handshake, in which the supplier refuses work it cannot take on, are
   not deliveries of this decision: each can refuse work that the supplier
   would have answered within the bound, which changes the outcome that this
   entry preserves, and a breaker does not bound a call that it lets through.
   They are other contracts, recorded and not adopted (see
   [Evidence](#evidence)).
6. The bound, its reason and the outcome are recorded in the call's contract
   or the caller's design record, so the decision is no longer missing.

**Transition (conditional field).** Consumers outside the change act on what
the caller's work gives them, and today they wait for it. No state of theirs
moves: the change is in what they receive past the bound. The caller without
a bound, and the caller with the bound and its outcome, are the two supported
stopping states. The bound takes effect only after the requirement change
record is complete and the consumers have been told of the outcome past it.
A consumer that cannot act on that outcome is listed in the record, and the
caller's owner decides before the bound takes effect.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the caller's work
is published and what it gives when the supplier is slow or silent changes:
the supplier's late answer, or a published result built from it, is replaced
past the bound by the stated outcome. Publication triggers the record even
where every known consumer is inside the change. Where the work was never
published and every consumer is inside the change, record that finding
instead and leave the rest empty. Keep the record with the campaign's
requirement record, apart from the decomposition work, so that dropping the
late answer does not pass for a simplification.

- **Current promise:** the work's published outcomes, as stated, and any
  observed behaviour that consumers rely on, such as receiving the supplier's
  answer however long it takes.
- **Proposed revision:** the bound and the outcome past it, with the
  supplier's answer after the bound, and any published result built from it,
  named as dropped.
- **Classification:** whether an answer after the bound is a required user
  outcome, an external compatibility constraint, an incidental choice or a
  proposed revision (DM C58), and the evidence. Any still-published outcome
  needs its contract owner's decision, even if the late answer is labelled
  incidental. Only an evidenced never-published incidental choice, or an
  authorised revision, lets this branch proceed. An owed never-published
  outcome still needs its accounting and its owner's approval for a drop.
- **Affected consumers:** each consumer of the work, what it does with a late
  answer, and whether it can act on the stated outcome. A finding that none
  is known, or that none uses the late answer, does not retract the promise.
- **Authorising owner:** the party who owns the caller's published outcomes,
  and the recorded decision. The branch stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** leave the call without a bound;
  co-locate the two parts, so that the call is local; or leave the design as
  it is. Register these as alternatives before the revision is chosen.

## Result

**Contracts.** The caller waits for the supplier for at most the bound.
Within it, the work ends as it did before. Past it, the caller stops waiting,
releases what the wait held and gives the stated outcome; for a call with an
effect that outcome is unknown, and nobody repeats the call unless the
composition with putting distribution in the interface, taken on that
entry's own predicate, makes a repeat safe. This move leaves the supplier's
contract unchanged; the composition, where it is taken, changes it as that
entry states. Where a published outcome changed, the
requirement record names the dropped late answer and who authorised it.

**Preserved obligations.** Preserve the work's outcome whenever the supplier
answers within the bound, and the supplier's effect for one call.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Decide what the caller's work ends in when the supplier does not answer | Introduced for the caller. Before the move no party owed it: that is the missing decision | The bound, its reason and the outcome in the design record; a test with a silent supplier |
| Stop waiting at the bound, and release the threads, connections or request slots the wait held | Introduced for the caller | A test with a slow and then a silent supplier: what the wait held is free at the bound |
| Give the work's consumers the outcome that follows from the supplier's answer, when the answer comes within the bound | Unchanged, by the caller | The work's outcomes compared before and after, with the supplier answering within the bound |
| Give the supplier's answer, or a published result built from it, when the answer comes after the bound | Dropped where the work is published, on the owner's recorded authorisation, with no preservation credit. Where the work was never published and every consumer is inside the change: dropped, on the approval of the caller's owner, where a consumer was owed the late answer; removed only where the accounting states why no party owed it, such as a consumer that already discards an answer past its own time | Where published, the requirement record and the owner's decision; otherwise the accounting's statement of who was owed the late answer, with the approval or the reason |
| Act on the stated outcome | Introduced for each consumer of the work to which the outcome is new | Review of each consumer's handling of the outcome |
| Do not repeat a call with an effect after an unknown outcome, unless a repeat applies the effect once | Introduced for the caller and for each consumer to which the outcome is new. Where the composition with putting distribution in the interface is taken on its own predicate, applying a repeat once is introduced for the supplier, as that entry states | Review of the caller's and the consumers' handling of the unknown outcome; under the composition, a repeat after the bound applies the effect once |
| Keep what the caller's other work needs free while many calls wait within the bound | Unchanged: this move does not discharge it | A load test with a slow supplier; the bulkhead row in Relations |
| Answer the caller's calls under the supplier's contract | Unchanged, by the supplier | The supplier's contract |

**Costs and failure modes.** Answers that come after the bound are lost to
the work, and the consumers handle an outcome they did not before. A bound
shorter than the time the supplier takes within its own promise fails work
that the supplier would have answered; one longer than the caller's promise
allows leaves the promise broken while the bound is kept. A degraded result
can change a business rule. Within the bound, enough concurrent waits can
still hold all of a resource that the caller's other work needs. For a call with an effect, an outcome past the bound reported as a definite
failure is false, and a caller or consumer that repeats the call can apply
the effect twice.

## Check and recovery

Check **preservation** by comparing the work's outcomes before and after
with the supplier answering within the bound, including the failures it
returns in time, and by confirming against the requirement record each
consumer that received late answers before. These are proposed checks, not
results.

Check **improvement** by making the supplier slow past the bound, and then
silent, in a test, and observing that the caller gives the stated outcome by
the bound plus its own work, that what the wait held is free, and that the
caller's work that never calls the supplier carries on. Falsifiers are a
caller that still waits past the bound, a wait whose threads, connections or
request slots are not released, consumers that receive an outcome other than
the stated one, a published late answer dropped with no requirement record
because no known consumer uses it, a call with an effect that is repeated after the bound
without the composition, or that applies its effect twice when repeated
under it, and other work that still stalls while calls wait within the
bound, which points to the bulkhead row in Relations.

**Inverse/recovery.** Removing the bound returns the caller to waiting, and
the outcome past it is withdrawn. Where the work is published, the stated
outcome past the bound is a published outcome once the work is offered with
it, and the late answer it replaced was published too: restoring the late answer is a
contract change that withdraws the stated outcome, on the owner's recorded
decision, whoever has moved and whether or not a known consumer relies on it.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The two parts fail together; nobody is owed the work's outcome within a time and nothing else needs what the wait holds; or no outcome but the supplier's answer will do for the consumers |
| `alternative-to` regroup | [Consolidate deployment, keep the logical boundary](entry-consolidate-deployment-keep-the-logical-boundary.md) | The call is remote only because of where the parts were deployed, and the target's isolation record shows that neither needs its own failure domain: in one process the call is local, and the independent-failure boundary that this route requires is gone. It does not show that the supplier is never slow; an in-process call that can block or run long keeps that wait, outside this entry |
| `alternative-to` | [Insert an intermediary](entry-insert-an-intermediary.md) | The interaction needs work pending between the parts that neither should own, and either the caller only hands work on or its owner can let the work complete later, under the target's whole preservation predicate and requirement branch for every actual published drop, with prior contract-owner authority; a queue alone guarantees no delivery or failure report: a queue removes the wait, where this move bounds it. A caller that waits today can meet both predicates; compare the two |
| `composes-with` | [Put distribution in the interface](entry-put-distribution-in-the-interface.md) | The call has an effect that the supplier may have applied when the bound passes, so the outcome past the bound is unknown, and the target's whole predicate holds: callers that recover, or lose or repeat effects, and a supplier that can keep a key for as long as a caller may retry. A key then lets a repeat apply the effect once. Where the target's predicate fails, nobody repeats the call |
| `composes-with` | [Give each workload its own share of a shared resource](entry-give-each-workload-its-own-share-of-a-resource.md) | Within the bound, concurrent waits on one supplier can still hold all of a resource that the caller's other work needs; a share for the calls to each supplier, on that entry's own predicate, keeps the others' share free |
| `composes-with` | [Let the provider refuse work](entry-let-the-provider-refuse-work.md) | The target's whole absent-admission, enforceable pre-acceptance refusal, caller-policy, preservation, authority and quality predicate independently holds. A refusal protocol does not bound a silent admission exchange or an accepted call. This entry's whole predicate still qualifies independently, against a baseline with that refusal contract already established/authorised; newly refused work is a drop relative to the old acceptance contract, never preservation of this entry's old within-bound outcomes |
| `inverse-of` | Remove the bound and wait for the answer (unlinked) | The bound fails work that the supplier would have answered and the consumers need, or the wait turns out to cost nobody anything; a contract change where the outcome past the bound was published |

## Evidence

**Origin.** Adapted from the catalogue-smells register's CS-81, which proposed
one thin entry for a call across a failure boundary that states a time bound
and a failure outcome, with the breaker, the bulkhead and the refusing
protocol as its deliveries, or a record of the candidate as unmapped, and
left the choice to admission. This entry adopts the time bound alone: the
breaker and the refusing protocol refuse work early, under contracts of their
own, and are recorded, not adopted, and the bulkhead is a relation. The
routing predicate, preconditions, near
miss, cases, application steps and field structure are our synthesis. They
are not quotations or claims that the cited authors endorsed this entry. No
source code, diagram or long passage is reproduced, and no source's wording
is adapted.

| Claim | Support and limits |
|---|---|
| A caller with no rule for a supplier that fails or does not answer can fail when the supplier does (the Entanglement and the first signal) | Neri et al. call an interaction wobbly when a failure of the invoked service can bring about a failure of the invoker; the register joins to that a second phrase of theirs, on an invoker, by our reading their mi, that "is not provided with any solution for handling the possibility of mf to fail and be unresponsive.", where mf is, by the same reading, the invoked service. Nygard: "A cascading failure occurs when a crack in one layer triggers a crack in a calling layer." Via the register, CS-81 (A for Neri et al., a review of 41 studies with no system observed; R for Nygard, the author's production experience, read through his slides and the publisher's extracts). Both state the before-state and its harm in general form, and give no case in the record |
| The move: a bound on the wait, with the caller ready for an outcome past it | Nygard, of timeouts: "Calling code must be prepared for timeouts." Neri et al. list timeouts among four refactorings for the smell, with 14 mentions in the literature they review, by the register's report of their weights. Via the register, CS-81 (R; A). Consistent with the mechanism, and no more: neither says how a bound is chosen, and the counts are of writing, not of systems. Choosing the bound from what the caller owes is our synthesis. The catalogue-coordination register's CC-35 holds Nygard's sentence too, among the obligations it moves to the caller |
| The outcome past the bound can be degraded, and that can change a business rule (the outcome condition, the Forces and the requirement field) | Nygard, in what the record places under the circuit breaker: "Calling code must be prepared to degrade gracefully." and "Might motivate changes in business rules. Conversation needed!" Via the register, CS-81 (R). The breaker is not adopted here (the next row); of calling code that must act on an outcome other than the supplier's answer, the sentences are consistent with the outcome condition and with the requirement field, and no more. The catalogue-coordination register's CC-35 holds the first sentence too, and beside it, under the breaker, "Critical work must be queued for later processing", which is consistent with the outcome condition's work deferred, and no more |
| **Recorded, not adopted:** a circuit breaker and a handshake (Application step 5) | Neri et al. on the breaker, the most mentioned of the four (27 mentions, by the register's report): "the interaction protocol between two microservices is unaltered". Tighilt et al.: "Implementing circuit breakers requires updating all microservices to call one another via the circuit breakers as proxies." Nygard: "Circuit breakers are a stopgap you can use when calling services that cannot handshake." Via the register, CS-81 (A; A; R). The register hands these remedies, with Nygard's stated costs, to `catalogue-coordination` (its §8.2). Each refuses work early, and can refuse work that the supplier would have answered within the bound, so neither delivers this entry's contract, and none of these sentences says that one does. They are cited for no field. A breaker or a handshake mined there is a contract of its own, which may compose with this entry |
| A bound on the whole exchange (Application step 5) | Nygard: "Time out on the whole communication, not just the connection." Via the catalogue-coordination register, CC-35 (R). Consistent with a bound on the wait for the call's answer, which the route and Application step 5 state, and no more |
| **Recorded, not adopted:** fail fast | Nygard: "If the system can determine in advance that it will fail at an operation, it’s always better to fail fast.", and of the caller: "the caller doesn’t have to tie up any of its capacity waiting; it can get on with other work." Via the catalogue-coordination register, CC-35 (R). The register proposes fail fast as an Application step before the call. A supplier that fails at once a request it can tell will fail removes the caller's wait for that request, but that is the supplier's contract, not the caller's decision, and like the breaker and the handshake it changes the outcome this entry preserves wherever the prediction fails work that the supplier would have answered within the bound; no sentence in the record says how often it does. It is cited for no field. Its placement rule, that deeper validity checks belong in the domain objects or an application facade, is the register's CC-31's, and a provider's refusal of work its CC-36's |
| The stop-and-release condition (from revision 3) | Neri et al. doubt that timeouts apply, since "some of the APIs used to remotely invoke microservices have few or no explicit timeout settings"; Nygard treats the same gap as a hazard to work around: "Beware third-party libraries and vendor APIs." Via the catalogue-coordination register, CC-35, whose §4.9 records the two as a disagreement (A; R). Neri et al.'s sentence is evidence that the condition can fail, and Nygard's is consistent with its enabling work, and no more. The condition itself is new synthesis: the entry's Result promises that the caller stops waiting and releases what the wait held, so a call that cannot be stopped fails the move's own promise, whatever the sources say of client libraries in general. It takes neither side of the disagreement: it asks that the candidate design's client be checked. Revision 2 recorded the condition as not adopted, for want of a case; review `coordination-remote-call-and-bulkheads-k407` F3 found that the release obligation's check and falsifier find the failure only after the move is applied, and revision 3 adopts it |
| **Recorded, not adopted:** a failure detector | The register proposes Joshi's HeartBeat as the detection mechanism that the bound presumes (CC-35, with its §5.1). By our reading the bound presumes no detector: it is a limit on the caller's own wait, and no sentence in the record ties the two. The record gives HeartBeat by name only, and §5.1's failure-detection row is a disposition of the register's closing slice |
| A bound does not keep concurrent waits from taking a resource that other work needs (the `composes-with` bulkhead row, the Forces and the Costs) | Neri et al.: "if cascading failures cannot be avoided, they should at least be limited by exploiting bulkheads". Nygard: "Capacity tradeoff: less resource sharing across pools." Via the register, CS-81 (A; R). The bulkhead partitions the caller's resources by supplier, which is a fact other than the wait's bound, so it is a relation and not a branch of this entry. The catalogue-coordination register's CC-37 was admitted as [giving each workload its own share of a shared resource](entry-give-each-workload-its-own-share-of-a-resource.md), which the row now links |
| A caller that need not wait can be decoupled by a queue (the `alternative-to` intermediary row and the third contraindication) | Neri et al. on the message broker: "there is no direct interaction between the two microservices, and the invoker does not fail when the invoked microservice fails", at a cost: "the usage of message brokers is more costly compared to circuit breakers." Via the register, CS-81 (A). The register maps the broker to [insert an intermediary](entry-insert-an-intermediary.md), whose route asks for work handed on between parts that run at different rates. The sentences are cited here, for the relation, and not again in that entry |
| A call with neither a breaker nor a time limit (the third signal) | The detector code of Neri's group flags an interaction with a service that has neither a circuit breaker nor a timeout, and an interaction with no annotation counts as having neither, so it flags every plain call (the register's description of the code). No validation of the rule was found (register §6). It is consistent with the third signal, and no more; no figure is cited for it, and none exists in the record (register §4.5) |
| **Recorded, not adopted:** a bound on how much a supplier returns | Nygard, of a caller that trusts its supplier to limit what comes back: "Don’t rely on the data producers. Their behavior can change overnight." Via the register, CS-81 (R). A bound on the size of an answer is not a bound on the wait. By our reading the nearest admitted text is the pagination row of [making each call finite](entry-make-each-call-finite.md), in which the caller names the amount it wants; that entry's route asks for a check that fails to scale, which this sentence does not show. It is cited for no field |
| How often the signals mislead | None was measured. Neri et al.'s count is of studies that discuss the smell (28 of 41), not of systems that have it; Taibi et al. list Timeout as a proposal that none of their interviewees had experienced; the detector rule was not validated. Via the register, CS-81 and §6 |
| The waiting, chosen-bound, cost and stop-and-release conditions, the default that nobody set, and the exclusion of a bound already chosen | New synthesis. The exclusion applies the vocabulary's distinction between a missing decision and a known but costly or contradictory one, and follows the refusal that the repository owner chose for a promise stated in part in [stating the compatibility promise](entry-state-the-compatibility-promise.md): a decision made in part is not this entry's case |
| The routing answer, boundary effect, near miss and requirement branch | New synthesis, applying the requirement-field pattern settled by `seed-contract-weakening-k142`, scoped by publication and not by the consumer inventory, as the guide's Conditional fields rule requires |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Kinds considered.** The register proposed `missing-decision` with
`caller-obligation` as a second kind. This entry routes only
`missing-decision`: the vocabulary's key names an absent failure rule, and the
record's before-state is exactly that. The `caller-obligation` question asks
whether callers duplicate an execution or recovery protocol. In the record's
case no caller has one; where several callers each set their own time limit,
a bound has been chosen and the call is outside this entry. The vocabulary
lets `implicit-composition` apply beside `missing-decision` where the absent
decision is how existing parts compose. Its question asks whether the
composition needs a shared mutable state owner, and this move needs none; the
missing rule is the caller's own decision about its wait. A reader who
classifies an instance under either key keeps that rationale and reaches this
entry by its identity. The register also gives a second reading, on which
the driver is availability and the candidate joins its unmapped group CS-U2.
Here availability is why the omission matters to the caller's consumers, as
a required availability or latency bound is in the route of
[coordinating only the non-confluent
pairs](entry-coordinate-only-the-non-confluent-pairs.md), and the
before-state is the absent decision.

**Distinctions.** [Putting distribution in the
interface](entry-put-distribution-in-the-interface.md) states the unknown
outcome of an operation with an effect and makes a repeat safe with a key;
its route asks for an effect, for callers that each retry, deduplicate or
reconcile, and for a key the service keeps, and it presupposes that callers
stop waiting. This entry decides when they stop and what their work then ends
in, for a call with an effect or without one. The two compose where that
entry's whole predicate holds; where it does not, a call with an effect is
not repeated after the bound. [Inserting an
intermediary](entry-insert-an-intermediary.md) starts from parts whose
interaction needs work pending between them. Its Entanglement, an order
service that waits on a slow service and stalls with it, and its first
signal, a part that stalls with another although it only needs to hand work
on, are the nearest text in the catalogue to this entry's. Waiting does not
tell them apart: where pending work needs an owner and the caller's owner can
let the work complete later, a caller that waits today can meet both
predicates only if each whole predicate independently holds; a chosen wait
bound excludes this entry. That move removes the wait where this one bounds
it. Its actual mechanisms
must retain each owed outcome or obtain prior owner authority for the drop,
with its requirement record for every published drop; completion alone supplies
no exemption. The two are compared, each on its own predicate. [Stating environment
assumptions](entry-state-environment-assumptions.md) asks that the rule the
component relies on be a safety property, and names a peer's eventual reply
as a liveness assumption to argue separately; this entry replaces that
unstated reliance with a bound and an outcome. [Stating pre- and
postconditions](entry-state-pre-and-postconditions.md) is for a sequential
operation's inputs and results, and the outcome missing here depends on
another party's failure, not on the inputs. [Making each call
finite](entry-make-each-call-finite.md) bounds the work of a call so that a
check of it scales; it does not bound a wait. [Opening the
implementation](entry-open-the-implementation.md) lets clients choose how a
supplier computes the same results. [Partitioning components under one
separation mechanism](entry-partition-components-under-one-separation-mechanism.md)
holds a partition of a shared platform for a checked property; the bulkhead
row's partition is for availability, and is [giving each workload its own
share of a shared resource](entry-give-each-workload-its-own-share-of-a-resource.md)'s.
[Separating fault tolerance from application
behaviour](entry-separate-fault-tolerance-from-application-behaviour.md)
moves the argument about network faults out of an application's proof.
[Stating the compatibility promise](entry-state-the-compatibility-promise.md),
the other entry under `missing-decision`, decides what consumers may rely on
across versions.

**What each source preserves.** Neri et al. say that the breaker leaves the
interaction protocol between the two services unaltered, and that the broker
changes it. Nygard says that a degraded outcome may change business rules.
Neither states what the caller's consumers keep. This entry's preservation
condition, the work's outcome whenever the supplier answers within the bound,
is its own.

**Mining provenance.** Exact material used: the catalogue-smells register
`docs/research/catalogue-smells-a.md`, CS-81, with its Scope and use, §1
(access and licences), §2 and §2.1 (the coverage map and the quotation
check), §3.13 (CS-U2), §4.5 and §4.6, §5.2, §5.3, §6, §7, §8.1, §8.2 and §9.
Access was full for Neri et al.'s preprint and data, for Tighilt et al.'s
author copy and for the detector code, and summary for Nygard: the
publisher's extracts, with one section in full, and the author's slides,
blog, article and one interview; neither edition of *Release It!* was read.
The register records that a page offering mostly excerpts of the book was
fetched once, recognised as an unauthorised copy, deleted and not used, and
that no full copy was opened (§2, §7). Its quotation check matched each
quotation against a saved text of the named source (§2.1); those saved texts
are the passes' working copies and are not in the repository, so this
admission relies on the register's account, which does not name the file
behind each of Nygard's sentences. Every source quoted here is summarise-only, and the
quotations are the register's. Register §1 lists Taibi et al.'s author
version and the detector code as adaptable for this candidate; nothing is
adapted. Wobbly interaction, Integration Points, Cascading Failures, Blocked
Threads, Slow Responses, Unbalanced Capacities and Falling Dominoes name a
situation, and Timeouts, Circuit Breaker, Bulkheads, Fail Fast and
Handshaking name remedies that register §8.2 hands to `catalogue-coordination`;
none gives an alias here. The record's other sources, and what was not
adopted, are listed in the evidence register's disposition for CS-81.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-35, with the register's §1, §4.5, §4.9, §5.1 and §5.3. That register held
Nygard's texts from the catalogue-smells register and read Neri et al.'s
preprint in full. Wherever an evidence row above names CC-35, its quotations
are that register's checked quotations; both sources are summarise-only. The
record's proposals that were not adopted, and the reasons, are in the
evidence register's disposition for CC-35.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. The sources report no case in the record, so there is
no source-reported case either.

**Historical admission record, revisions 1–3.** Author: the commissioned admission session
`smells-remote-failure-rule-k335`. Admitter: the same session, acting under
the repository owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`). Historical independence: **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form. `missing-decision`
answers `yes`, because the decision concerns how a supplier's failure reaches
a caller that fails apart from it. The route's chosen-bound clause, not the
answer, separates the move from revising a bound already chosen. The Boundary
effect is none, so the regroup counter-move is not owed, and co-location is a
named alternative. The `requirement` field is triggered on the branch where a
published outcome changes, and is present, scoped to that branch; the
`transition` field is triggered by consumers outside the change, and names
the two stopping states and the gate before the bound takes effect. The
order-service near miss tests the waiting (well-formedness) condition. That is
a different fact from the contrast, which tests whether the wait costs anyone
anything (quality). The evidence register holds the record. A `review-impl`
step, `smells-remote-failure-rule-k353`, follows this admission, since the
entry carries a pattern no admitted entry carries. Revision 2 is the
integration `smells-remote-failure-rule-k354` of that review's five
findings, all taken as real, by the same commission and with the same
independence. Revision 3 is the integration
`coordination-remote-call-and-bulkheads-k408` of review
`coordination-remote-call-and-bulkheads-k407` F3, likewise; the `review-impl`
step `coordination-remote-call-and-bulkheads-k409` reads it.

**Admission record.** Author and admitter of revision 5:
`publication-scoping-incidental-label-c-k554`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision's author and admitter are one
session, so admission supplies no independent support. Full revision-5 read against guide
Entry form, Conditional fields and Maintenance, the node's Repair rules and
the specification's Entry contract: sole missing-decision/yes at question
revision 1, unchanged independent-failure, absent-bound, waiting, cost,
stop/release and outcome predicate; the near miss and the contrast are
unchanged. The requirement branch's Classification now needs the contract
owner's decision for any still-published outcome, the recovery treats the
stated outcome as published and its withdrawal as a contract change, and a
falsifier names the late answer dropped on an empty inventory. Admission and
locator mapping are in the register; no independent support or application
result follows.

**Historical admission record, revision 4.** Author and admitter: `intermediary-dropped-order-and-delivery-k501`,
under the repository owner's catalogue-coordination / catalogue-breadth
maintenance commission. Historical independence: **self-admitted**. Full revision-4 read
against guide Entry form, Conditional fields and Maintenance and specification
Entry contract: sole missing-decision/yes at question revision 1, unchanged
independent-failure, absent-bound, waiting, cost, stop/release and outcome
predicate. The nonwaiting order-service near miss still fails well-formedness;
the nightly-export contrast still fails quality. The intermediary alternative
now qualifies all owed outcomes and every actual published drop under the
target's own predicate. This entry's within-bound preservation, late-answer
accounting, transition and recovery remain. Admission and locator mapping are
in the register; no independent support or application result follows.

**Revision record.** Substantive revision 5, by
`publication-scoping-incidental-label-c-k554`, repairs the requirement
branch's Classification bullet under the guide's Conditional fields rule: any
still-published outcome needs its contract owner's decision, even if the late
answer is labelled incidental; only an evidenced never-published incidental
choice or an authorised revision lets the branch proceed; and an owed
never-published outcome still needs its accounting and its owner's approval
for a drop. The Affected consumers bullet says an empty or non-using inventory
does not retract the promise, a falsifier names the unrecorded drop, and the
recovery states that withdrawing the stated outcome past the bound is a
contract change on the owner's decision whoever has moved. The route, the
publication-keyed trigger, the within-bound preservation, the late-answer
accounting, the Transition and the examples were read whole and left, and no
quotation was added. Revision 4 had no recorded application, so no exposure is
carried. Material: full self-admission repeated, active/untested. The
following records remain historical.

**Historical revision record, revision 4.** Substantive revision 4, by
`intermediary-dropped-order-and-delivery-k501`, repairs the existing intermediary
alternative's completion-only requirement scope and unqualified queue benefit,
including its contraindication, relation and Distinctions. Material: full
self-admission repeated, active/untested. No route, question, alias or source
support changes.

**Historical revision record.** Substantive revision 1, the first admitted text.
Substantive revision 2 makes a time limit the move's one delivery, and
records the circuit breaker and the handshake as early-refusal contracts,
not adopted, since each can refuse work that the supplier would answer
within the bound (review k353 F1); makes the composition with putting
distribution in the interface conditional on that entry's whole predicate,
with a duty not to repeat a call with an effect where it fails (F2); states
that a caller that waits today can meet the intermediary's predicate too,
and that the two are compared (F3); says that co-location removes the
independent-failure boundary and does not make the supplier fast or sure to
finish (F4); and gives the late answer of unpublished work the disposition
of a drop where a consumer was owed it, and removal only with a stated
reason (F5).
Consumers identify this text by its enclosing VCS commit or export digest.
An editorial change by `coordination-remote-call-and-bulkheads-k367` merged
the catalogue-coordination register's CC-35 as evidence: a row for the bound
on the whole exchange; rows recording fail fast, a condition that the caller
can stop the call and a failure detector as not adopted; and a note in two
existing rows that CC-35 holds the same sentences. It also linked the
bulkhead row, in Relations, the Distinctions and its evidence row, to the
newly admitted [giving each workload its own share of a shared
resource](entry-give-each-workload-its-own-share-of-a-resource.md). No
signal, precondition, contraindication, cost, obligation row, route, alias or
relation type was added. No claim changed.
Substantive revision 3, by `coordination-remote-call-and-bulkheads-k408`,
integrates review `coordination-remote-call-and-bulkheads-k407` F3: the
condition that the caller can stop waiting at the bound and release what the
wait holds, which revision 2 recorded as not adopted, is a well-formedness
precondition, new synthesis, named in the route's Choose-when and its
predicate origin. No routing answer, question revision, signal, relation,
alias or source quotation changed.

Editorial update by `coordination-refuse-work-k382`: the newly admitted
handshaking identity is linked as a `composes-with` relation, retaining its
independent full qualification and this entry's existing exclusion of
handshaking as a timeout delivery. No bound, route, preservation, outcome,
source support or admission claim changes; substantive revision 3 and its
original admitter remained current at that editorial locator. The evidence register maps the locator.

Re-read by `coordination-failure-scopes-k490` against the pre-link text at
`90cc03dd`: Application already excluded handshake from timeout delivery,
and Evidence already described early refusal as a separate contract that may
compose. The new row names that target and restates those independent scopes;
it narrows no existing relation or applicability/preservation claim. Unlike
a narrowed existing relation, this is an editorial navigation addition.
Revision 3/k408 admission remained current at k490; the evidence register maps this
additional explanatory locator.

**Agent premise.** The human-era premise is that a developer writing a call
against an interface that looks local does not decide what happens when the
other side is slow, and that the omission shows only in production. An agent
that writes calling code from such an interface would likely omit the bound
in the same way, or take a library's default. That is a hypothesis for the
trials. An agent can list every call across a boundary cheaply, as the
detector rule does; it cannot read off the code what the caller owes its
consumers, which is where the bound comes from, so the choice of bound and
outcome stays a requirement question whoever writes the code.

## Examples

**Invented positive case.** An invented shop's product page calls a
recommendations service to fill one panel, with no time limit set and none
recorded. The page is required to answer within one second. When the
recommendations service slows down, page requests pile up waiting on it, the
page's request slots fill, and pages for products that show no panel slow as
well. The designer records a bound of 250 milliseconds for the call, the time
the page's own work leaves, and the outcome past it: the page renders without
the panel. The page is published to shoppers, so the requirement record names
the panel past the bound as dropped, and the shop's product owner, who owns
the page's requirement, classifies the panel as incidental and authorises it.
Tests with the recommendations service slow and then silent show the page
answering within its second and its slots free.

**Invented contrast.** An invented nightly job exports the day's orders to an
archive service that is often slow, and waits on each call with no time
limit. Nobody is owed the export by a time, and nothing else runs in the
job's process. A bound would turn a slow night into a failed one and protect
no one. This tests the cost condition rather than the near miss's waiting.
Leave it as it is.
