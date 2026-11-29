---
id: bound-the-violation-and-compensate
substantive-revision: 2
title: Bound the violation and compensate (bounded risk plus compensation)
kind: requirement
entanglements: [requirement-coupling]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [bounded risk plus compensation, cap the exposure then audit and compensate]
conditional: [requirement, transition]
---

# Bound the violation and compensate

Adapted from row C63 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries it as row EK8.6. The cases below are invented. They are not executions
or results. Selection comes first: read the route for your tag, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules that this entry answers
to.

This is a **requirement** move. An invariant that was promised to hold at all
times may now be broken, by at most a stated cap, while its parties cannot
reach one another. Each breach is found by a later audit and repaired by
compensation, which becomes specified behaviour. In Brewer's case, net
withdrawal during a partition is capped at k, and the bank audits and
compensates afterwards (Brewer 2012, via DM-A §3.2). Helland & Campbell
generalise this: rules enforced across loosely coupled replicas become
"necessarily a probabilistic rule", and "every business includes apologies"
(DM-A §3.2). The move earns no preservation credit for the breach it permits.
Its [requirement change](#requirement-change) field states what must be
decided first.

The evidence is one survey's corpus: two advocacy-level sources, with no
measurement and no reported failure case (DM-A row 55).

## Selection

**Entanglement.** An invented chain of cafeterias sells from prepaid meal
cards. The promise is that a card's balance never goes below zero. Each till
must therefore check the card's central balance before every sale. When a till
loses its link to the central store, it can either refuse every card sale or
break the promise.

### Route: requirement-coupling

**Choose when:** An invariant is promised across parties that fail
independently, and keeping it at all times forces each operation to reach
one authority, or to refuse. A breach of the invariant can be detected
afterwards and repaired by an acceptable compensation. The total breach can
be capped by limits each party enforces alone. The invariant's owner can
authorise the weaker promise "breached by at most the cap, then repaired".
Check [the preconditions](#conditions), especially the compensation, total
exposure and authority conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The cap, the audit and the compensation are DM C63 (Brewer 2012;
Helland & Campbell 2009, via DM-A §3.2 and row 55). The total-exposure
condition is our synthesis.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `requirement-coupling` question asks whether the
coupling arises from a promised atomic result across independently failing
parties. The move applies only when it does. The invariant can be kept at all
times only if every operation agrees with one authority, and a partition
separates the parties that must agree. The move answers the question's `yes`
side with an authorised weaker promise. Where the parties do not fail apart,
one owner can check each operation, and nothing here is needed.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates enforcement of the invariant. Before, one owner
of the authoritative state checked every operation against it. After, each
party enforces its own cap while it is cut off. An audit finds breaches once
the parties reconnect, and a compensation owner repairs them. That owner is
often a business process outside the software. A responsibility under one owner
is separated, so the current-unit regroup alternative is owed. Where the
parties can reach one owner within the availability bound, keep the state in
one consistency unit (see [Relations](#relations)). Where the baseline already
has one owner that refuses during a partition, the regroup is the baseline.

<a id="conditions"></a>
### Conditions and route scope

This entry has one route, and every condition applies to it.

**Signals:**

- `requirement-coupling`: operations at a site are refused, or block, only
  because the site cannot reach the owner of a shared total, such as a balance
  or a stock count.
- `requirement-coupling`: the business already repairs breaches of the rule by
  hand, with refunds, apologies or collections, while the software still
  treats the rule as absolute.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The invariant is classified as a proposed revision that its owner may authorise, not as a required user outcome or an external compatibility constraint | Preservation | Classify it first (DM C58), with the evidence. A legal or contractual limit is normally an external constraint. An unresolved classification leaves the move inapplicable |
| Every breach has a compensation that the invariant's owner accepts | Well-formedness | For each kind of breach, state the repair and who receives it, such as recovering an overdraft or crediting an oversold customer. A breach that no later action repairs has no compensation, and the move fails |
| The total breach is bounded | Well-formedness | State the bound as the per-party cap times the number of parties that can act while cut off, over the longest partition it covers. A cap per party does not bound the total if the number of such parties is unbounded |
| Each party can enforce its cap from its own records | Well-formedness | Each party counts its own net effect since it lost contact, and refuses beyond the cap without asking anyone |
| Every operation made while cut off is recorded durably, so that the audit can find every breach | Preservation | Name the record each party keeps and how the audit merges them. An operation missing from the audit is an unrepaired breach |
| Compensation has an owner with the capacity to repair the breaches the cap allows | Authority | Name the owner and the process, such as a collections or refund desk. Apology and compensation become business processes (Helland & Campbell 2009, via DM-A §3.2) |
| Promises derived from the invariant are identified | Preservation | List the guarantees built on it, such as a report of non-negative balances, or a downstream credit limit. Each is revised, restated or given its own owner |
| Refusal during a partition costs more than bounded, repaired breaches | Quality | Name how often parties are cut off and what a refusal costs. If they are rarely cut off, the baseline or [keeping the coordination](entry-keep-the-coordination.md) costs less |

**Contraindications and alternatives.** If the bound must never be crossed but
the quantity is fungible, [split it into shares](entry-split-a-numeric-bound-into-shares.md)
that each party spends locally. If the outcome is all-or-nothing across a
series of steps rather than a total, [run local transactions with
compensations](entry-run-local-transactions-with-compensations.md). The saga
keeps its outcome and undoes its own steps, while this move lets the invariant
break. If the parties can agree within the bounds, [keep the
coordination](entry-keep-the-coordination.md). If a race between two commands
hides a business rule, rather than a total being crossed, [turn the race into
a domain process](entry-turn-a-race-into-a-domain-process.md). If a breach
cannot be repaired, or its owner will not authorise it, leave the design as
it is.

**Near miss.** An invented pharmacy chain keeps a licensed limit on how much of
a controlled medicine each branch may dispense. Branches lose their link to
the central register, and a cap with a later audit looks like the move. The
parties fail independently, the quantity is a total, and a cap could be
enforced locally. But a dispense beyond the licence cannot be repaired by any
later action, because the breach is the harm. The distinguishing fact is the
compensation condition. Keep the limit, with local shares or refusal.

**Forces.** Parties keep operating while they are cut off, and the software
states the rule that the business already applies by hand. The costs are an
audit, a compensation process with its own owner, a promise that users can
see breached, and a cap that must be sized against the total exposure the
owner accepts (DM C63). Designers who give up coordination must list every
invariant they relax, and that is error-prone (Brewer 2012, via DM-A §1.3).

<a id="requirement-change"></a>
**Requirement change (conditional field).** Complete this record before
applying the move, and keep it with the campaign's requirement record, apart
from the decomposition work. That keeps the permitted breach from passing for
a simplification.

- **Current promise:** the invariant as published, such as "a balance is never
  negative", and any stronger behaviour that consumers observe.
- **Proposed revision:** while parties are cut off, the invariant may be
  breached by at most the cap per party, and every breach is repaired by the
  named compensation. State the anomaly that users can see, such as "a card
  may show a negative balance of up to the offline allowance until its next
  top-up".
- **Classification:** required user outcome, external compatibility
  constraint, incidental choice or proposed revision (DM C58), with the
  evidence. Any still-published promise needs its contract owner's decision,
  even if labelled incidental. Only an evidenced never-published incidental
  choice, or an authorised revision, lets the move proceed. An owed
  never-published outcome still needs its accounting and its owner's approval
  for a drop.
- **Affected consumers:** each party that relies on the invariant, including
  the promises derived from it and the people who receive compensation. An
  empty inventory, or all known parties inside the change, does not authorise
  dropping a published invariant.
- **Authorising owner:** the party who owns the invariant, and the recorded
  decision, with the cap and the total exposure it accepts. The move stays a
  proposal until that decision exists.
- **Alternatives that keep the promise:** split the bound into shares, keep
  the coordination, keep the state in one consistency unit and refuse while
  it cannot be reached, or leave the design as it is.

## Application

1. Name the invariant, the parties that must agree to keep it, and the
   partitions that cut them off.
2. Classify the invariant and complete the requirement change record,
   including the compensation for each kind of breach.
3. Choose the per-party cap. Compute the total exposure from the number of
   parties that can act while cut off, and have the owner accept it.
4. Give each party a local count of its net effect since it lost contact, and
   refuse operations beyond the cap.
5. Record every operation made while cut off. Run the audit on reconnection,
   and hand each breach to the compensation owner.
6. Revise or give an owner to each promise derived from the invariant.

**Transition (conditional field).** A cap of zero is the old promise, because
a party that is cut off then refuses. Deploy the local counts, the records and
the audit with the cap at zero. Each deployed step is a supported stopping
state that keeps the old promise. Raise the cap only once the owner's decision
is recorded and the compensation owner is ready. Consumers of derived promises
move before the cap rises. The temporary state is the audit's backlog, and the
compensation owner owns it until it is empty.

## Result

**Contracts.** While parties can reach the owner, the invariant holds as
before. While a party is cut off, it enforces its cap, and the invariant may
be breached within the total exposure. After reconnection, the audit finds
every breach, and the compensation owner repairs each one. The requirement
record names the breach permitted, who authorised it and the anomaly that
users may see.

**Preserved obligations.** The invariant is preserved whenever the parties are
connected. Every other rule on the operations is preserved, as is the record of
every operation.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep the invariant at all times | Dropped while parties are cut off, on the owner's recorded authorisation, with no preservation credit. Unchanged while they are connected | The requirement record and the owner's decision |
| Keep each party's breach within its cap | Introduced, at each party | A partition replayed with operations up to and beyond the cap |
| Keep the total breach within the accepted exposure | Introduced, held by the choice of cap and the bound on parties that can act while cut off | The exposure calculation against the owner's accepted figure |
| Record every operation made while cut off | Introduced, at each party | The audit's merge compared with each party's operations |
| Find every breach after reconnection | Introduced, at the audit | A replayed partition in which every breach is found |
| Repair each breach | Introduced, at the named compensation owner | Each found breach traced to its repair |
| Keep promises derived from the invariant true | Moved to a named owner, or revised in the same requirement record | The derived-promise list |

**Costs and failure modes.** The audit, the compensation process and users
who see a breached promise. The move fails when a breach cannot be repaired,
when the number of parties that can act while cut off is unbounded, when a
party loses its record of operations, and when the compensation owner cannot
keep up with the breaches that the cap allows.

## Check and recovery

Check **preservation** by replaying a partition with operations at every cut-off
party up to its cap and beyond it, then reconnecting. Any of these falsifies
preservation: a party's breach that exceeds its cap, a total that exceeds the
accepted exposure, a breach the audit misses, and a breach with no repair. With
the parties connected, the invariant must hold as before. These are proposed
checks, not results.

Check **improvement** by showing that a cut-off party serves operations within
its cap without reaching the owner. The permitted coordination boundary is the
audit after reconnection, and connected operation as before. The falsifier is
an operation within the cap, at a cut-off party, that waits for or is refused
by the owner.

**Inverse/recovery.** Set the cap to zero. Parties then refuse while cut off,
and the old promise holds for later operations. Breaches already made are
exposed effects: they still need their audit and compensation, and nothing
rolls them back.

## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | The parties can reach one owner within the availability bound, or may refuse while they cannot; its local transaction keeps the invariant at all times |
| `requires` | Classify the obligation before weakening it: the calling process's classification of the promise (DM C58; a process step, not an entry) | Every application; the classification, and for any still-published promise its owner's decision, decides whether the move may proceed |
| `alternative-to` | [Split a numeric bound into shares](entry-split-a-numeric-bound-into-shares.md) | The bound must never be crossed, and the quantity is fungible |
| `alternative-to` | [Run local transactions with compensations](entry-run-local-transactions-with-compensations.md) | An all-or-nothing outcome across steps must be kept, rather than a total bounded |
| `alternative-to` | [Keep the coordination: a real or faster distributed transaction](entry-keep-the-coordination.md) | The parties can agree within the bounds, or a breach is not acceptable |
| `alternative-to` | [Turn a technical race into a domain process](entry-turn-a-race-into-a-domain-process.md) | Two commands race over one item, and the business has a rule for the losing case |
| `alternative-to` | Baseline: leave as is | Parties are rarely cut off, or the owner does not authorise a breach |

## Evidence

**Origin.** Adapted from DM's C63 transformation, with the classification rule
of C58. The routing predicate, the total-exposure and record conditions, the
zero-cap transition, precondition typing, the near miss, the cases and the
field structure are our synthesis. They are not quotations or claims that the
cited authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| During a partition, net withdrawal is capped at k; audit and compensate afterwards; bounded risk, with compensation as specified behaviour | DM C63 and DM-A §3.2's requirement-change table: Brewer 2012 (A). One survey's corpus (A only) |
| Rules across loosely coupled replicas become probabilistic; apology and compensation become business processes | DM C63 and DM-A §3.2: Helland & Campbell 2009 (A/R). One survey's corpus (A only) |
| Designers who give up consistency must list every invariant, which is error-prone | Brewer 2012, via DM-A §1.3 |
| Compensation processes are the move's cost | DM C63's cost column; DM-A row 55 states no failure case |
| The total-exposure condition, the record condition and the zero-cap transition | New synthesis |
| The routing answer, near miss, boundary effect and requirement record | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.8 rows C58 and C63, and
`docs/research/decomposition-moves-a.md` row 55 (§7.8), §3.2's
requirement-change table (the ATM and business-rules cases) and §1.3's Brewer
quotation on listing invariants. Access is survey-mediated, not a fresh
primary-source read. Short quotations are the survey's quotations of its
sources.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported cases remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-accepted-anomalies-k158`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Author and admitter of revision 2: the maintenance
session `publication-scoping-incidental-label-a-k552`, acting under the
repository owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Independence: **self-admitted** — each revision's
author and admitter are one session, so admission supplies no independent
support.
Rationale: the full entry was read against the entry form.
`requirement-coupling` answers `yes`, because keeping the invariant at all
times needs agreement across parties that a partition separates. The
triggered `requirement` field and the declared `transition` field are
present. The pharmacy near miss tests the compensation condition. The
contrast tests the total-exposure condition, which is a different fact. The
evidence register holds the record.

**Revision record.** Substantive revision 2. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. Revision 2, by `publication-scoping-incidental-label-a-k552`, repairs the
Classification bullet under the guide's Conditional fields rule: a
still-published promise labelled incidental needs its contract owner's
decision, only an evidenced never-published incidental choice or an authorised
revision lets the move proceed, and an owed never-published outcome still needs
its accounting and approval for a drop. Changed with it as a material claim:
the Affected consumers bullet says an empty inventory authorises no drop, and
the `requires` relation row no longer says the classification alone decides
whether the move may proceed. The route, routing answer, signals, near miss,
contrast and source rows are unchanged, and no quotation was added. Revision 1
had no recorded application, so no exposure is carried.

**Agent premise.** The human-era premise is that compensation is staffed work,
so a business accepts breaches only where they are rare and cheap to repair.
An agent can write the local counts and the audit, and can replay partitions
cheaply. Whether a breach is repairable, what exposure the owner accepts and
who compensates are facts of the business, not things an agent supplies. Both
points are hypotheses for the trials.

## Examples

**Invented positive case.** In the invented cafeteria chain, six tills serve
cards. The owner accepts a negative balance of up to 10 per till while a till
is offline, so the most a card can be overdrawn is 60. Each till counts its own
offline sales per card and refuses beyond 10. On reconnection, the tills'
records merge. Any negative balance is recovered from the card's next top-up,
and the card's terms name that anomaly. Test it by taking two tills offline
and selling to one card at both, up to the cap and then beyond it.

**Invented contrast.** An invented transit operator lets every ticket reader
accept a stored-value card offline, with a fare cap per reader. Unlike the near
miss, an unpaid fare can be recovered later. The failing condition is the total
exposure: any of thousands of readers can be offline, and one card can be used
at many of them, so the per-reader cap bounds nothing in total. Bound the
number of offline readers a card may use, or keep the coordination.
