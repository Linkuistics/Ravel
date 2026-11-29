---
id: insert-an-intermediary
substantive-revision: 4
title: "Insert an intermediary: queue, mediator or observer"
kind: re-conception
entanglements: [implicit-composition]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [intermediary, message queue, mediator, observer, publish-subscribe, replace method call with domain event, implicit invocation]
conditional: [transition, requirement]
---

# Insert an intermediary: queue, mediator or observer

Adapted from row C53 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), with the
event-coupling findings of the design-representations survey (DR:
`docs/research/design-representations-a.md`). The synthesis carries it as row
EK7.1. The cases below are invented; they are neither executions nor results.
Selection comes first: read the route, its preconditions and the near miss
before the application. The [guide](guide.md) owns the vocabulary, questions
and counter-move rules this entry answers to.

Two parts depend on each other directly: one names the other, calls it and
waits for it, so each is coupled to the other's identity or timing. The move
puts an intermediary between them — a queue, a mediator or an observer
registry — so that neither names or waits on the other. "An intermediary
breaks a dependency" (DM-A §2.2, citing Bachmann, Bass & Nord 2007). The
intermediary then owns what the parts shared: the pending messages, the
current subscribers or the state of their interaction.

The cost is that a static structure becomes dynamic behaviour: "you have to
reason about its imperative, dynamic behavior" (DM-A §2.2, citing Nystrom
2014). The sources disagree on whether the coupling is removed at all. One
side says event-driven design is "often considered to be more loosely
coupled"; the other says "the same basic coupling exists … the interfaces have
changed from request calls to events" (DR §13 item 10, citing Hohpe 2006 and
Fowler 2006). DR's reading is that events move coupling out of the code's
text, and a view must put it back. The one documented reversal is a game
engine whose component manager used "over 5% of our CPU time", after which
components held direct pointers again and a new update-ordering hazard
appeared (DM-A §2.4, citing Mick West 2007). The move therefore states its
composition or it hides it.

## Selection

**Entanglement.** An invented print-shop system has an order service that
calls the typesetting service directly and waits while each job is typeset.
Typesetting is slow and sometimes down, so order entry stalls with it; adding
a second consumer of new orders means editing the order service. The published
contract owes durable confirmation of each accepted job and a proof or explicit
failure within 24 hours,
reported through its job-status API; it promises neither a proof on return nor
an order among jobs. Waiting for typesetting is the current implementation,
not an additional published completion promise.

### Route: implicit-composition

**Choose when:** Two or more parts must interact, and the interaction needs
shared mutable state that neither should own: work pending between parts that
run at different rates, the set of parties to notify, or the state of an
exchange among several colleagues; the parties' direct dependency on each
other's identity or timing is what blocks the boundary; and the composition —
message forms, ordering, delivery and failure handling — can be written down
as the intermediary's contract. Check [the preconditions](#conditions),
especially the stated-composition and the both-sides conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move, its resulting contract and its costs are DM C53 (Bachmann,
Bass & Nord 2007; Nystrom 2014; Mick West 2007, via DM-A row 47 and §2.2).
The stated-composition condition is DR's (§2.2, §2.4, §13 item 10).

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `implicit-composition` question asks whether the
required composition needs a shared mutable state owner. The move applies when
it does: the intermediary is that owner, holding the pending work, the
subscribers or the interaction state, and its contract states the
composition. Where the missing piece is a stateless precedence among parts,
the `no` stream's ordered-composition entries apply and an intermediary adds
state the composition does not need.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the knowledge of the other party, and of when to
reach it, from each direct caller. Before, the caller named the callee and
waited for it; afterwards, it hands a message or notification to the
intermediary, which owns delivery. A responsibility under one owner is
separated, so the current-unit regroup alternative is owed: where the two
parties change together, merge them into one unit so the interaction stays
internal and visible.

<a id="conditions"></a>
### Conditions and route scope

**Signals:**

- `implicit-composition`: one part stalls or fails with another it calls
  directly, although it needs only to hand work on.
- `implicit-composition`: adding a consumer of an event means editing its
  producer.
- `implicit-composition`: several parts coordinate by calling each other in
  pairs, and no one place holds the state of their exchange.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The composition can be stated as the intermediary's contract: message forms, ordering, delivery guarantee and failure handling | Well-formedness | Write the contract before inserting the intermediary. An intermediary without one moves the coupling out of the code's text (DR §13 item 10) |
| Readers seldom need to reason about both sides at once | Quality | Name the changes that touch both parties. "If you often need to think about both sides … don't use the Observer pattern" (DM C53, citing Nystrom 2014); merge them instead |
| The intermediary's cost fits the parties' bounds | Quality | Measure or estimate the intermediary's CPU, latency and memory on the parties' path; a component manager exceeded 5% of CPU (DM C53, citing Mick West 2007) |
| The event flow will be observable where it runs | Quality | Name the view or trace that shows which parties a message reaches. Observing the event flow is a documented challenge (DR §2.2, citing Laigner et al. 2025) |
| The baseline's observable outcomes are preserved except for specifically authorised drops | Preservation | Compare each caller's effects and the joint outcomes across callers/senders with the proposed contract, including slow, unavailable and restarted receivers and mixed direct/intermediary paths during transition. Name an actual discharger and check for every retained promise; a stated guarantee alone does not deliver it. Unknown scope or preservation returns discovery; a loss without the responsible owner's prior approval denies the branch |
| Every dropped published promise has prior contract-owner authority | Authority | Complete the [requirement change record](#requirement-change) and obtain the responsible contract owner's recorded decision before exposing the dropping branch, regardless of consumer inventory. Synchronous completion alone does not exempt ordering, delivery or failure reporting. Unknown publication, affected scope or authority returns discovery; a record without a decision grants nothing |

**Contraindications and alternatives.** If readers keep reasoning about both
parties together, compare merging them into one unit with hiding their
interaction (the regroup in Relations). That is a signal, and merging's whole
predicate decides: at least one of its two-sided tests met by a recorded
observation or a stated scenario, the reason the parties were separated no
longer holding, with no isolation, trust, scaling or independent-ownership
need keeping them apart, no other consumer depending on them staying apart,
and a merged unit that joins no larger coupled cluster. Readers reasoning about
both parties together bears on one of those tests, and does not show that
nothing keeps the parties apart. If the parties' interaction is a multi-step flow
that must be visible and tracked as one process, [orchestrate the
flow](entry-orchestrate-the-flow.md) with a coordinator that owns it. If the
sender must commit its own state and publish the message together, [write the
message in the state change's transaction](entry-transactional-outbox.md). If
the intermediary's overhead breaks a bound, keep the direct dependency; the
survey's reversal is this case.

**Near miss.** An invented tax library computes a price's tax by calling a
rate function that reads a table. A designer proposes an observer so that the
price module is notified of rates rather than calling for them. It looks like
the entanglement: one part depends directly on another. But the rate lookup is
a pure, fast call, and no shared mutable state sits between the parties. The
distinguishing fact is the routing fact: the composition needs no state owner,
so the intermediary adds only indirection; pass the rate in as a value, or
leave the call.

**Forces.** An intermediary lets parties change, fail and scale apart, and new
consumers join without editing the producer (DM C53). The costs are dynamic
behaviour that is harder to reason about, the intermediary's own overhead,
and a flow that no longer appears in any one program's text (DM C53; DR §2.2).
The sources disagree on whether the coupling is reduced or only relocated (DR
§13 item 10).

## Application

1. Name the parties, the direct dependency that couples them, and the shared
   state the intermediary will own.
2. Write the intermediary's contract: message forms, ordering, delivery
   guarantee, and what happens when a party is slow or down. At-most-once
   delivery can lose owed work; at-least-once delivery can repeat or reorder
   it. Compare actual outcomes with the baseline, including each sender's
   order, joint order across senders and delivery or reported failure.
   Identify each retained promise's mechanism and check, and complete the
   requirement record and owner decision for each proposed published drop.
   For pending work, name who handles capacity rejection/eviction, expiry,
   exhausted retries and dead-letter work, and how the caller learns its
   outcome within the baseline terms. A bounded backlog alone qualifies none
   of these; buffering is owed by retained promises, not a proposed label.
3. Choose the form: a queue where the parties run at different rates, a
   registry of observers where one party announces to many, a mediator where
   several colleagues coordinate.
4. Insert it for one interaction; route the direct call through it and keep
   the baseline outcomes except for the specifically authorised drops.
5. Make the flow observable: record which parties each message reaches, in a
   view or a trace.
6. Remove the direct reference once no path uses it.

**Transition (conditional field).** Callers outside the change keep the direct
call until each moves; run both paths behind the callee's existing interface
and compare their individual and joint effects. Qualify retained ordering,
delivery and failure reporting across both paths at each stage; contract-owner
authority must precede a drop at any stage. Drain in-flight direct calls before
removing the reference, and bound the queue's backlog at cut-over.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on any branch that stops
delivering a published promise, regardless of where consumers sit or whether
any are known. Scope the record to the actual changed outcome. Illustrative,
not exhaustive, cases are completion/visibility when the call returns replaced
by later completion; a published order across senders replaced by an unordered
medium; and published delivery, or reporting its failure, replaced by loss when
no receiver is waiting. A mediator or observer that keeps completion can still
drop another promise. Where all published outcomes are retained, or the changed
property was never published, record the evidence for that finding; only then
leave the rest empty. Never-published behaviour that consumers are owed still
needs obligation accounting and the responsible owner's approval for a drop;
nonpublication removes no retained duty. Unknown publication or outcome scope
returns discovery and prevents treating the move as applicable.
Keep the record with the campaign's requirement record, apart from decomposition
work, so no lost promise passes for simplification.

- **Current promise:** the complete published outcome and its timing, ordering,
  delivery, failure and retry terms, including guarantees across senders and
  receivers. Identify publication and the responsible contract owner.
- **Proposed revision:** the exact outcome the chosen form actually delivers,
  its discharger and check: for example later completion within a qualified
  delay/delivery policy, an identified order no longer guaranteed, or loss
  under named receiver-readiness conditions with specified failure reporting
  or its absence. State each drop; do not credit it as preserved or removed.
- **Classification:** whether the promise is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), with the evidence. Any still-published promise needs
  its contract owner's decision, even if labelled incidental. An evidenced
  never-published incidental choice belongs outside this field; its label
  cannot discard an owed outcome.
- **Affected consumers:** direct and dependent callers, senders and receivers
  that rely on any changed outcome, including joint order and failure
  observations. Unknown scope needs discovery. An empty inventory, or all
  known consumers inside the change, does not authorise a published drop.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** a synchronous form where it actually
  preserves completion; an ordering mechanism spanning the affected senders
  where order is owed; qualified buffering/delivery and failure reporting
  where those are owed; merging the parties; or leave the design as it is.
  Qualify each alternative against the whole baseline promise. No form's name,
  a queue or a persistent trigger alone proves it keeps the promise.

## Result

**Contracts.** Each party depends on the intermediary's contract, not on the
other's identity or timing. The intermediary owns the pending messages,
subscribers or interaction state, and its contract states ordering, delivery
and failure handling.

**Preserved obligations.** Preserve the baseline's complete observable outcomes
for individual callers and their joint composition, except for specifically
authorised drops recorded as such. Retained completion, order, delivery and
failure reporting each need an actual discharger and check. Publication, not
consumer inventory, triggers requirement accounting. Instantiate the conditional
rows below in the campaign record: choose one disposition, actual discharger
and check for each obligation, separating retained duties from authorised drops.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Know which party handles the work, and when | Moved from each caller to the intermediary | The contract names every consumer; callers name none |
| Hold work pending where retained outcomes require it | Moved to the intermediary's named buffer owner; a transient form supplies no buffer | Test absence, capacity, eviction, expiry, retry exhaustion and dead-letter handling: every owed outcome still reaches its caller within the baseline terms; a backlog bound alone is insufficient |
| Deliver each message under retained baseline terms and any introduced guarantee | Moved where already owed, otherwise introduced, to a named delivery owner/mechanism. A weaker guarantee records each owed drop and prior owner approval, with a requirement record for published drops | Replay failing/restarted and competing consumers, duplication and redelivery; compare delivery, order and failure reporting with both baseline and proposed terms |
| Make the interaction visible | Introduced; the view or trace discharges it | A reader can name every party a message reaches |
| Complete the effect before returning where published | Kept by a qualified synchronous form; dropped on a later-completion branch only on the owner's recorded authority, with no preservation credit | Completion/visibility replay and the branch's requirement record and prior decision; consumer inventory alone grants nothing |
| Honour owed order within each sender and across senders | Kept by a named mechanism covering that order, including mixed paths; otherwise an authorised drop, with no preservation credit | Compare interleaved histories, redelivery and competing consumers with the baseline order; record each drop and decision, including the requirement record where published |
| Deliver or report failure as the baseline promised | Kept only by qualified delivery/failure handling; discard, expiry or exhausted retries can drop it as well as receiver absence, only on the owner's recorded authority, with no preservation credit | Replay absent, slow, down and restarted receivers; compare delivery and caller-visible failure observations, then the requirement record and decision for each drop |

**Costs and failure modes.** Dynamic behaviour harder to reason about; the
intermediary's CPU, latency and memory; a flow no longer visible in program
text. The move fails where readers must still reason about both parties, where
its overhead breaks a bound, and where no contract states the composition.
Silently losing owed work or exposing a dropped promise before owner approval
also fails the move, however small the backlog.

## Check and recovery

Check **preservation** by replaying each caller's scenarios before and after,
with the consumer slow, absent, down and restarted. Also check joint histories
from interleaved senders, including direct and intermediary paths during
transition, against owed order and delivery/failure observations. Include
capacity overflow, eviction, expiry, exhausted retries, parked dead-letter work,
redelivery and competing consumers. Per-caller success establishes neither that
sender's promised order nor order across senders, and a silent loss
does not preserve an owed failure report. Compare retained promises with their
actual dischargers; check each dropped promise's revised outcome and prior
contract-owner decision. These are proposed checks, not results.

Check **improvement** with one recorded change: add a second consumer of the
same messages. Does it need no edit to the producer? Falsifiers include a
change that still edits both parties, a message whose consumers no reader can
name, and an overhead that breaks a bound.

**Inverse/recovery.** Route the callers back to the direct call and remove the
intermediary, as the survey's reversal did, only after qualifying the restored
contract and the mixed-path handoff. Identify pending work and already exposed
effects first: switching back cannot recover a lost message or undo an observed
order. Restore dropped promises for future interactions with qualified
mechanisms; otherwise retain a supported stopping state and escalate forward
repair to the responsible owner. Reversal does not erase the requirement record.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | [Merge the two parties into one current unit](entry-merge-units-that-change-together.md) | Changes keep touching both parties, so readers must think about both sides; keep their interaction internal and visible |
| `alternative-to` | [Orchestrate the flow](entry-orchestrate-the-flow.md) | The interaction is a multi-step flow that must be visible and tracked as one process |
| `composes-with` | [Write the message in the state change's transaction](entry-transactional-outbox.md) | The sender must commit its state and hand the message to the intermediary together |
| `inverse-of` | Restore the direct dependency (unlinked) | The intermediary's overhead broke a bound or hid the flow; the survey's documented reversal |
| `alternative-to` | Baseline: leave as is | The direct dependency is fast and stable, and no other consumer is expected |

## Evidence

**Origin.** Adapted from the combined research's C53 transformation, with the
design-representations survey's findings on event coupling. The routing
predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| An intermediary breaks a direct dependency; the parties no longer depend on each other directly | DM C53; DM-A row 47 and §2.2: Bachmann, Bass & Nord 2007 (A; tactics "derived from expert practice") |
| Dynamic behaviour is harder to reason about; "If you often need to think about both sides … don't use the Observer pattern" | DM C53; DM-A §2.2 and row 47: Nystrom 2014 (A/R) |
| A component manager cost over 5% of CPU and was reversed to direct pointers, with a new update-ordering hazard | DM-A §2.4 and the over-decomposition signals table: Mick West 2007 (R). One first-hand report |
| Events move coupling out of the code's text; the sources disagree on whether it is reduced | DR §2.2 and §13 item 10: Hohpe 2006 (A), Fowler 2006 and 2017 (A), Netflix Conductor documentation (R) |
| Observing the event flow is a documented challenge | DR §2.2: Laigner et al. 2025 (M), a mining study of Stack Overflow questions |
| The intermediary is a new responsibility in a module of its own, and its form follows the dependency it breaks | SEI, Use an Intermediary (§6.3.4): "Create a new responsibility to act as the intermediary, and create a new module for it."; "if A is a data producer and B is a data consumer, a Publisher-Subscriber intermediary will remove A's knowledge that B is a consumer." This is Bachmann, Bass & Nord 2007, the report behind the first row, read in full by the catalogue-moves register, CM-62 (A: argued from a cost model). Supports Application steps 1 and 3. The tactic is driven by a dependency and states no shared-state condition, so it does not support the route's predicate |
| A direct call couples the caller to the callee's identity and timing; afterwards both sides know only the message | Schwentner, Replace Method Call with Domain Event: "A method call causes relatively strong coupling. The calling object has to know the called object. Also, the communication is synchronous."; afterwards "both sides know the event only." Via the catalogue-moves register, CM-62 (A). Supports the route's identity-or-timing condition, in the observer form. The source does not state the cost of making a synchronous call asynchronous; the later-completion case of the requirement field and its record are this entry's own |
| The intermediary can be removed again by a named reverse transformation | SEI: "The reverse transformation must be used to remove the tactic." (§8.4); the Broker variant's Direct communication is "a removal of one application of the Use an Intermediary tactic" (§11.4). Via the register, CM-62 and §4 (A). Supports the unlinked `inverse-of` row beside the survey's reversal; the report states no condition for the removal |
| An intermediary can leave part of the coupling in place, and moving to one reaches every party | SEI: "Pipes break some, but not all, dependencies between adjacent filters" (§9.3). Bisig, ar/18, Centralize message routing and transformation to increase flexibility: "This requires a change in all involved parties." Via the register, CM-62 (A). The first supports the Forces' disagreement over whether the coupling is removed; the second supports the Transition field, which moves the parties one at a time |
| A middle unit that owns when a value is recomputed lets its producer and consumers change apart | Parnas, Clements & Weiss's Data Banker Module "determines when new values for these data are computed.", and "The producer and consumers of a particular datum can be written without knowing whether or not the Data Banker stores the value or when a stored value is updated." (ICSE 1984, B:3.3; full). Via the catalogue-forces register, CF-21 (A; R for the A-7E design). Supports the Forces' claim that parties change apart, and the Boundary effect's separation of when to reach the other party from each party. **Recorded, not adopted:** the data banker as a fourth form, with the source's exclusion as its contraindication: "The Data Banker is not used if consumers require specific members of the sequence of values computed by the producer or if they require values associated with a specific time". A stored latest value with an update policy is not among the three kinds of state the route names, and the remedy also hides the update policy behind one owner, which is [hide a changeable decision](entry-hide-a-changeable-decision.md)'s move, so the source does not tell the two entries apart. The register hands the data banker to the coordination cluster (§8.2) |
| The move is catalogued at the architecture, domain-model and code scales | The register read the SEI report's and SAIP's Use an Intermediary, Schwentner's Replace Method Call with Domain Event and Bisig's ar/18; it records Kerievsky's Replace Hard-Coded Notifications with Observer, Zimmermann's Split Connector into Component and Connectors ("Re-ify Collaboration") and the Interface Refactoring Catalog backlog's Introduce Event Streaming by name only. All A. A catalogue's listing is not evidence that the move pays |
| The intermediary is inserted for one interaction and the direct call routed through it, and the direct reference is removed once no path uses it (Application steps 4 and 6); and, on one reading of them, each party depends on the intermediary's contract and no caller names a consumer (the Contracts, and the check of the first row of the obligations table): a call left between two components that an event connector also links. **Recorded, not adopted:** such a call as a failure mode, with a predicate over a recovered architecture as its check | **The structure.** By the catalogue-smells register's record for CS-25, Garcia, Popescu, Edwards & Medvidovic name as a smell a pair of components that two connectors of different kinds link (QoSA 2009, §5.4; full access; R, by the register: one observed case, in the authors' own system). Their example of the harm is a procedure call that can go round the order in which an event connector delivers events, and they add that the good effects of the two connectors may cancel each other out. Both sentences are hedged, and the record reports the structure and its removal, and no order that was seen to break. In this entry's terms, by our reading, it is a party that hands some work to the intermediary and still calls the other party for other work. **Where this entry has that state.** Application step 4 inserts the intermediary for one interaction, and step 6 removes the direct reference once no path uses it; between the two a pair can be linked both ways, by our reading, and no field says for how long. The source's harm is consistent with step 6, and no more: the step names no order, and gives no ground for the removal. **The remedy.** By the register's report, in the authors' case the direct call was replaced by a route through an event connector, and they give no general refactoring. It is consistent with Application steps 4 and 6, and no more: it is one case, and states no condition and no order kept. **Two readings of the result.** The Contracts have each party depend on the intermediary's contract and not on the other's identity or timing, and the check of the first row of the obligations table has callers name no consumer. Read of every use that a caller makes of a consumer, both deny a pair linked both ways, and the source's harm is consistent with them, and no more. Read of the work that was handed to the intermediary, neither speaks of a call that stays for other work. The credit is on the first reading alone. **The harm.** Revision 1 named no order between a message the intermediary holds and a direct call that goes round it. Revision 2 checks any retained published order across mixed paths and requires prior authority for an actual published drop. That repair is authored contract accounting, not adoption of this source's structural failure detector. **The proposal.** The register proposes the structure as a failure mode of this entry, with a predicate as its check: two components joined through two connectors of different kinds, in an architecture recovered from the code, from a later paper by two of the same authors. Neither is adopted. A failure mode and a check are new fields. The harm is asserted, and hedged, and the case is of the structure and not of the harm. The authors say that the structure may be acceptable in some cases, such as a desktop program that takes its user's input through both kinds of connector, and give no observation that tells such a case from a harmful one, so a check on the predicate would report the case that its source says may be acceptable. **The exception** is recorded as its authors' own. Whether it disagrees with this entry turns on the reading above. On the first reading the result denies a pair kept linked both ways, and the source would leave one; on the second no field reads the case. The record does not say that the desktop case is one pair that an intermediary also links, so no disagreement is recorded as shown. No field keeps a call beside the intermediary for good; the nearest are Application steps 4 and 6, which leave the reference while a path uses it and state no condition for keeping it. The row below on what a bus gathers lists the fields of this entry that leave a direct dependency as it is. **A report of the same kind, by our reading.** The register's record for another candidate has, from one author's judgement of every match of a rule in one framework, a mediator that the code bypassed, judged a real design fault; it is the register's report, with no sentence of the source, names no order, and is credited to no field. **False positives.** None was measured, by the record. Via the catalogue-smells register, CS-25. The evidence register's disposition for CS-25 has the quotations and the other entries that were read |
| An intermediary with no stated contract moves the coupling out of the code's text, and the move fails where no contract states the composition (the opening's last sentence, the cell of the first precondition, and the Costs); the flow must be made observable, and a message whose consumers no reader can name falsifies the improvement (the fourth precondition, Application step 5, the fourth row of the obligations table, the Forces' third cost and the improvement check); the contract names every consumer (the check of the first row of the obligations table): dependencies that a shared event bus hides. **Recorded, not adopted:** a detector's rule for a bus, as a signal, and what the bus buys, as an exception | **The description.** By the catalogue-smells register's record for CS-60, Garcia, Popescu, Edwards & Medvidovic find the smell that they call Ambiguous Interfaces especially in publish-subscribe systems, where components exchange event messages over one shared bus and their interactions are not explicitly modelled (QoSA 2009, §5.3; full access; R, by the register's grading of the catalogue). Every component then appears to subscribe to every event, though it may discard the event at once, so a change to one publisher could reach all the others; and determining the real dependencies of the system that they studied was, they report, difficult. **What it is consistent with.** With the fields named above but the last, and no more. The authors' cause is an interface that takes every message through one general entry point, which no field of this entry names; the contract of the first precondition has message forms, and does not say that a party's interface must show which messages it takes. Their sentence on a change is hedged and reports no change that was made. **The remedy** that they name is a more exact interface, which would narrow the possible subscribers to a publisher and make the system easier to understand. It is consistent with the check of the first row of the obligations table, in which the contract names every consumer, and no more: it speaks of understanding and names no contract. **What the bus buys.** By the register's record for CS-14, the same authors say that with the single entry point the system that they studied achieves dynamic adaptation with ease, and they give no sentence on where this smell is acceptable. What buys it is the entry point, which is the smell itself and which no field names, and the record does not define dynamic adaptation. It is recorded as its authors' own, as the row for CS-14 in the entry for a dispatching operation recorded it, and credited to no field. **A rule that no signal states.** Walker, Das & Cerny detect a service bus as a module with a very high number of connections, about as many inward as outward (their article; by the register, their detector was checked on two benchmarks that its own group counted by hand). It is not adopted as a signal. This entry's signals are of parts that have no intermediary yet, and a rule for one that exists would widen them, which is material; it comes with no case. No precision is cited for a signal. **False positives.** None was measured, by the record. Via the catalogue-smells register, CS-60, with one sentence of its record for CS-14. The evidence register's disposition for CS-60 has the quotations |
| **Recorded, not adopted:** business logic that gathers in a central bus as a failure mode, and the registering of services as a cost; with the fields of this entry that leave a direct dependency as it is, that decline the intermediary for another move, and that count a cost of it | **Logic in the bus.** By the catalogue-smells register's record for CS-60, Neri, Soldani, Zimmermann & Brogi make a smell of an enterprise service bus that stands as one central hub with the services as its spokes, and say that such misuse may draw the business logic to the centre and leave the services dumb (their review's §4.4; the preprint, full access; A: a review of 41 studies, 6 of which discuss this smell, and by the register none of whose entries was observed in a system). Their remedies are to change the topology so that nothing depends on a single instance of one middleware component, and to leave the logic with the services. Taibi, Lenarduzzi & Pahl list the use of such a bus as an anti-pattern, which 2 of their 27 interviewees reported, and would put a lighter message bus in its place (the author version's Table 1.3; full access; M for the interviews). **What this entry has.** The route names the three kinds of state that the intermediary owns, pending work, the parties to notify and the state of an exchange, and the Contracts repeat them; no field says that it owns nothing more. The provenance below already records Bisig's sentence on a broker overloaded with business logic as a failure mode that this entry does not state, and the row above on a middle unit records as not adopted a fourth form whose unit holds a stored value with the policy for updating it. **Why nothing is added.** A failure mode is a new field. Neri et al. and Bisig assert it, and no source gives an observation that tells an intermediary that holds too much from one that does not; the register's record lists that test among what no source supplies. Taibi et al.'s interviewees reported the use of such a bus, and the record gives no sentence of theirs on logic in it, so their reports are no case of the failure. The sources also differ on the remedy, by the register's reading: one keeps the bus and moves the logic out, and the other puts a lighter bus in its place. A count of interviewees and a count of studies are no finding about a signal of this entry. **The registering of services.** Taibi et al. name, as the bus's only cost, the added work of registering services on it and removing them, and Walker, Das & Cerny say that the approach has points for and against. The nearest fields are the check of the first row of the obligations table, in which the contract names every consumer, and Application step 5, which records which parties each message reaches; by our reading each needs an entry for a consumer that joins. Neither counts that as a cost, and the first sentence of the Forces has new consumers join with no edit to the producer. The sentence is consistent with those two fields, and no more: it names a complexity that no field counts. The cost is recorded as its authors' own and is not adopted, since it comes with no case. **The fields**, from revision 1 as it stood before the k333 merge, in its order, for the reading of an exception or a cost. A field with two halves is listed for each. *That leave a direct dependency as it is, or return to it:* the opening's reversal, in which components held direct pointers again; the contraindication for an overhead that breaks a bound; the near miss, in its last alternative; Application step 4, which inserts the intermediary for one interaction, and step 6, while a path still uses the reference; the Transition, for callers outside the change; the requirement record's last alternative; the Inverse/recovery; the `inverse-of` and baseline relations; the evidence rows on the component manager and on the reverse transformation; and the contrast, in which the direct call remains. *That decline the intermediary for another move or design:* the route's pointer to its conditions, for the both-sides condition; the routing rationale's last sentence; the Boundary effect's regroup; the cell of the second precondition; the contraindications for readers who reason about both parties and for a flow of several steps; the near miss, in its first alternative; the requirement record's alternative of merging the parties; the regroup row of the Relations and its `alternative-to` row for a flow; the evidence row on dynamic behaviour, in its second half; and the contrast, in which the parts stay together. *That count a cost of the intermediary:* the opening's third paragraph; the route's pointer to its conditions, for the stated-composition condition; the routing rationale's last sentence, for state that the composition does not need; the first, third and fourth preconditions, with their cells, and the cell of the authority precondition, for a completion that a queue makes later; the contraindication for an overhead that breaks a bound; the near miss, for indirection; the Forces, from their second sentence; Application step 5, for the view or trace to keep; the Transition, for the backlog to bound at cut-over; the requirement record, for the completion promise that the asynchronous branch drops; the Preserved-obligations sentence, for a drop that is authorised; the second row of the obligations table, for its backlog, the third and fourth rows, and the dropped half of the last; the Costs and failure modes; the improvement check's falsifiers; the condition of the `inverse-of` relation; the evidence rows on dynamic behaviour, in its first half, on the component manager, on coupling moved out of the code's text, on observing an event flow and on coupling that an intermediary leaves in place; the last sentence of the Agent premise; and the contrast, for the overhead. *The lists leave out* the route's own clauses, since a failed clause returns no match and names no destination, and the fields above say where each such case goes; the opening's first two paragraphs; the Entanglement; the Predicate-origin paragraph; the rest of the routing rationale; the Boundary effect's statement; the signals; the preservation precondition, and the condition of the authority precondition; the contraindication for a sender that must commit its state and publish together, and the `composes-with` relation, which point to a move that composes with this one; the first sentence of the Forces; Application steps 1 to 3, and step 4's clause on keeping the call's result semantics; the rest of the Transition; the requirement record's Classification and Authorising-owner lines and its first alternative, and the kept halves of the Preserved-obligations sentence and of the last row of the obligations table, which hold back the asynchronous branch or keep the completion promise by a synchronous form of this move; the Contracts; the first row of the obligations table; the preservation check and the improvement check's question; the Origin paragraph of the Evidence, its other rows, the paragraph on what each source preserves, and the provenance, lifecycle, admission and revision records; the rest of the Agent premise; and the positive case. That revision-1 inventory named neither an order that a call beside the intermediary could escape nor what an intermediary may not hold. Revision 3's Transition and preservation check qualify owed order across mixed paths; this is authored accounting, not source support. The quotations are in the evidence register's disposition for CS-60 |
| A party that coordinates others removes their direct references to each other (the mechanism claim, and the mediator form of Application step 3) | Wirfs-Brock, of the coordinator stereotype: coordinators "proved their worth simply by eliminating the need to hard-wire direct references between objects" (the author's articles and tutorial notes; full; A). It is consistent with the mechanism claim, that neither party names the other, and with the mediator form, and no more: it names no shared state, so, like the SEI tactic, it does not support the route's predicate. Via the catalogue-coordination register, CC-25, whose Contributes-to line proposes it as a source row; the rest of that record is disposed of in [orchestrate the flow](entry-orchestrate-the-flow.md) |
| The medium decides how well the move performs (the cost precondition and the third row of the obligations table); its contract states an order (the first precondition and Application step 2); message passing trades logical for operational complexity (the Forces); the change from a synchronous call to an asynchronous one is the business's to decide (the authority precondition and the asynchronous branch); the observer form under its established name implicit invocation (the aliases). **Recorded, not adopted:** a distributed medium's fairness and livelock as a contraindication; the medium's own availability, and a change of middleware, as costs; a broker's protocol cost as a force; and push in place of polling as an Application variant | **The medium.** *Our Pattern Language*'s Event-based, implicit invocation (the page; full; A): "The Medium that performs listener registration and event dispatch essentially determines the performance and the effectiveness of the implementation of this pattern." It is consistent with the third precondition, an intermediary whose cost fits the parties' bounds, and with the third row of the obligations table, delivery that the intermediary discharges, and no more: it names no bound. The page's medium registers listeners and dispatches events to them, which is the mechanism of the observer form that the aliases observer and publish-subscribe already name, so *implicit invocation* is added as an alias, editorially under the catalogue-moves merge pattern. **The order.** The same page: announcers do not know "in what order the events from different posters will be received". The record lists the order across posters as dropped by the medium. It is consistent with the first precondition and Application step 2, whose contract states ordering, and no more. Revision 1 left the published-order question to `intermediary-dropped-order-and-delivery-k406`. Revision 2 requires a branch-scoped record and prior contract-owner authority for an actual published order that is dropped, and joint histories across senders for one retained. This accounting is our synthesis: not knowing an order does not establish that any particular baseline published one. **The trade.** Nygard's Decoupling Middleware, in *Release It!* (the author's slides; summary; A, by the record): "Request-reply: logical simplicity, operational complexity" and "Message passing: logical complexity, operational simplicity". The record proposes them as forces. The Forces already state both halves, parties that change, fail and scale apart, and dynamic behaviour that is harder to reason about, so they are evidence for the Forces, and no more: two lines of one slide. **The business decides.** Nygard: "Changing from synchronous to asynchronous semantics implies business rule discussions." It is consistent with the synchronous-to-asynchronous case of the authority precondition and requirement field, in which the published contract's owner decides, and no more. It supports no general claim about ordering or other delivery drops. It is the first source this entry has for that case's premise; the row on Schwentner's page says that his states no cost of the change, and the branch's record and fields stay our synthesis, as the new-synthesis row says. **Not adopted.** *A change of middleware:* Nygard's "Changing middleware usually implies a rewrite." No field counts it; the entry chooses no middleware, and the line comes with no case. *A distributed medium:* "A distributed approach, however, makes it more difficult to guarantee fairness and livelock freedom" (the page above), proposed as a contraindication. A contraindication is a new field and needs an alternative, which the record does not give, and the sentence comes with no case. *The medium's availability:* Richardson's Messaging page (full; A): "Additional complexity of message broker, which must be highly available". No field counts the intermediary's own unavailability: the cost precondition names its CPU, latency and memory, and the preservation precondition a slow or unavailable callee. The catalogue-smells block's row for CS-60 found the same gap beside Neri et al.'s remedy of a topology with no single middleware instance. A cost is a new field, and this is one sentence of a pattern's resulting context, with no case, so it is recorded as not adopted and noted for the maintainer. *A broker's protocol cost:* Neri et al. rank a message broker as costlier than a circuit breaker, because it changes the interaction protocol between the two services (the preprint; full; A). The sentence is already cited in [state a failure rule for a remote call](entry-state-a-failure-rule-for-a-remote-call.md), whose Relations link this entry as an alternative. It is consistent with the Transition, which moves each party in turn, beside Bisig's sentence that the move reaches every party, and no more; proposed as a force, it is not adopted, since its comparison is with a breaker that this entry does not name. Register §4.9 sets it beside Nygard's ranking of the breaker below handshaking, which is CC-36's. *State Watch:* Joshi's push in place of polling (chapter 27; summary) is proposed as an Application variant; the record gives no sentence of it, and a variant would add a step. **Supporting no field**, each listed with no sentence: *Patterns for Parallel Programming*'s Event-Based Coordination (PLoP 2003; full) and Neri et al.'s message router; Bhushan's router, which [merge units that change together](entry-merge-units-that-change-together.md) holds as not adopted, has none in this record either. Via the catalogue-coordination register, CC-26. The evidence register's disposition for CC-26 has the accounting |
| Whether the intermediary holds a message that no party is ready to take (Application steps 2 and 3, and the second row of the obligations table); a later completion under a stated delivery guarantee (the requirement field's later-completion Proposed revision) | **The triggers.** The workflow control-flow patterns (Russell et al., BPM-06-22; full; T for the patterns' models and A, by the record). Of WCP-23 Transient Trigger's signals: "If they are not acted on immediately, they are irrevocably lost."; of WCP-24 Persistent Trigger: "the signalling activity can be certain that the trigger will result in the activity to which they are directed being initiated" at once or later. The record reads the pair as the question whether the intermediary buffers. They are consistent with Application step 2, whose contract states the delivery guarantee and what happens when a party is slow or down, with step 3, which chooses a queue where the parties run at different rates, and with the second row of the obligations table, which moves holding pending work to the intermediary; the persistent trigger is also consistent with the requirement field's later-completion Proposed revision, an effect that completes after the call under a stated delivery guarantee. No more: they are constructs of a process engine, with no case. **What a transient form drops.** The record lists delivery as dropped by a transient trigger, whose receiver must already be waiting. Revision 1 left this question to `intermediary-dropped-order-and-delivery-k406`: a silent loss fails preservation where delivery or a failure report is owed. Revision 2 accounts explicitly for a proposed authorised drop of that published outcome, and checks retained delivery and failure observations with absent receivers. This is our synthesis; neither trigger by its name establishes a complete application delivery/failure contract. **No route** is added for the record's second kind, `step-coordination`. Via the catalogue-coordination register, CC-64; its other proposal is disposed of in [turn a race into a domain process](entry-turn-a-race-into-a-domain-process.md) |
| The routing answer, the stated-composition condition, the near miss and the branch-scoped requirement accounting, joint preservation checks and recovery qualifications | New synthesis. Revision 3 applies the guide's publication rule to completion, ordering and delivery/failure outcomes. CC-26 and CC-64 prompt those cases; neither source establishes a particular baseline's promise, a drop or owner authority |
| Shared exchange state can sit behind a resource instead of requiring clients to know each other's identity or availability | Zimmermann, Stocker, Lübke, Zdun and Pautasso's MAP Data Transfer Resource, public Context/Problem/Solution, freshly read (A: pattern argument). Via catalogue-evolution CE-03 / MAP-09. Its shared storage endpoint and creation/retrieval operations support this entry's intermediary-held exchange state and identity/time decoupling in general form. It prefers client business-data ownership; that differs from control of the resource's store and does not transfer business rules to the intermediary. No ownership preference, polling step, alias or split-invariant route is adopted. The page supplies no complete baseline delivery/order/failure contract, preservation check or recovery. Retaining a latest value need not deliver every owed change; storage alone qualifies no duty in this entry |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**What each source preserves.** No source of the catalogue-moves merge states
what inserting an intermediary keeps (the register's "Empty" for CM-62). The
SEI report argues its tactics from a cost model of modification. Schwentner's
page states no invariant, although its move makes a synchronous call
asynchronous. Zimmermann's architectural refactorings keep only "intended
semantics" (register §8.1, citing Stocker & Zimmermann 2021, after Stal). This
entry's preservation precondition, individual and joint observable outcomes
with slow, absent, unavailable and restarted receivers and mixed paths, and
its authority condition on a published promise are its own, and no catalogue
source discharges either
(catalogue-moves register §8.1; our reading). The catalogue-forces source
merged here (CF-21) is a criterion: it judges where a boundary should fall
and preserves nothing. The catalogue-smells register's records for CS-25 and CS-60
describe smells, one case and remedies, and state no preserved property.

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.7 row C53;
`docs/research/decomposition-moves-a.md` row 47, §2.2's intermediary item,
§2.4's failed-decomposition table and the over-decomposition signals table;
and `docs/research/design-representations-a.md` §2.2, §2.4 and §13 item 10.
Access is survey-mediated, not a fresh primary-source read. Short quotations
are the surveys' quotations of their sources.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-62, §1
(access and licences), §4 (inverse pairs) and §8.1. Its access was full for
the SEI report, Schwentner's page and Bisig's ar/18; summary for SAIP,
Kerievsky's online entry and Lakos's slides; and names only for Zimmermann's
and the backlog's entries. The quotations are the register's, which it
checked against its saved source texts. The SEI report and the books are
summarise-only, so nothing here adapts their wording.

- **No alias** for the SEI report's and SAIP's Use an Intermediary. The
  tactic is driven by a dependency, states no shared-state condition, and
  has as its special case the move of [restrict dependencies to declared
  paths](entry-restrict-dependencies-to-declared-paths.md), which this
  catalogue keeps apart, so a key lookup would lead that entry's reader
  here; the entry already has the alias intermediary. None either for Bisig's ar/18,
  which is driven by flexibility and names transformation as well as
  routing, or for the names the register records without their triggers.
- **Recorded, not adopted:** Bisig's trade-offs "Centralized integration
  component (broker) is overloaded with rich business logic" and "Avoid to
  implement your own message broker.", a failure mode and a build-or-buy rule
  this entry does not state. Lakos's adapter that breaks a cyclic link-time
  dependency between subsystems (CppCon 2016 slides, summary) supports no
  claim: its driver is a cycle, and the register records no state it holds,
  which is the near miss's indirection case.
- The deferred-binding tactics that use an intermediary, which register §5.1
  reads as deliveries of this move, stay that row's, for
  `moves-unmapped-and-screened`. Van den Tillaart's intermediary analogy
  (§5.3) supports no claim.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-21,
§1 and §8.2. Access was full for the ICSE 1984 edition of Parnas, Clements &
Weiss. The quotations are the register's. The paper carries an IEEE copyright
line only, so it is summarise-only, and nothing here adapts its wording. The
data banker's name gave no alias, since the form is not adopted. The record's
other sources support no field of this entry; the register's CF-21
disposition lists them.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-25
and CS-60, with sentences of the records for CS-09 and CS-14, and the
register's §1, §4.5, §4.9, §5.1, §5.3, §8.1, §8.2 and §9. By the records'
Sources lines, with register §1 and §9 for the copies read, its access was
full for §5.3 and §5.4 of Garcia et al.'s QoSA paper, for Mo, Garcia, Cai &
Medvidovic's 2013 paper, for §4.4 of Neri et al.'s preprint and for Table 1.3
of Taibi, Lenarduzzi & Pahl's author version. Walker, Das & Cerny's article is
the register's secondary source for the 2018 names, and its own rule for a bus
is quoted from it. Nothing is quoted in the rows that this merge added: each
source is paraphrased, and the quotations are in the evidence register's
dispositions for CS-25 and CS-60, where the mining register checked them
against its saved source texts. A figure given without a source's sentence is
the register's report. Register §1 lists the service-based repository's own
wording as adaptable for CS-25, and Taibi et al.'s author-version text for
CS-60 (MIT and CC BY-SA 4.0); nothing adapts any source's wording. Extraneous
Adjacent Connector, Ambiguous Interfaces and ESB usage name a situation, so
none gives an alias. CS-25's Kinds line gives `step-coordination` and this
entry's route as its second kind, and CS-60's gives this entry's route first;
no route is added. The records' other sources, and what was not adopted, are
listed in their dispositions.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-25, CC-26 and CC-64, and its §1, §4.6, §4.9 and §5.3. By the records'
Sources lines and register §1, access was full for Wirfs-Brock's articles and
tutorial notes, the *Our Pattern Language* page, Richardson's Messaging page,
Neri et al.'s preprint, the PLoP 2003 paper of *Patterns for Parallel
Programming* and the workflow control-flow patterns report, and a summary for
Nygard's slides and Joshi's chapter 27. The quotations are the register's,
which it checked against its saved source texts. All the sources are
summarise-only, and nothing here adapts their wording. Implicit invocation is
added as an alias, as the row on the medium says; Decoupling Middleware,
Messaging, add message broker, Event-Based Coordination and the triggers give
none, since each names a technology, a refactoring of one smell or a
construct of a process engine rather than the move. The records' Kinds lines
give this entry's route first, and `step-coordination` for CC-64; no route is
added. Register §4.6 lists no guarantee for the three; their Obligations lines
list the order across posters and a transient delivery as dropped, and the
revision-3 requirement accounting and joint checks cover both where actually
published and dropped; that mapping is authored synthesis, not a source's
statement of the catalogue's authority policy.

**Lifecycle/trial rationale.** Active after repeated full admission of revision
3; untested because no actual application of this revision has been recorded.
Known uses of this exact entry: none.

**Historical admission record, revision 1 (superseded by revision 2 below).** Author: the commissioned seed session
`seed-explicit-coordinators-k154`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence was **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form;
`implicit-composition` answers `yes` because the intermediary owns the
composition's shared mutable state; the tax-rate near miss tests the routing
fact. The evidence register holds the record.

**Historical admission record, revision 2.** Author and admitter: the commissioned implementation
session `intermediary-dropped-order-and-delivery-k406`, under the repository
owner's catalogue-coordination / catalogue-breadth maintenance commission.
Historical independence: **self-admitted** — author and admitter are one session, so this
supplies no independent support. Rationale: the full revision-2 entry was read
against the guide's Entry form, Conditional fields and Maintenance, and the
catalogue specification's Entry contract and Regrouping and replacement.
The sole `implicit-composition` route still answers `yes` at question revision
2: the intermediary owns required shared mutable composition state. The pure
tax-rate near miss still lacks that state. Requirement accounting is scoped to
actual published drops, including joint order and delivery/failure, with prior
authority; every retained guarantee needs a mechanism and check. The regroup,
orchestration and outbox relations retain their distinct complete conditions.
The evidence register holds the admission and old/new locator mapping;
independent review is a separate `review-impl` step.

**Admission record.** Author and admitter: `merge-contraindications-k580`, a child of
`merge-inverse-whole-predicate-k242`, under the repository owner's commission
for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no
review leaf. Independence: **self-admitted**. Full revision-4 read against the
guide's Entry form, Conditional fields and Maintenance and the catalogue
specification's Entry contract: sole implicit-composition/yes at question
revision 2, with the state-owner predicate and the tax-rate near miss
unchanged; the contraindication's merge nomination and the entry's other
relations were read against merging's whole predicate. The register holds the
admission and locator mapping. No independent admission or application result
follows.

**Historical admission record, revision 3.** Author and admitter: `intermediary-dropped-order-and-delivery-k501`,
under the repository owner's catalogue-coordination / catalogue-breadth
maintenance commission. Historical independence: **self-admitted**. Full revision-3 read
against guide Entry form, Conditional fields and Maintenance and specification
Entry contract: sole implicit-composition/yes at question revision 2, unchanged
state-owner predicate and tax-rate near miss; concrete retained dischargers,
per-sender/joint/mixed-path checks and prior authority for owed drops. Regroup,
orchestration, outbox and no-change alternatives remain distinct. The register
holds admission and locator mapping. No independent admission or application
result follows.

**Revision record.** Substantive revision 4, by `merge-contraindications-k580`
under `merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material:
the contraindication said that if readers keep reasoning about both parties
together, they are to be merged into one unit rather than their interaction
hidden, on one test with no hand-over. It now compares merging with hiding the
interaction, takes that fact as a signal, lists that entry's whole predicate
and says that readers reasoning about both parties together bears on one of its
tests and does not show that nothing keeps the parties apart. The typed regroup
row, the Boundary effect's owed regroup and the precondition cell that quotes a
source's advice to merge, which nominate the regroup or name it at the point
where this entry's own condition fails, were read and left. The routes,
preconditions, near miss and other relations were read and left, and no
quotation was added. Revision 3 had no recorded application, so no exposure is
carried.

**Historical revision record, revision 3.** Substantive revision 3, by
`intermediary-dropped-order-and-delivery-k501`: material pending-work/delivery
qualification, per-sender order, incidental-label authority and owed unpublished
accounting repairs, with a concrete invented baseline and dischargers. Full
admission repeated, active/self-admitted/untested. Editorial live evidence
locators and revision-1 inventory labels are corrected without new source
support. No route, question or alias changes. Historical revision 2 follows.

An editorial change by `evolution-data-ownership-k504` merged CE-03 / MAP-09
as general-form evidence for existing intermediary-held exchange state and
identity/time decoupling. Public Context/Problem/Solution are the primary
locators; `docs/catalogue-evidence/evolution-data-ownership-k504.md` in the
Grove repository
maps them to revision 3 and records unsupported fields. No semantic field,
route, alias, obligation or check changed; k501's admission and untested status
remain current. Text is summarised only; no primary wording, code or figure is
adapted, and unread book consequences and linked experience remain gaps.

**Historical revision record.** Substantive revision 2, by
`intermediary-dropped-order-and-delivery-k406`: material branch-scoped
requirement accounting for every published drop, explicit joint ordering and
delivery/failure checks, qualified obligation dischargers and recovery. Full
admission repeated; active, self-admitted and untested. No new route, question,
alias or relation, primary-source access or efficacy claim. The evidence
register maps revision 1 to revision 2. Consumers identify the exact text by
its enclosing VCS commit or export digest. **Historical revision-1 lineage:** An editorial change by `seed-merge-moves-k166` linked the now-admitted merge-units-that-change-together (DM C66) regroup alternative in Relations; no claim changed. An editorial change by `composition-intermediary-merge-k250` merged the catalogue-moves register's CM-62: one alias for an established name, the catalogues' own evidence and what each source preserves. No claim changed. An editorial change by `forces-step-coordination-k264` merged Parnas, Clements & Weiss's strand of the catalogue-forces register's CF-21 as evidence for the Forces and the Boundary effect, with no alias and no added form. No claim changed. An editorial change by `smells-intermediary-failure-modes-k333` merged the catalogue-smells register's CS-25 and CS-60 as evidence, with no alias, signal, precondition, contraindication, cost, failure mode, check, route or relation. What one source says of a call left between two components that an event connector also links is consistent with Application steps 4 and 6 and, on one stated reading, with the Contracts and the check of the first row of the obligations table, and no more; as a failure mode, with a predicate as its check, it is recorded as not adopted. Dependencies that a shared event bus hides are consistent with the fields that ask for a stated contract and an observable flow, and no more. Business logic that gathers in a central bus as a failure mode, the registering of services as a cost, what a bus buys as an exception and a detector's rule for a bus as a signal are recorded as not adopted. The row on what a bus gathers lists the fields that leave a direct dependency as it is, that decline the intermediary for another move and that count a cost, and names what the lists leave out. No claim changed. An editorial change by `coordination-flow-and-medium-k366` merged the catalogue-coordination register's CC-26 and CC-64, and one sentence of its CC-25, as evidence, with one alias for an established name that denotes the observer form's mechanism, implicit invocation, and no signal, precondition, contraindication, cost, obligation row, route or relation. A coordinator that removes direct references is consistent with the mechanism claim and the mediator form; a medium that decides the move's performance with the cost precondition; an order across posters with the first precondition; the trade between request-reply and message passing is evidence for the Forces; the business's decision on a change to asynchronous semantics is consistent with the authority precondition; and transient and persistent triggers with Application steps 2 and 3, the pending-work row and the asynchronous branch, and no more. A distributed medium's fairness and livelock as a contraindication, the medium's availability and a change of middleware as costs, a broker's protocol cost as a force and push in place of polling as a variant are recorded as not adopted. That editorial session left the published-order/delivery question to `intermediary-dropped-order-and-delivery-k406`; no claim changed then. Revision 2 above settles it materially.

**Agent premise.** Nystrom's warning and Fowler's "not explicit in any program
text" are premises about readers. An agent reads program text too, so a flow
that lives only in subscriptions and configuration may be as invisible to it
as to a human; an agent that can query a trace or a generated event view may
recover it more cheaply. Both directions are hypotheses for the trials. The
intermediary's CPU and latency are machine costs and do not change.

## Examples

**Invented positive case.** In the print-shop baseline stated in Selection,
the order service waits for typesetting despite owing only a durable confirmed
job and a proof or explicit failure through the job-status API within 24 hours.
The proposed queue's admission owner commits a job ID and payload to a durable
spool before confirming it; at capacity it rejects an unconfirmed request to
the caller instead of evicting a confirmed job. A relay retries by job ID.
Typesetting stores one proof/result per ID, so redelivery does not duplicate
the effect. The job-status owner records the proof, or explicit failure by the
24-hour deadline, including for expired or dead-letter work; queue acceptance
alone is not completion. The buffer and status owners retain those duties
while typesetting is absent or restarted. The proposed checks replay crash
before/after acceptance, overflow, expiry, retry exhaustion and restart, comparing
each confirmed job's status and deadline with the baseline. These are invented
mechanisms and proposed checks, not measured results. The requirement record
names the published contract and records no drop only if those checks qualify
it; otherwise the losing branch needs the contract owner's prior revision.
There is no owed per-job or cross-sender order in this example. An invoicing
consumer joins without an order-service edit, exercising the improvement check.

**Invented contrast.** An invented chess engine splits move generation and
position evaluation, and a designer proposes an observer so that the evaluator
is notified of each generated move. Every change to the search touches both
parts, and profiling puts the notification overhead on the hottest path. The
failing conditions are the both-sides and cost conditions: the parts stay
together, as the regroup relation says, and the direct call remains.
