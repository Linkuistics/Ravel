---
id: turn-a-race-into-a-domain-process
substantive-revision: 2
title: Turn a technical race into a domain concept and a timed process
kind: requirement
entanglements: [step-coordination, requirement-coupling]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [introduce a domain concept for a race]
conditional: [requirement, transition]
---

# Turn a technical race into a domain concept and a timed process

Adapted from row C64 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries it as row EK8.7. The cases below are invented. They are not executions
or results. Selection comes first: read the route for your tag, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules that this entry answers
to.

This is a **requirement** move. Two commands race, and the promise says which
one must win. Asked what should happen when the other one wins, the business
turns out to have a rule for it. The move makes that rule a concept in the
domain model, with a timed process, so that neither command needs to win.
Dahan's case is cancellation racing shipment. Its new concept is the refund.
Acceptance becomes a timed process, and "cancellation is now a command that
has no reason to fail" (Dahan 2010, via DM-A §3.2). The cost the source names
is that the business must change its rules (DM C64). The move earns no
preservation credit for the promise it drops. Its
[requirement change](#requirement-change) field states what must be decided
first.

The evidence is one practitioner's worked case in one survey's corpus, with no
measurement and no reported failure case (DM-A row 56).

## Selection

**Entanglement.** An invented mail-order plant nursery promises that a
cancelled order is never shipped. Cancellation is handled by the order
service, and picking and dispatch by the warehouse. So every cancellation must
lock the order against the warehouse, or check the warehouse's state, before
it can succeed. When the warehouse is slow or unreachable, cancellations fail
or wait.

### Route: step-coordination

**Choose when:** Two commands at different owners race over one item, and the
external promise requires one of them to win. The business has, or will
adopt, a rule for the case where the other one wins, stated as a new domain
outcome with its own process. Under that rule each command succeeds whatever
the other has done. The promise's owner can authorise the change. Check [the
preconditions](#conditions), especially the domain-rule and remedy conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; the cancel-versus-ship case is DM C64 (Dahan 2010, via DM-A §3.2 and
row 56).

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering or agreement is required by the external promise. The move applies
only when it is, because it changes that promise. If the ordering is not
promised, the race is an implementation choice, and moves that keep the
promise apply instead.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: requirement-coupling

**Choose when:** A promised outcome of two commands, one winning over the
other, couples parties that fail independently. A domain rule for the losing
case lets each party act alone. The promise's owner can authorise the change.
Check [the preconditions](#conditions).

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; as for the other route.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `requirement-coupling` question asks whether the
coupling arises from a promised atomic result across independently failing
parties. The move applies when it does. The promise "cancellation wins" is an
atomic outcome between the order service and the warehouse, and those two
fail independently. The move answers the question's `yes` side with an
authorised change of promise. Where one owner holds both commands' state,
nothing couples independently failing parties.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the resolution of the race from the two
commands. Before, one lock or transaction over the item decided which command
won. After, each command's owner acts alone, and a new domain process, such as
a refund, owns the losing case. Where one unit held that decision, a
responsibility under one owner is separated, so the current-unit regroup
alternative is owed. The regroup puts the item's status under one owner, so
that the two commands serialise there (see [Relations](#relations)). Where no
unit held the decision, the race is already unowned, and the regroup is still
registered, conservatively.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes.

**Signals:**

- `step-coordination`: a command fails or waits only because another owner
  may be acting on the same item at the same moment, such as cancel against
  ship, or revoke against use.
- `requirement-coupling`: asked what should happen when the "losing" command
  wins, the business names an existing practice, such as a refund, a return
  or a credit note.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The promise that one command wins is classified as a proposed revision that its owner may authorise, not as a required user outcome or an external compatibility constraint | Preservation | Classify it first (DM C58), with the evidence. An unresolved classification leaves the move inapplicable |
| The business states a rule for the losing case, as a named domain outcome with its own process | Authority | Ask the owner of the promise what happens when the other command wins. The source's cost is that the business must change its rules (DM C64). Without the owner's rule, the move stays a question |
| The losing case has a remedy that the affected party accepts | Preservation | State what that party receives, such as a refund when the goods are returned. If the losing outcome is a harm that no later remedy repairs, the move fails |
| Each command can succeed whatever the other has done | Well-formedness | Show that each command records its effect without reading or locking the other owner's state, and that the new process handles every order of arrival |
| The new process has an owner, and handles its own failures | Well-formedness | Name the owner of the refund or return process, and what happens when its step fails, such as goods that are never returned |
| Any timed window fits the promised latency | Preservation | Where acceptance becomes a timed process, check that delaying the next step by the window keeps every published time bound |
| Promises derived from the old one are identified | Preservation | List the guarantees built on "the command wins", such as a report of cancelled orders. Each is revised, restated or given its own owner |
| The race costs enough to justify a change of rules | Quality | Name how often the commands race and what a failed or delayed command costs. If they rarely race, the baseline costs less |

**Contraindications and alternatives.** If one owner can hold the item's status
for both commands within the bounds, [put the state in one consistency
unit](entry-one-consistency-unit-per-invariant.md). The commands then
serialise there, and the promise stays. If the conflict is many operations
against a shared total, rather than two commands over one item, [bound the
violation and compensate](entry-bound-the-violation-and-compensate.md). If an
all-or-nothing outcome across several steps must be kept, [run local
transactions with compensations](entry-run-local-transactions-with-compensations.md).
If the losing case must never happen, [keep the
coordination](entry-keep-the-coordination.md). If the owner has no rule for
the losing case, or will not adopt one, leave the design as it is.

**Near miss.** An invented office building revokes a departing employee's
keycard, and the revocation races the door controller, which may admit the
card before the revocation arrives. It looks like the entanglement: two
commands at different owners race over one item, and the promise says one must
win. But admitting a revoked person is a security breach, and no later
process repairs it. The distinguishing fact is the remedy condition. Keep
the coordination, or make the doors fail closed.

**Forces.** Neither command waits for the other, and the software states a
rule the business may already apply by hand. The costs are a new concept and
process to own, a changed promise, and users who can now see the losing case,
such as a cancelled order that still arrives (DM C64). The source reports no
case in which the move failed.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Complete this record before
applying the move, and keep it with the campaign's requirement record, apart
from the decomposition work. That keeps the changed promise from passing for a
simplification.

- **Current promise:** which command wins, such as "a cancelled order is never
  shipped", and any stronger behaviour that consumers observe.
- **Proposed revision:** each command always succeeds, and the losing case
  becomes the named domain outcome, such as "a cancellation after dispatch
  becomes a return and refund". State the anomaly users can see, such as "a
  cancelled order may still arrive".
- **Classification:** required user outcome, external compatibility
  constraint, incidental choice or proposed revision (DM C58), with the
  evidence. Any still-published promise needs its contract owner's decision,
  even if labelled incidental. Only an evidenced never-published incidental
  choice, or an authorised revision, lets the move proceed. An owed
  never-published outcome still needs its accounting and its owner's approval
  for a drop.
- **Affected consumers:** each party that relies on the winning command,
  including the promises derived from it, and the party that receives the
  remedy. An empty inventory authorises no drop: the promise was published
  whoever relied on it.
- **Authorising owner:** the owner of the promise, and the recorded decision
  that adopts the new rule. The move stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** put the item's state in one
  consistency unit, keep the coordination, or leave the design as it is.

## Application

1. Name the two commands, their owners, the item they race over and the
   promise that says which one wins.
2. Classify the promise. Ask the owner what should happen when the other
   command wins, and complete the requirement change record.
3. Add the domain outcome for the losing case and its process, such as the
   refund, with its owner and its failure handling. Add a timed window where
   the rule uses one.
4. Change each command to record its effect without consulting the other
   owner. Route the losing case to the new process.
5. Remove the lock or check between the owners, once every order of arrival
   reaches either the old outcome or the new process.
6. Revise or give an owner to each promise derived from the old one.

**Transition (conditional field).** Orders placed under the old promise keep
it. For them, the check between the owners stays until they are closed. New
orders are placed under the published new rule. Both are supported stopping
states. The temporary owner is the old check, and it is retired when the last
old order closes. Each derived promise is revised, restated or given its owner
on the requirement record before the check is removed, whoever consumes it.

## Result

**Contracts.** Each command succeeds without consulting the other owner. When
the command that used to lose arrives first, the new domain process delivers
the named outcome. The requirement record names the dropped promise, who
authorised it and the anomaly users can see.

**Preserved obligations.** Each command's own effect is preserved, and so is
every promise that did not depend on one command winning.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Make the promised command win | Dropped, on the owner's recorded authorisation, with no preservation credit | The requirement record and the owner's decision |
| Decide which command wins, by a lock or check between the owners | Removed: no party owes it once old orders close | Inspection that neither command reads or locks the other owner's state |
| Deliver the domain outcome for the losing case | Introduced, at the named process owner | Every order of arrival replayed, reaching the old outcome or the new process |
| Handle the new process's failures | Introduced, at the same owner | A failed refund or unreturned item replayed |
| Keep promises derived from the old one true | Moved to a named owner, or revised in the same requirement record | The derived-promise list |

**Costs and failure modes.** A new concept and process with an owner, and a
visible losing case. The move fails where the losing outcome has no remedy,
where the business will not adopt the rule, and where the timed window breaks
a published time bound.

## Check and recovery

Check **preservation** by replaying the two commands in every order of arrival
and at every point in the item's life. Each run must end in either the old
outcome or the named domain outcome. A run that ends in neither falsifies
preservation, and so does a remedy that never completes. These are proposed
checks, not results.

Check **improvement** by showing that each command completes while the other
owner is slow or unreachable. The permitted coordination boundary is the new
process, which reads both owners' records later. The falsifier is a command
that waits for, reads or locks the other owner's state in order to succeed.

**Inverse/recovery.** Restoring the old promise is a new requirement change.
It reintroduces the check between the owners for later orders. Remedies
already delivered are exposed effects and are not rolled back.

## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | One owner can hold the item's status for both commands within the bounds; the commands serialise there and the promise stays |
| `requires` | Classify the obligation before weakening it: the calling process's classification of the promise (DM C58; a process step, not an entry) | Every application; the classification decides whether the move may proceed |
| `alternative-to` | [Bound the violation and compensate](entry-bound-the-violation-and-compensate.md) | Many operations cross a shared total, rather than two commands racing over one item |
| `alternative-to` | [Run local transactions with compensations](entry-run-local-transactions-with-compensations.md) | An all-or-nothing outcome across several steps must be kept |
| `alternative-to` | [Keep the coordination: a real or faster distributed transaction](entry-keep-the-coordination.md) | The losing case must never happen |
| `alternative-to` | Baseline: leave as is | The commands rarely race, or the owner has no rule for the losing case |

## Evidence

**Origin.** Adapted from DM's C64 transformation, with the classification rule
of C58. The routing predicates, the remedy, process-failure and window
conditions, precondition typing, the near miss, the cases and the field
structure are our synthesis. They are not quotations or claims that the cited
author endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| A technical race hides a business rule; a new concept (a refund) and a timed process let cancellation become a command with "no reason to fail" | DM C64 and DM-A §3.2's requirement-change table and row 56: Dahan 2010 (A, a practitioner's worked case). One survey's corpus (A only) |
| The business must change its rules | DM C64's cost column; DM-A row 56 states no failure case |
| Domain experts are sometimes more comfortable with delayed consistency than developers | DM-A §3.2: Vernon 2011, part II (A); cited as context for the authority condition, not for this mechanism |
| One owner that decides a race between two commands, so that the promise stays (the contraindication and the regroup relation that put the item's state in one consistency unit). **Recorded, not adopted:** a choice decided by a race as a near miss | **The deferred choice.** The workflow control-flow patterns, WCP-16 Deferred Choice (Russell et al., BPM-06-22; full; T for the patterns' models and A, by the record): "The decision is made by initiating the first activity in one of the branches i.e. there is no explicit choice but rather a race between different branches.", with the context condition that "once one of the possible alternative courses of action is chosen, any possible actions associated with other branches are immediately withdrawn." By the record the choice moves to the environment and the withdrawal to the engine. By our reading the engine is one owner that holds the case's state and lets one branch win, which is the shape of the contraindication and the regroup relation that put the item's status in one consistency unit, where the commands serialise and the promise stays. It is consistent with them, and no more: the source names no owners, no promise and no bound. **The proposed near miss.** The record proposes the construct as a near miss: a race that the domain accepts as the decision, where the promise needs one winner chosen by a rule. A near miss is a case that looks like the entanglement and fails one condition; the source gives a construct and no case, and the entry's near miss already tests the remedy condition. A second would be new selection text, which is material, so it is not adopted. **No route.** The record's Kinds line gives `implicit-composition`, which this entry does not route, and `step-coordination`, which it does; the record shows no promise and no domain rule, so neither is touched. Register §4.2 and §4.6 list nothing for CC-64. Via the catalogue-coordination register, CC-64; its triggers are disposed of in [insert an intermediary](entry-insert-an-intermediary.md). The evidence register's disposition for CC-64 has the accounting |
| The remedy, process-failure and window conditions, and the transition | New synthesis |
| The routing answers, near miss, boundary effect and requirement record | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.8 rows C58 and C64, and
`docs/research/decomposition-moves-a.md` row 56 (§7.8) and §3.2's
requirement-change table (the cancel-versus-ship case) with its note on
negotiation. Access is survey-mediated, not a fresh primary-source read. Short
quotations are the survey's quotations of its source.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-64 and its §1, §4.6 and §5.3. Access was full for the workflow
control-flow patterns report. The quotations are the register's, which it
checked against its saved source texts. The report is summarise-only, and
nothing here adapts its wording. Deferred Choice names a construct of a process
engine and gives no alias. The record states no preserved property.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported case remains source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-accepted-anomalies-k158`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Revision 2 by the maintenance session
`publication-scoping-incidental-label-c-k554`, its author and admitter, under
the commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision's author and admitter are one
session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form.
`step-coordination` answers `yes`, because the predicate requires the promise
to demand the winning order. `requirement-coupling` answers `yes`, because the
promised outcome couples independently failing owners. The triggered
`requirement` field and the declared `transition` field are present. The
keycard near miss tests the remedy condition. The contrast tests the
one-owner quality condition, which is a different fact. The evidence register
holds the record.

**Revision record.** Substantive revision 2 follows revision 1, the first
admitted text. Consumers identify this text by its enclosing VCS commit or
export digest. An editorial change by `coordination-flow-and-medium-k366` merged the
catalogue-coordination register's CC-64 as evidence, with no alias, signal,
precondition, contraindication, near miss, route or relation. The workflow
patterns' deferred choice, in which one engine lets the first branch win and
withdraws the others, is consistent with the contraindication and the regroup
relation for one consistency unit, and no more; as a near miss it is recorded
as not adopted. No claim changed. Revision 2, by
`publication-scoping-incidental-label-c-k554`, repairs the requirement record's
Classification line under the guide's Conditional fields rule: any
still-published promise needs its contract owner's decision, even if labelled
incidental, only an evidenced never-published incidental choice or an
authorised revision lets the move proceed, and an owed never-published outcome
still needs its accounting and its owner's approval for a drop. The Affected
consumers line says an empty inventory authorises no drop, and the
Transition's derived promises are settled on the record whoever consumes them,
not when their consumers move. The record's unconditional scope, the routes,
the preconditions, the obligations, the recovery and the examples were read
whole and left, and no quotation was added. Revision 1 had no recorded
application, so no exposure is carried.

**Agent premise.** The human-era premise is that the race is found late, as a
defect, by the developers, who then fix it technically. An agent can list the
orders of arrival between two commands cheaply and surface each race as a
question for the business. Asking the question is cheap, but what the business
does in the losing case is its own decision, which the agent cannot supply.
Both points are hypotheses for the trials.

## Examples

**Invented positive case.** In the invented plant nursery, the owner adopts
two rules. An order is held for two hours before the warehouse may pick it,
and a cancellation in that window simply cancels it. A cancellation after the
window always succeeds, and becomes a return request with a refund on
receipt. The order confirmation names the anomaly: "if your order has already
left us, it may still arrive; return it for a full refund". The cancellation
no longer consults the warehouse. Test every order of arrival between cancel,
the end of the window and dispatch.

**Invented contrast.** An invented print-on-demand shop keeps each order's
status and its release to the press in one database. Cancelling and releasing
both update the one order row. Unlike the near miss, a late cancellation could
be remedied by a refund. The failing condition is the quality condition: one
owner already serialises both commands in one local transaction, so the race
costs nothing. Leave it as it is.
