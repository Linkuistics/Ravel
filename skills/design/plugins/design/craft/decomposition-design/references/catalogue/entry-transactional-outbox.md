---
id: transactional-outbox
substantive-revision: 5
title: Write the message in the state change's transaction (transactional outbox)
kind: enabling
entanglements: [split-invariant, step-coordination]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [outbox, transactional outbox pattern]
conditional: [transition, requirement]
---

# Write the message in the state change's transaction

Adapted from row C36 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries it as row EK2.11. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route for your tag,
its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to.

An operation changes its store and sends a message about the change, and the
two must agree: the message must go out if and only if the change commits. The
store and the message channel are separate owners, so either the change commits
and the message is lost, or the message goes out for a change that rolled
back. The move writes the message into the same store, in the same transaction
as the change, and a separate relay publishes stored messages afterwards. The
message is then sent if and only if the transaction commits, and each
consumer must treat a repeated message as a no-op, because the relay can
deliver a message more than once (DM C36), and a repeat can arrive after a
later message.

Where consumers already tolerate a repeated message and the channel
published no promise the relay cannot keep, the move keeps every promise.
Tolerance is not the test, because consumers' tolerance does not keep a
published promise. Where a published channel promised consumers each message
at most once, or an order or a delay bound the relay cannot meet, the move
drops that promise whoever tolerates the change. That branch earns no
preservation credit, and its [requirement change](#requirement-change) record
must be complete before the move is applied there.

The surveyed support is one practitioner catalogue (Richardson), with no
failure case stated. The move is enabling: it makes an asynchronous
composition of the store's owner and its consumers safe to build, rather than
redrawing either.

## Selection

**Entanglement.** An invented subscription service commits each cancellation
to its database and then publishes a "cancelled" message that the billing
unit consumes. When the broker is briefly unavailable, the cancellation
commits and billing keeps charging; when the process crashes after publishing
but before commit, billing stops charging a customer whose subscription
continues. The agreement between the stored state and the message spans the
database and the broker, and neither can keep it alone.

### Route: split-invariant

**Choose when:** A named rule requires a message to be sent if and only if a
state change commits; the store and the channel are separately owned; the
store can hold the message in the change's transaction; and every consumer can
treat a repeated message as a no-op. Check [the preconditions](#conditions),
especially the consequence condition and the no-op-repeat condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The agreement, one transaction, the relay and the idempotent consumers
are DM C36's (Richardson, via DM-A row 31). The duplicate-delivery cost is DM
C36's cost column.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. The move makes the store's transaction that owner: the change
and its message commit or roll back together, and the relay only publishes
what already committed. Where the store cannot hold the message in the same
transaction, the move is unavailable.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: step-coordination

**Choose when:** Consumers are promised that they learn of every committed
change and only of committed changes; the promise is external, so it cannot be
dropped by redesigning the dataflow; the message is a consequence of the
change, not an input to its commit; and consumers can accept delivery after the
commit, possibly repeated. Check [the preconditions](#conditions), especially
the consequence condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; as for the other route.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering or agreement is required by the external promise. The move applies
when it is: consumers are promised the agreement, and the outbox is an explicit
protocol that keeps it without a transaction spanning the store and the
channel. Where no consumer is promised the agreement, redesigning the dataflow
may remove it, and the `no` stream applies.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates publishing from the operation that commits the
change. Before, the operation both committed and sent; afterwards, it commits
the change and a stored message, and a relay sends. A responsibility under one
owner is separated, so the current-unit regroup alternative is owed: where the
consumer's state can share the store, update it in the same transaction and
send nothing (see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes.

**Signals:**

- `split-invariant`: a consumer's state disagrees with the producer's after a
  crash or broker outage, and the repair compares the two.
- `step-coordination`: the code commits and then sends, or sends and then
  commits, and a review asks what happens if the second step fails.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The message is a consequence of the change, not an input to whether it commits | Well-formedness | Trace what decides the commit. A request whose answer decides the commit, such as a payment authorisation, needs a coordinated protocol instead |
| The store can hold the message in the same transaction as the change | Well-formedness | Confirm the store's transaction covers both writes |
| Every consumer can treat a repeated message as a no-op | Preservation | For each consumer, name the message identity it deduplicates on, or show that a repeat arriving after any later message that can reach it first changes nothing it makes observable: neither its state nor any effect it causes outside itself, such as a sent email or a call to another service. Idempotence alone does not show this: a repeated message carrying an absolute value restores the state that a later message replaced. Nor does unchanged state alone: a consumer that forwards each message to a mail service keeps no state and sends the email twice. The relay can deliver more than once (DM C36) |
| The relay's delay and ordering meet what the channel published, and, where it published none, each consumer accepts them | Preservation | Read the channel's published delivery promises: its order and its delay bound. Where the relay's lag or order falls outside one, the [requirement change record](#requirement-change) covers it, whoever currently relies on it. Where none was published, name each consumer's latency and ordering need, and the order the relay publishes in |
| Observable behaviour is preserved where both steps succeeded before | Preservation | Replay change sequences with and without failures between the steps, before and after |
| The relay's added load and lag fit the workload | Quality | Estimate the message rate and the relay's lag |
| Changing a published at-most-once channel to at-least-once, or a published order or delay it cannot keep, is authorised | Authority | Where the channel promised consumers each message at most once, or an order or a delay the relay cannot meet, the owner decides, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** If the message's answer decides the
commit, the steps must be coordinated: [a saga with compensations](entry-run-local-transactions-with-compensations.md)
or [a real distributed transaction](entry-keep-the-coordination.md). If a
consumer cannot be made to treat a repeat as a no-op, keep the dual write with a reconciliation
job, or change the consumer first. If the consumer's state can live in the
producer's store, update both in one transaction and send nothing. If several
stores must reflect every change, and not only one message, see
[one authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md).

**Near miss.** An invented checkout commits an order only after a payment
provider authorises the charge, and a designer proposes an outbox for the
authorisation request. It looks like a state change and a message that must
agree. But the request is sent before the commit, and its answer decides
whether the order commits at all. The distinguishing fact is the consequence
condition: the message is an input to the commit, not its consequence, so the
outbox, which sends only after commit, cannot carry it.

**Forces.** The agreement is kept by one transaction the store already offers,
with no transaction spanning the store and the channel (DM C36). The costs are
duplicate delivery, which every consumer must absorb, a relay to run and its
lag (DM C36's cost column; the lag is our synthesis). The survey states no
failure case.

## Application

1. Name the change, its message, the rule "sent if and only if committed", and
   every consumer.
2. Confirm the message is a consequence of the change, and that each consumer
   deduplicates, or that a repeat, including one that arrives after a later
   message, changes neither its state nor any effect it causes outside itself.
3. Add an outbox table, or its equivalent, to the store; write each message
   there in the change's transaction, with an identity consumers can
   deduplicate on.
4. Add the relay: it publishes stored messages and marks them sent.
5. Remove the direct send; replay failures between the change and the send.
6. Record the outbox, the relay, the message identities and each consumer's
   deduplication.

**Transition (conditional field).** Consumers outside the change keep
receiving messages throughout: run the relay beside the direct send only if
consumers already deduplicate, otherwise switch per message type, with the
direct send retired as the relay starts. Where the channel published
at-most-once delivery, or an order or a delay the relay cannot meet, the
channel keeps it until the requirement record is complete, whoever relies on
it.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on the at-least-once
branch: a published channel promised consumers each message at most once, and
the relay can now deliver a message twice. Also mandatory where the relay's lag
or order falls outside an order or a delay the channel published, and at a
recovery that withdraws the agreement that a message is sent if and only if its
change commits, or the message identity, once published. Each is mandatory whether or not a known consumer relies on the
promise, since it was published whoever currently does. Where the channel never
promised at-most-once, an order or a delay the relay cannot meet, and none of
the outbox's contract has been published, record that finding instead and
leave the rest empty. Keep the record with the campaign's requirement record, apart from the
decomposition work, so that the duplicates do not pass for a simplification.

- **Current promise:** the channel's delivery guarantees, as published: the
  count of deliveries, the order and the delay; on a recovery, the agreement
  and the message identity.
- **Proposed revision:** at-least-once delivery, with a message identity for
  deduplication, and any published order or delay the relay cannot keep named
  as dropped; on a recovery, the withdrawn agreement or identity, named as
  dropped.
- **Classification:** whether each dropped promise, at-most-once, an order, a
  delay, the agreement or the identity, is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), with the evidence. Any still-published promise needs its
  contract owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each consumer that would act twice on a repeat, or on
  a delayed or reordered message, and each that uses the agreement or the
  identity. An empty inventory authorises no drop: the promise was published
  whoever relied on it.
- **Authorising owner:** the party who owns the channel's published contract,
  and the recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** deduplicate in the channel before
  delivery, if it can; publish in the committed order within the published
  delay, where one relay can; or leave the design as it is.

## Result

**Contracts.** The change and its message commit or roll back together. A
relay publishes every committed message, at least once, after a lag.
Consumers deduplicate on the message identity.

**Preserved obligations.** Preserve every consumer's settled state and the
agreement between the store and the messages.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Send the message if and only if the change commits | Moved from the operation's two steps to the store's transaction and the relay | Failure between steps replayed; no lost or phantom message |
| Publish the message | Moved from the operation to the relay | Every stored message is published |
| Absorb repeated messages | Moved to every consumer | A repeated message leaves consumer state and the consumer's effects outside itself unchanged |
| Receive each message at most once | Dropped on the published at-most-once branch, on the owner's recorded authorisation, with no preservation credit | The consumer inventory and the requirement record |
| Receive messages in the published order and within the published delay | Retained where the relay meets them; otherwise dropped, on the owner's recorded authorisation, with no preservation credit, whether or not a known consumer relies on them | The relay's order and lag against the published promises; the requirement record |
| Keep the sent-if-and-only-if-committed agreement and the message identity once published | Introduced for the store's owner. Withdrawn only at a recovery, on its own record and the owner's authorisation, with no preservation credit | The requirement record for the withdrawn agreement or identity |

**Costs and failure modes.** Duplicate delivery; the relay and its lag; an
outbox table to prune. The move fails where the message decides the commit,
where a consumer cannot deduplicate, and where the store cannot hold the
message in the change's transaction.

## Check and recovery

Check **preservation** by replaying change sequences with a failure injected
between the change and the send, before and after. These are proposed checks,
not results.

Check **improvement** with one recorded change: add a new message for another
change. Does it need only a stored message in that change's transaction?
Falsifiers include a direct send left in place, a consumer that double-counts
a repeat, messages that commit but are never published, and a published
at-most-once, order or delay promise dropped with no record because no known
consumer relies on it.

**Inverse/recovery.** Restore the direct send, stop the relay once the outbox
is empty, and drop the outbox. Where the agreement that a message is sent if and only if its change commits,
or the message identity, was published, restoring the direct send withdraws them: that is a drop on
its own requirement record, whoever has moved and whether or not a known
consumer relies on them.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | The consumer's state can share the producer's store; update both in one transaction and send nothing |
| `alternative-to` | [One authoritative log with derived views](entry-one-authoritative-log-with-derived-views.md) | Several stores must reflect every change, not one message per change |
| `alternative-to` | [Run local transactions with compensations](entry-run-local-transactions-with-compensations.md) | The message's answer decides a later step, and a failed step must be undone |
| `alternative-to` | [Keep the coordination: a real or faster distributed transaction](entry-keep-the-coordination.md) | The message decides the commit, or consumers cannot deduplicate, and the commit latency is acceptable |
| `alternative-to` | Baseline: leave as is, with a reconciliation job | Lost or phantom messages are rare, detectable and cheap to repair |

## Evidence

**Origin.** Adapted from the combined research's C36 transformation. The
routing predicates, preconditions, near miss, cases and field structure are
our synthesis. They are not quotations or claims that the cited authors
endorsed this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Write the change and the message in one transaction; a relay publishes; sent if and only if committed; consumers idempotent | DM C36 and DM-A row 31 (§7.5): Richardson, microservices.io (A). One source, one survey; no quotation in the survey |
| Duplicate delivery is the cost | DM C36's cost column. The survey states no failure case |
| Transactional enqueue is consistent with the atomic write step | Helland 2007, §3, as the catalogue-coordination register's CC-03 quotes it (A, asserted): "transactional enqueuing of messages is de rigueur." Consistent with the existing same-transaction write, and no more. The record's Contributes-to inference points here. This short sentence does not itself specify the paired state/message writes or establish a separate relay, eventual publication, repeat absorption after later messages, ordering or latency; the other evidence rows and this entry's full conditions still owe them |
| A consumer absorbs a repeated message by keeping state, and the channel's guarantee does not discharge that for it | Helland 2007: "To ensure the idempotent processing of messages that are not naturally idempotent, the entity must remember they have been processed. This knowledge is state." (§5), and "Duplicate elimination could certainly be built into the scale-aware parts of the application. So far, this is not yet available." Richardson: "the guarantee only applies to Apache Kafka messaging." and "The message handler will still execute the database transaction repeatedly."; the record does not say whether his pattern page or his post holds them. All via the catalogue-coordination register, CC-30 (A). Evidence for the absorb-repeats row, moved to every consumer, and for the no-op-repeat precondition's first form, a message identity to deduplicate on. The broker and platform sentences are consistent with the requirement field's alternative of deduplicating in the channel "if it can", and no more: neither gives a case. [Place a function at the end points](entry-place-a-function-at-the-end-points.md) holds the broker's limit as its own case |
| **Revision 2:** an idempotent handler is not always a no-op on a repeat, so idempotence does not witness the no-op-repeat precondition | The same register infers that a message carrying an absolute value makes its handler idempotent and does not commute (its §4.12 and CC-30). By our reading, a repeat of such a message that the relay delivers after a later message restores the earlier value: with balances 100 then 80, the delivery 100, 80, 100 leaves 100, though each message applied twice in a row changes nothing. The precondition states the condition as treating a repeat as a no-op, and the absorb-repeats check as a repeat leaving consumer state unchanged; revision 1's enabling work and Application step 2 offered idempotence as enough, and the ordering precondition names the order a consumer accepts without requiring a repeat to precede every later message. Revision 2, after review `coordination-receiver-and-trust-edge-k414` F2, asks the enabling work and step 2 for the no-op itself, against later messages that can arrive first, and the opening paragraph and contraindication name the no-op instead of idempotence. That repeats can arrive after later messages, and the narrowed witness, are new synthesis on the register's inference |
| **Revision 3:** unchanged consumer state does not witness the no-op-repeat precondition either | New synthesis, from review `coordination-receiver-and-trust-edge-k416` F1, with an invented case: a stateless consumer forwards each notification to a mail service that does not deduplicate; a repeat leaves the forwarder's state unchanged and sends the email twice. Revision 2's enabling work and Application step 2 offered the state-only test as enough. Revision 3, on the repository owner's choice after this second failure of the same witness, asks for a message identity or a repeat that changes neither the consumer's state nor any effect it causes outside itself, and the absorb-repeats check says the same. The observable-behaviour precondition already demanded this; the witness now matches it |
| The relay's lag, the consequence condition and the message identity | New synthesis |
| The routing answers, near miss, boundary effect, at-least-once branch, and the order, delay and recovery records | New synthesis |
| Duplicate detection as one existing repeat-absorption form; enqueue visibility delayed until commit, in general form | The solutions register's CS-34: Hohpe/Woolf's public Idempotent Receiver distinguishes duplicate removal from idempotent message semantics; Fehling et al.'s Idempotent Processor similarly distinguishes detection from repeatable function semantics (A). Only detection is consistent with this entry's existing consumer-deduplication form; neither summary qualifies identity scope, atomic effect/dedup, retention, later-message interference or external effects. CS-36: EIP Transactional Client delays a sender's enqueue until its transaction commits (A), consistent with the atomic write step in general form only. It does not establish that the business-state write participates in that transaction, the consequence condition, relay publication or consumer outcomes. Unit of Work tracks database changes; CCP Transaction-based Processor extends a transaction to supported processing resources. Those two strands receive no outbox-mechanism credit. No alias, route, protocol or weaker witness is adopted; `docs/catalogue-evidence/solutions-delivery-and-commit-k540.md` owns the complete comparisons and non-adoptions |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.5 row C36; and
`docs/research/decomposition-moves-a.md` row 31 (§7.5) and its bibliography
entry for Richardson. Access is survey-mediated, not a fresh primary-source
read.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-30, its §1 (access and licences) and §4.12. By that register's record,
access was full for Helland 2007 and for Richardson's Idempotent Consumer
page and post. The quotations are the register's, which it checked against
its saved source texts. Helland's text is adaptable with attribution and is
quoted briefly here, not adapted; Richardson's is summarise-only. The
evidence register's disposition for CC-30 lists the rest.

The CC-03 editorial merge used that register's candidate, §1 and §5.3.
Helland's CIDR 2007 text was read in full by the register; the Queue version
was blocked. The short §3 quotation is the register's checked quotation,
not a fresh primary verification here. The text permits adaptation with
attribution, but no wording is adapted. Richardson's outbox is also mapped
to CC-03 by §5.3, with no new checked sentence in that candidate; its
existing DM C36 row stays survey-mediated. No evidence for the relay or
consumer protocol is upgraded by the enqueue sentence.

The solutions merge used CS-34/36 and §1–2/§4 of
`docs/research/catalogue-solutions-a.md`. Saved k41 primary texts were
reconsulted: EIP Idempotent Receiver's public problem/solution and two-means
paragraph; Transactional Client's public transaction-boundary and sender/
receiver paragraphs; CCP's two processor Context/Solution summaries; and
Fowler's public Unit of Work motivation. EIP's specified core elements have
CC BY 4.0 permission, not the surrounding prose; no adaptation grant is
verified for CCP or Fowler here. Fresh summaries only, with no quotations,
code or assets reproduced. Full book bodies and linked implementations stay
unread. Repeated source strands are correlated, not independent support.
The delivery record owns bounded access, unsupported fields and dispositions.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author of revision 1: the commissioned seed session
`seed-authoritative-state-k150`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Author and admitter of revision 2: the integration session
`coordination-receiver-and-trust-edge-k415`, integrating review
`coordination-receiver-and-trust-edge-k414` F2, acting under the repository
owner's commission for the catalogue's admission leaves (`catalogue-breadth-k20`).
Author and admitter of revision 3: the integration session
`coordination-receiver-and-trust-edge-k417`, integrating review
`coordination-receiver-and-trust-edge-k416` F1, under the same commission and
the repository owner's choice of witness after the second review failed it.
Author and admitter of revision 4:
`publication-scoping-incidental-label-c-k554`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Author and admitter of revision 5: the integration session
`publication-scoping-incidental-label-c-k574`, integrating review
`publication-scoping-incidental-label-c-k573`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision was authored and admitted by
one session, so admission supplies no independent support. Rationale: the full entry was read
against the entry form; `split-invariant` answers `yes` because the store's
transaction serialises the change and its message; `step-coordination` answers
`yes` because consumers are promised the agreement and the outbox is an
explicit protocol for it; the payment near miss tests the consequence
condition. Revision 2 changes the no-op-repeat precondition's enabling work
and Application step 2, and no route, routing answer, question revision,
precondition, relation or conditional field; the near miss and the contrast
test the same conditions. Revision 3 changes the same enabling work and step,
and the absorb-repeats check, and nothing else. The evidence register holds
the record.

**Revision record.** Substantive revision 5 follows revisions 1 to 4. Revision 1
was the first admitted text. Consumers identify this text by its enclosing VCS commit or export digest. An editorial
change by `seed-transactional-coordination-k153` linked the now-admitted
keep-the-coordination (DM C41) and saga (DM C40) alternatives; no claim
changed. An editorial change by `coordination-receiver-and-trust-edge-k368`
merged the catalogue-coordination register's CC-30 as evidence for the
absorb-repeats row and the idempotent-consumer precondition, and recorded a
reading of that precondition's enabling work. No alias, precondition, cost,
route or relation was added. No claim changed.
Revision 2, by `coordination-receiver-and-trust-edge-k415`, integrates review
`coordination-receiver-and-trust-edge-k414` F2. Changed: the no-op-repeat
precondition's enabling work and Application step 2 ask that a consumer's
handling leave its state unchanged on a repeat that arrives after a later
message, and no longer accept idempotence as enough; the opening paragraph
and the contraindication say the same, and the condition is named
no-op-repeat where it was named idempotent-consumer; the recorded reading
became the evidence row for the change. Revision 1 had no recorded
application, so no exposure is carried.
Revision 3, by `coordination-receiver-and-trust-edge-k417`, integrates review
`coordination-receiver-and-trust-edge-k416` F1. Changed: the no-op-repeat
precondition's enabling work, Application step 2 and the absorb-repeats check
ask that a repeat change neither the consumer's state nor any effect it causes
outside itself, and no longer accept unchanged state as enough. Revision 2 had
no recorded application, so no exposure is carried.
Revision 4, by `publication-scoping-incidental-label-c-k554`, repairs the
requirement branch under the guide's Conditional fields rule. The Classification
bullet now says any still-published promise needs its contract owner's
decision, even if labelled incidental, that only an evidenced never-published
incidental choice or an authorised revision lets the branch proceed, and that
an owed never-published outcome still needs its accounting and its owner's
approval for a drop. The field is no longer scoped to at-most-once alone: the
precondition that consumers accept the relay's delay and ordering tested
consumers' tolerance, so a published order or delay the relay cannot keep is
now a drop on the record whoever relies on it, and the recovery's withdrawal
of the published agreement or identity is one too; the Transition, the
Affected consumers bullet, the Authority row, two obligation rows, a falsifier
and the alternatives follow. The routes, the other preconditions and the
examples were read whole and left, and no quotation was added. Revision 3 had
no recorded application, so no exposure is carried.

Revision 5, by `publication-scoping-incidental-label-c-k574` integrating
review `publication-scoping-incidental-label-c-k573` (F3, F6), repairs two
residual clauses of revision 4. The opening still said that where consumers
tolerate a repeated message the move keeps every promise, which the widened
field contradicts for a published at-most-once, order or delay promise the
relay cannot keep; it now says tolerance is not the test and names the drop
whoever tolerates the change. The two editorial notes after the revision
records said that revision 3 remained current; each now says when it was made
and that a later revision supersedes it. No field, route, precondition or
obligation changed, and no quotation was added. Revision 4 had no recorded
application, so no exposure is carried.

An editorial change by `coordination-follow-up-owner-k375` merged CC-03's
Helland enqueue sentence as evidence consistent with the atomic write step,
without replacing the survey-mediated whole-protocol claim. No alias, route,
condition, obligation, protocol or check changed; when it was made, revision 3
and its original substantive admission remained current, with no exposure
carried, and later revisions above supersede it.

An editorial change by `solutions-delivery-and-commit-k540` adds only
CS-34 duplicate-detection and CS-36 commit-delayed enqueue consistency
in Evidence. No alias, route, weaker repeat witness, state/message contract,
protocol, admission or trial exposure changes. When it was made, substantive
revision 3 remained current; later revisions above supersede it.
`docs/catalogue-evidence/solutions-delivery-and-commit-k540.md` maps the parent
locator to this enclosing commit; no source read is an application.

**Agent premise.** The failure the move removes is a machine one, a crash
between two steps, and does not depend on who writes the code. An agent
writing a new message may place the send before or after the commit without
considering the failure between them, which would favour a fixed pattern. That
is a hypothesis for the trials.

## Examples

**Invented positive case.** An invented clinic system commits each booked
appointment and notifies the reminder service. Store the notification in the
booking's transaction; a relay publishes it; the reminder service ignores an
appointment identity it has already scheduled.

**Invented contrast.** An invented loyalty programme credits points when a
purchase message arrives, and its partner's consumer cannot tell a repeated
message from a second purchase. The message is a consequence of the purchase,
unlike the near miss. The failing condition is the no-op-repeat
condition: give the partner a message identity to deduplicate on first, or
keep the current design.
