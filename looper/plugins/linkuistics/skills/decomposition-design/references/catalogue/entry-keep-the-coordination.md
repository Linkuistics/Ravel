---
id: keep-the-coordination
substantive-revision: 3
title: "Keep the coordination: a real or faster distributed transaction"
kind: re-conception
entanglements: [step-coordination, requirement-coupling]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [keep coordination, distributed transaction, real or faster distributed transactions]
conditional: [transition, requirement]
---

# Keep the coordination: a real or faster distributed transaction

Adapted from row C41 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries it as row EK3.10. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route for your tag,
its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to.

This is the counter-move to the coordination-avoidance entries (EK3.1–EK3.8):
the survey labels it a counter-move, and this catalogue classifies the
transformation as a re-conception of the commit protocol. Operations spanning
several owners must agree, and the design either avoids the agreement with
hand-built mechanisms, such as retries, repair jobs and tolerance of stale
data, or already coordinates and is being pressed to stop. The move keeps the
agreement explicit: the operations run as distributed transactions, so every
owner commits or none does and the invariants hold as in one database. The
survey records the builders' reason. Spanner's authors "believe it is better
to have application programmers deal with performance problems due to overuse
of transactions as bottlenecks arise, rather than always coding around the
lack of transactions", and F1's report that "developers spend a significant
fraction of their time building extremely complex and error-prone mechanisms
to cope with eventual consistency" (DM-A §2.2, citing Corbett et al. 2012 and
Shute et al. 2013).

The price is paid on every coordinated operation: commit latency (50–150 ms in
F1), and two-phase commit "blocks if the coordinator fails" (DM-A row 36,
citing Gray & Lamport 2006). The survey states no failure case for the move
itself. The evidence is two first-hand reports from one organisation's
systems and one theory paper, from one survey's corpus.

## Selection

**Entanglement.** An invented warehouse system keeps stock levels and order
records under separate owners. Placing an order must reserve stock and record
the order together. Today each owner commits alone, a nightly job repairs
orders without stock and stock reserved for no order, and every new feature
adds a case to the job.

### Route: step-coordination

**Choose when:** Operations spanning several owners must agree, and the
external promise requires that agreement; avoiding it has been tried or
considered and either fails a promise or costs more developer effort than the
coordination costs in latency; every owner can take part in one commit
protocol; and the coordinated operations' latency and the protocol's blocking
fit the promised bounds. Check [the preconditions](#conditions), especially
the promised-agreement condition and the latency condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move, its preserved ACID contract, its latency and blocking costs
and the developer-time reason are DM C41 (Spanner 2012; F1 2013; Gray &
Lamport 2006, via DM-A row 36 and §2.2).

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering or agreement is required by the external promise. The move applies
when it is: the agreement cannot be designed away without breaking a promise,
so an explicit protocol keeps it. Where the sequence is incidental, the `no`
stream's avoidance entries remove it, and this entry is their alternative
when their mechanisms cost more than the coordination.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: requirement-coupling

**Choose when:** A promised result is atomic across parties that fail
independently, so the promise itself couples them; the promise is classified
as a required outcome or an external constraint, not an incidental choice;
and the parties can commit through one protocol within the promised bounds.
Check [the preconditions](#conditions), especially the classification
condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; as for the other route.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `requirement-coupling` question asks whether the
coupling arises from a promised atomic result across independently failing
parties. The move applies when it does and the promise stays: a coordinated
commit delivers the atomic result across the failure boundaries. Where the
promise can be revised, [weaken an over-specified
promise](entry-weaken-an-over-specified-promise.md) is the alternative.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The owners and their responsibilities stay as they
are; the move chooses the protocol through which they commit together.
Nothing is separated from its current owner, so the current-unit regroup
counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes.

**Signals:**

- `step-coordination`: a repair job, retry loop or manual process exists to
  fix states in which one owner committed and another did not.
- `step-coordination`: a proposal to remove coordination from operations whose
  consumers are promised that the operations agree.
- `requirement-coupling`: a promise names one outcome across parties that fail
  independently, such as "an order exists only with its stock reserved".

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The external promise requires the agreement | Well-formedness | Name the promise and a failing scenario in which the owners disagree. An incidental agreement belongs to the `no` stream's avoidance entries |
| The promise is a required outcome or an external constraint, not an incidental choice | Well-formedness | Classify it (DM C58) with the evidence. An incidental promise can be weakened instead |
| Every owner can take part in one commit protocol | Well-formedness | Name the protocol each owner's store supports. An owner outside any shared protocol needs a [saga with compensations](entry-run-local-transactions-with-compensations.md) or a changed owner first |
| The coordinated operations' commit latency fits the promised bounds | Quality | Measure or estimate the commit latency on the operations' path; F1 reports 50–150 ms (DM C41) |
| A blocked commit, when the coordinator fails, is acceptable to the promise | Quality | Name what waits and for how long if the coordinator fails; two-phase commit blocks (DM C41) |
| The avoidance mechanisms cost more than the coordination | Quality | Compare the developer effort on repair, retries and stale data with the latency cost. The survey's disagreement is this trade (DM-A §11) |
| Observable behaviour is preserved where both owners committed before | Preservation | Replay operation sequences with failures between the owners' commits, before and after |
| Changing a published availability or latency bound, retiring a published old operation, or withdrawing the published all-or-none result is authorised | Authority | Where a published contract promised the operations stay available when an owner or the coordinator fails, or a latency the commit exceeds, or offers the old operations, or the coordinated operation's all-or-none result, the owner decides, and the [requirement change record](#requirement-change) is completed first on that branch |

**Contraindications and alternatives.** If the invariants can be written and
most operation–invariant pairs are confluent, [coordinate only the
non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) and keep
this move for the rest. If the promise is incidental, [weaken an
over-specified promise](entry-weaken-an-over-specified-promise.md). If the
state can move under one owner, [put each invariant's state in one
consistency unit](entry-one-consistency-unit-per-invariant.md) and use its local
transaction. If an owner cannot join a commit protocol, or the steps are long
enough that holding them open is unacceptable, [run local transactions with
compensations](entry-run-local-transactions-with-compensations.md), accepting
their lost isolation. If the latency or the blocking breaks a promise that
cannot be revised, the move fails; the survey's other side is "avoid
distributed transactions" (DM-A §11, citing Helland 2007 and Richardson).

**Near miss.** An invented analytics service counts page views in several
regions, and a designer proposes a distributed transaction for each view so
every region's total always agrees. It looks like the entanglement: several
owners and a number they share. But nobody is promised agreement on each
view; the dashboards promise a total within a minute. The distinguishing fact
is the promised-agreement condition: the agreement is incidental, so [make
updates commute](entry-make-updates-commute.md) applies and the commit latency
buys nothing.

**Forces.** One commit protocol keeps every owner's invariants as one database
would, and developers stop writing mechanisms to cope with disagreement
(DM C41; F1's report). The costs are commit latency on every coordinated
operation and blocking when the coordinator fails (DM C41). The sources
disagree on which cost dominates; F1 reports the developer-time side (DM-A
§11). The survey states no failure case for the move.

## Application

1. Name the operations, the owners each spans, the promise that requires the
   agreement and its classification.
2. Confirm each owner can take part in one commit protocol, and measure or
   estimate the coordinated operations' latency.
3. Name what happens when the coordinator fails, and confirm the promise
   accepts it.
4. Run the operations as distributed transactions, one operation at a time,
   and replay failures between owners.
5. Remove each repair job, retry loop and stale-data workaround the
   transaction makes unnecessary.
6. Record the protocol, the coordinated operations, their latency and the
   blocking behaviour.

**Transition (conditional field).** Where owners already hold disagreeing
state, reconcile it once, with the existing repair job, before the first
coordinated operation. Callers outside the change keep the old operations;
the end condition says when the owner may retire those published operations,
never whether a record is owed, and every known caller having moved supplies
no authority (on the availability and retirement branches the requirement record
is completed first). Keep the repair job running until no uncoordinated path writes the
state.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on each branch that
stops delivering a published outcome, whoever currently uses it:

- the **availability branch**: a published contract promised that the
  operations complete when an owner or the coordinator is unavailable, or
  within a latency the coordinated commit exceeds, and the move now blocks or
  slows them;
- the **retirement branch**: the move stops offering a published old
  operation, the separate commits, once the coordinated one replaces it;
- the **recovery branch**: the inverse or an abandoned move stops offering the
  coordinated operation's all-or-none result, or the operation itself, which
  the forward move published. A repair job does not deliver that result.

Where none of these applies, because no availability or latency promise was
published, the old operations stay offered, and the coordinated operation's
result was never published, record that finding instead and leave the rest
empty. Keep the record with the campaign's requirement record, apart from the
decomposition work, so that the lost availability, form or result does not
pass for a simplification.

- **Current promise:** the published availability or latency bound; the
  published old operation; or the coordinated operation's published all-or-none
  result.
- **Proposed revision:** operations that wait for every owner and for the
  coordinator, with the measured commit latency; the old operation
  retired in favour of the coordinated one; or the coordinated operation
  returned to separate commits with its result withdrawn.
- **Classification:** whether the bound is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), with the evidence. Any still-published promise needs its
  contract owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each consumer that relied on the bound, the old
  operation or the all-or-none result. An empty inventory, or all known
  consumers inside the change, does not authorise dropping a published bound,
  operation or result.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** an avoidance entry from the `no`
  stream for the operations whose pairs are confluent; keep the old operations
  offered beside the coordinated one; keep the coordinated operation, and
  its protocol, for its published result; or leave the design as it is.

## Result

**Contracts.** Each coordinated operation commits at every owner or at none.
Invariants spanning the owners hold after every committed operation. Each
coordinated operation pays the commit latency and waits while the coordinator
is unavailable.

**Preserved obligations.** Preserve every invariant spanning the owners and
each consumer's view of committed operations.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep the owners in agreement | Moved from repair jobs, retries and stale-data handling to the commit protocol | Failures between owners replayed; no half-committed state |
| Cope with eventual consistency in application code | Removed on the coordinated operations | No repair case remains for them |
| Bound each operation's latency | Kept only where the commit fits; otherwise dropped on the availability branch, on the owner's recorded authorisation, with no preservation credit | Measured latency against the published bound |
| Stay available when the coordinator fails | Dropped on the availability branch, whether or not a known consumer relied on it; kept nowhere else by this move | The published contract and the requirement record; the consumer inventory scopes who is affected, not whether a record is owed |
| Offer the old operations | Kept while offered; dropped on the retirement branch, on the owner's recorded authorisation, once the coordinated operation replaces them, whoever has moved | The published contract and the requirement record |
| Deliver the coordinated operation's all-or-none result | Kept while the protocol stays; dropped on the recovery branch, on the owner's recorded authorisation, whenever the inverse withdraws a published result, with no credit from the restored repair job | The published contract and the requirement record |
| Run the commit protocol | Moved to the owners' stores and the coordinator | Protocol failures replayed |

**Costs and failure modes.** Commit latency on every coordinated operation;
blocking while the coordinator is down; a protocol every owner must support.
The move fails where an owner cannot join the protocol, and where the latency
or the blocking breaks a promise that cannot be revised.

## Check and recovery

Check **preservation** by replaying operation sequences with failures injected
between the owners' commits and at the coordinator, before and after. These
are proposed checks, not results.

Check **improvement** with one recorded change: add a new operation spanning
the same owners. Does it need only a transaction, with no new repair case?
Falsifiers include a repair job that still finds disagreements, a latency
bound missed under load, an operation left outside the protocol, and a
published availability or latency bound dropped with no requirement record
because no known consumer relied on it, a published old operation retired once
every known caller has moved, and a published all-or-none result withdrawn by
the inverse with only the repair job restored.

**Inverse/recovery.** Return the operations to separate commits and restore
the repair job before removing the protocol. Where the coordinated operation's
all-or-none result or form was published, the recovery branch's requirement
record is completed first: the repair job narrows the disagreement after the
fact, and does not keep that result.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) | The invariants can be written and most pairs are confluent; coordinate the rest |
| `alternative-to` | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | The spanning state can move under one owner, so a local transaction keeps it |
| `alternative-to` | [Run local transactions with compensations](entry-run-local-transactions-with-compensations.md) | An owner cannot join a commit protocol, or the steps cannot be held open, and lost isolation is acceptable |
| `alternative-to` | [Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md) | The promise that requires the agreement is incidental and its owner can revise it |
| `alternative-to` | Baseline: leave as is | The avoidance mechanisms are stable and cheap, or the coordination already exists and meets its bounds |

## Evidence

**Origin.** Adapted from the combined research's C41 transformation. The
routing predicates, preconditions, near miss, cases and field structure are
our synthesis. They are not quotations or claims that the cited authors
endorsed this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Keep real distributed transactions; ACID preserved; developers otherwise spend much time coping with eventual consistency | DM C41; DM-A row 36 and §2.2: Corbett et al. 2012, Spanner (R); Shute et al. 2013, F1 (R). Two first-hand reports from one organisation; one survey's corpus (A only) |
| Commit latency of 50–150 ms in F1; two-phase commit blocks if the coordinator fails | DM C41's cost column; DM-A row 36, citing F1 and Gray & Lamport 2006 (T). The survey does not describe the faster protocols it names |
| The disagreement: avoid distributed transactions, or keep them | DM-A §11 disagreement table: Helland 2007 and Richardson against Spanner, F1 and Eldeeb & Bernstein 2016 (abstract only). Richardson's side now rests on the primary as well: two-phase commit "is not an option" (his writing on sagas; full; A; via the catalogue-coordination register, §4.8). Helland's side stays DM-A's here, because the register's CC-18 record and §4.8 quote no sentence of his for it. Vernon concedes the coordination where it is imposed, and states its price (the row below) |
| Running the protocol, every owner in one protocol, and what waits (the protocol row of the obligations table, the third precondition, the Contracts and the availability branch); the price, and the case where the coordination is imposed | **The protocol's obligations.** Joshi's Two-Phase Commit: "It is crucial for each participant to ensure the durability of their decisions using pattern like Write-Ahead Log. This means that even if a node crashes and subsequently restarts, it should be capable of completing the protocol without any issues." (chapter 21, read in summary; the record does not say which summary; A). The register proposes it as an obligation row moved to every participant. The row that moves running the commit protocol to the owners' stores and the coordinator already disposes of it, so the sentence is evidence for that row. Richardson's "It also requires all of the participants to use a technology that supports two-phase commit." states the third precondition. His "A transaction cannot commit unless all of the participants are available." is consistent with the Contracts, which commit at every owner or at none, and with the availability branch, which names an unavailable owner as well as the coordinator, and no more: it names no wait, and the Costs and the coordinator row name the coordinator's blocking (his articles and QCon SF 2022 talk transcript, which the record does not tell apart; full; A). **The price.** Vernon: "your system will probably never scale as it could if you were able to avoid two-phase commits and the immediate consistency that goes along with them." (Part II; full; A) is consistent with the Forces' costs, and no more: it gives no figure, and scale is a driver with no vocabulary key (register CC-U1). Richards: "If I need really strong control over my workflows and can't afford eventual consistency, but rather have to have atomic transactions within my distributed architecture, that necessarily has to be tightly coupled." (a talk; A) is consistent with the `requirement-coupling` route, a promise that itself couples the parties, and no more. **Not adopted:** Vernon's imposed case, "Even if you must use a global transaction, you don't necessarily have to modify multiple aggregate instances at once in your local bounded context.", as a transition note. It is the rule of one unit per transaction, which the evidence register's CC-01 row records as stated by no entry and not adopted, and it would add a step. Via the catalogue-coordination register, CC-18 |
| The promise is classified as a required outcome or an external constraint, and not as an incidental choice (the second precondition): advice to examine a transactional requirement. **Recorded:** a catalogue that lists what this move gives as an anti-pattern | The authors of *The Hard Parts*, in an interview, advise against taking constraints about transactions from business people where they make no domain sense (the catalogue-smells register's quotation of an interview; A). That is consistent with the second precondition, which asks that the promise be classified before the coordination is kept, and no more: it does not say how a constraint is to be judged. The register maps the advice to [weakening an over-specified promise](entry-weaken-an-over-specified-promise.md). It shows no clause of that entry's routes, and is as consistent with that entry's classification precondition and second signal, and with the true-invariant precondition of [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md). It is cited once, here, in the one of those entries that the register's heading names; a visible trade-off. The entry sends an agreement that the promise does not require elsewhere in these fields: the two routing rationales; the cells of the first two preconditions; the second contraindication; the near miss; and the relation to weakening the promise. Left off: the cell of the third precondition, the other contraindications and their relations, which turn on confluent pairs, on state that can move under one owner, on an owner that cannot join a protocol and on a latency that breaks a promise; and the baseline relation, which reads the cost of the mechanisms. The second precondition is the nearest. **An anti-pattern.** The service-based anti-pattern repository lists transactions that cross service boundaries as an anti-pattern, and prescribes replacing them; the register quotes no condition for the listing (a literature review; A). By our reading that structure is what this move gives. On that reading the listing is on the other side of the disagreement that the last contraindication, the Forces and the row above already record, and it disagrees with the entry for a transaction whose route holds. The repository's sentence is cited, for a signal, in [running local transactions with compensations](entry-run-local-transactions-with-compensations.md), and is credited to no field here. The record has no instance from the repository, and the routes and the preconditions are unchanged. No signal, alias, contraindication or route is added. The evidence register's disposition for CS-22 has the quotations. Via the catalogue-smells register, CS-22 (A) |
| The move is a counter-move to EK3.1–EK3.8 | DM C41's kind label and the synthesis's EK3.10 row; classified here as re-conception |
| The routing answers, near miss, classification condition and availability branch | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.5 row C41; and
`docs/research/decomposition-moves-a.md` row 36, §2.2's counter-move item and
the §11 disagreement row on distributed transactions. Access is
survey-mediated, not a fresh primary-source read. Short quotations are the
survey's quotations of its sources.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-22,
with the register's §1, §3.8 and §5.3. Its access was open for the
service-based anti-pattern repository's entry files, whose paper was not
read. The register quotes an interview with the authors of *The Hard
Parts*; its access to that book was chapter 7, two podcasts with the authors
and the publisher's preview. Both are paraphrased here and neither is quoted
or adapted; the quotations are in the evidence register's disposition for
CS-22. Transactional Integration names a situation, not this entry's
mechanism, so it gives no alias. The record gives `step-coordination` and
`requirement-coupling`, this entry's routes, as secondary kinds, and no
route is added. The record states no preserved property.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-18, with the register's §1, §4.8 and §5.3. That register read Richardson's
pages, posts and talk transcript and Vernon's essays in full, Joshi's catalogue
in summary only (the site's pattern summaries, the publisher's sample and three
podcast transcripts), and *The Hard Parts* through its contents and the
authors' slides and talks. All four are summarise-only, and Vernon's essays
allow no derivatives; each is summarised in our own words with short
attributed quotations, which are the register's checked quotations.
Two-phase commit and global transaction give no new alias: each names one
protocol or one imposed form, not the move, and distributed transaction is an
alias already. §4.6 lists no guarantee dropped for this record. The proposal
not adopted, and the reason, are in the evidence register's disposition for
CC-18.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-transactional-coordination-k153`. Admitter: the same session, acting
under the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Author and admitter of revision 2: the maintenance
session `publication-scoping-incidental-label-b-k553`, acting under the
repository owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Author and admitter of revision 3: the integration session `publication-scoping-incidental-label-b-integrate-k572`, integrating review `publication-scoping-incidental-label-b-review-k571`, acting under the same commission. Independence: **self-admitted** — each revision's
author and admitter are one session, so admission supplies no independent
support.
Rationale: the full entry was read against the entry form;
`step-coordination` answers `yes` because the promise requires the agreement
and the protocol keeps it explicitly; `requirement-coupling` answers `yes`
because a coordinated commit delivers a promised atomic result across
independently failing parties; the page-view near miss tests the
promised-agreement condition. The evidence register holds the record.

**Revision record.** Substantive revision 3. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. An editorial change by `seed-accepted-anomalies-k158` linked the now-admitted
bound-the-violation-and-compensate entry (DM C63) in the invented contrast;
no claim changed.
An editorial change by `smells-invariants-k329` merged the catalogue-smells
register's CS-22 as evidence, with no alias, signal, contraindication or
route. Advice to examine a transactional requirement is consistent with the
second precondition, and no more. A catalogue that lists a transaction
across services as an anti-pattern is recorded as listing what this move
gives, on the other side of the disagreement that the entry already records,
and credited to no field. No claim changed.
An editorial change by `coordination-sagas-and-keep-k365` merged the
catalogue-coordination register's CC-18 as evidence, with no alias,
precondition, obligation row or route. Joshi's participant durability is
evidence for the protocol row, Richardson's technology sentence for the third
precondition, and his availability sentence is consistent with the Contracts
and the availability branch, and no more; his side of the disagreement now
rests on the primary as well. Vernon's imposed global transaction is recorded
as not adopted. No claim changed.
Revision 2, by `publication-scoping-incidental-label-b-k553`, repairs the
availability branch's Classification bullet under the guide's Conditional
fields rule: a still-published promise labelled incidental needs its contract
owner's decision, only an evidenced never-published incidental choice or an
authorised revision lets the branch proceed, and an owed never-published
outcome still needs its accounting and approval for a drop. Changed with it as
a material claim: Affected consumers says an empty inventory retracts no
published bound; the Transition's end condition for the old operations says
when the owner may retire them, not that moving every known caller does; the
availability obligation row and a new falsifier agree. The routes, routing
answers, preconditions, near miss, contrast and relations are unchanged, and
no quotation was added. Revision 1 had no recorded application, so no
exposure is carried.

Revision 3, by `publication-scoping-incidental-label-b-integrate-k572`
integrating review `publication-scoping-incidental-label-b-review-k571` (F2),
extends the requirement field beyond the availability branch to a retirement
branch (the Transition's owner-decided retirement of a published old operation)
and a recovery branch (the inverse withdrawing the coordinated operation's
published all-or-none result, which restoring the repair job does not deliver).
The Authority row, the Transition, Current promise, Proposed revision, Affected
consumers, the alternatives, two obligation rows, a falsifier and the recovery
paragraph agree. The routes, routing answers, signals, near miss, contrast and
relations are unchanged, and no quotation was added. No earlier revision had a
recorded application, so no exposure is carried.

**Agent premise.** F1's reason is developer time spent on mechanisms that cope
with eventual consistency, a human-effort premise. If an agent writes and
tests those mechanisms cheaply, the balance could move towards avoidance; if
the mechanisms' defects are hard to find by testing, as the survey's
application studies suggest for invariants kept in application code (DM-A
§1.3), it could move the other way. Commit latency and blocking are machine
costs and do not change. Both directions are hypotheses for the trials.

## Examples

**Invented positive case.** In the invented warehouse system, placing an order
runs as one distributed transaction across the stock and order stores. The
order commits only with its stock reserved, and the nightly repair job loses
its order cases. Placing an order now takes a measured extra 80 ms, which the
checkout's published bound allows.

**Invented contrast.** An invented ticket-scanning system checks tickets at
stadium gates against a central store, and must admit fans when the network
to the store fails. A distributed transaction would keep each ticket used
once, and the promise does require that, unlike the near miss. The failing
condition is the blocking condition: the gates are promised to keep working
when the coordinator is unreachable. The owner revises one of the two
promises, for example accepting a bounded risk of reuse repaired later
([bound the violation and compensate](entry-bound-the-violation-and-compensate.md),
a requirement move),
or the design stays as it is.
