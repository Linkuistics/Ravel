---
id: choose-linearizable-objects
substantive-revision: 2
title: Choose linearizable concurrent objects
kind: re-conception
entanglements: [step-coordination, joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [linearizability, linearizable objects, choose linearizable concurrent objects]
conditional: [transition, checkability, requirement]
---

# Choose linearizable concurrent objects

Adapted from row D35 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository). The
synthesis carries it as row EK3.9. The cases below are invented; they are
neither executions nor results. Selection comes first: read the route for your
tag, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to.

Several concurrent parties call operations on shared objects, and today their
agreement on each object's state is kept by the callers: locks taken around
calls, retries, or an informal argument about which interleavings can occur.
The move gives each shared object a linearizable contract: each operation
appears to take effect atomically at one point between its call and its
return, in an order consistent with real time, so each object behaves as its
sequential specification. The object keeps its own agreement, and callers
reason about it as a sequential object.

Linearizability is local: a system of objects is linearizable if each object
is, so each object's correctness can be proved separately (Herlihy & Wing
1990, §3, via CR-B; CR D35). That is the whole claim. Linearizability composes
object-wise; it does not make a sequence of calls on different objects atomic
(CR §8.1). As CR-B's synthetic illustration puts it, independently
linearizable account objects do not by themselves make a debit followed by a
credit atomic. A multi-object invariant or transaction needs its own
argument, and discovering the intended global invariant may remain hard
(CR D35).

## Selection

**Entanglement.** An invented print-server scheduler has worker threads that
take jobs from a shared queue and update a shared job-status table. Each
worker locks the queue, then the table, in its own code; a new worker added
last month took the locks in the other order and deadlocked, and reviewing any
worker means reasoning about every other worker's locking.

### Route: step-coordination

**Choose when:** Concurrent parties must agree on the state of each shared
object, and the promise to them is that each object behaves as its sequential
specification under concurrency; the agreement concerns one object at a time,
not an outcome across objects; and each object can be given an implementation
whose operations are linearizable. Check [the preconditions](#conditions),
especially the single-object condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The locality of linearizability and the multi-object limit are CR D35
and CR §8.1 (Herlihy & Wing 1990, via CR-B).

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering or agreement is required by the external promise. The move applies
when it is: the parties are promised that each object's operations take
effect in one order consistent with real time, and the object's own
implementation keeps that order explicitly. Where the promise requires
agreement across several objects, this move does not supply it, and [keep the
coordination](entry-keep-the-coordination.md) applies to that outcome.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: joint-verification

**Choose when:** The named property is that concurrent use of the shared
objects is correct; checking it today means reasoning about every
interleaving of every party's operations across the objects; and the property
can be stated per object, as each object meeting its sequential
specification. Check [the preconditions](#conditions) and the [verification
benefit](#verification-benefit).

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence),
verification claim. Separate proofs of each object follow from the locality
theorem (CR D35).

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. It does: concurrent
parties interfere on each shared object. The move confines that interference
to each object's own proof, and the locality theorem composes the results.
Where the property spans objects, the interference between objects remains a
joint obligation the move does not absorb.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The shared objects and their callers already
exist; the move chooses each object's concurrency contract, gathering the
agreement that callers held into the object rather than separating a
responsibility. The current-unit regroup counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes.

**Signals:**

- `step-coordination`: callers take locks or retry around calls on a shared
  object, each in its own code, and a new caller can break the others.
- `joint-verification`: a correctness argument for concurrent code considers
  interleavings of operations on several shared objects at once, and a new
  object means redoing it.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The agreement callers need concerns one object at a time | Well-formedness | For each invariant, name the objects its state spans. A multi-object invariant or transaction "needs its own argument" (CR D35); keep that outcome coordinated |
| Each object has a sequential specification | Well-formedness | Write each object's operations as a sequential specification; the linearizable contract is stated against it. Discovering the intended invariant may remain hard (CR D35) |
| Each object can be implemented, or bought, with linearizable operations | Well-formedness | Name the implementation or library and its stated contract. An object whose operations cannot be made to appear atomic stays under callers' coordination |
| Callers do not rely on atomicity across calls | Preservation | Trace each caller's sequences of calls. A caller that locked two objects to act on both together relies on it; its outcome needs [keep the coordination](entry-keep-the-coordination.md) |
| The objects' added synchronisation fits the latency bounds | Quality | Estimate each object's contention and the cost of its synchronisation |
| Changing a published availability promise of a replicated object is authorised | Authority | Where a published contract promised that each replica answers while partitioned from the others, the owner decides, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** If the agreement spans several
objects, [keep the coordination](entry-keep-the-coordination.md) for that
outcome, or [put the spanning state in one consistency
unit](entry-one-consistency-unit-per-invariant.md) so one object holds it. If
the object's state can have one writer, [give each datum a single
writer](entry-single-writer.md). If the object's updates can be made to
commute, [make updates commute](entry-make-updates-commute.md) and drop the
per-object agreement. If each party can hold its own private state, [make
ownership exclusive](entry-make-ownership-exclusive.md).

**Near miss.** An invented bank ledger has two linearizable account objects,
and a designer proposes that linearizability makes transfers correct. It looks
like the entanglement: concurrent parties and shared objects whose agreement
is promised. But the promise is that a transfer's debit and credit happen
together, an outcome across two objects. The distinguishing fact is the
single-object condition: linearizability composes object-wise and does not
make the debit followed by the credit atomic (CR §8.1), so the transfer needs
its own argument or a coordinated commit.

**Forces.** Each object keeps its own agreement, callers reason about each
object sequentially, and each object's proof is separate (CR D35). The costs
are each object's synchronisation, and an obligation left outside every
object for any invariant spanning them. The support is one theorem from one
survey (CR-B), rated Moderate by the combined survey; the survey records no
practice report for the move.

## Application

1. Name the shared objects, their concurrent callers, and each invariant with
   the objects its state spans.
2. Write each object's sequential specification.
3. Choose, for each object, an implementation or library with a linearizable
   contract.
4. Replace callers' locks and retries around each object's calls, one object
   at a time; keep coordination for every multi-object invariant.
5. Record each object's contract, and each multi-object obligation with its
   discharger.

**Transition (conditional field).** Callers outside the change keep their
locks until they move; an object's new contract must hold alongside callers
that still lock around it, so remove the external lock only once every caller
uses the object's own operations. Where a replicated object's published
contract promised that a replica answers alone, that form stays offered until
the requirement record is complete, whether or not a known reader relies on it.

<a id="verification-benefit"></a>
**Verification benefit (conditional field).** The property is that each shared
object behaves as its sequential specification under concurrent calls. By the
locality theorem, the system of objects is linearizable if each object is, so
each object's proof is separate (Herlihy & Wing 1990, T, via CR D35). The
obligations left for composition are every invariant or transaction spanning
several objects, which needs its own argument, and the correctness of each
object's sequential specification against what callers need. No measurement
of the saving exists for this invented case.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory only on the availability
branch: a replicated object's published contract promised that each replica
answers while partitioned from the others, and a linearizable contract now
requires agreement before answering. Where no such promise was published,
record that finding instead and leave the rest empty. This branch is our
synthesis; the surveyed source does not discuss replication. Keep the record
with the campaign's requirement record, apart from the decomposition work, so
that the lost availability does not pass for a simplification.

- **Current promise:** the published availability of each replica.
- **Proposed revision:** operations that answer only when the object's
  agreement can be reached.
- **Classification:** whether the availability is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), with the evidence. Any still-published promise needs its
  contract owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each caller that relied on a replica answering
  alone, or the finding that none is known, which does not retract a published
  promise: it was published whoever relies on it now.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** a convergent replicated type where
  its merge is acceptable; or leave the design as it is.

## Result

**Contracts.** Each shared object's operations appear to take effect
atomically between call and return, in an order consistent with real time,
as its sequential specification. Invariants spanning objects are kept by a
separately named mechanism.

**Preserved obligations.** Preserve each caller's observed results and every
single-object invariant.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Agree on each object's state under concurrent calls | Moved from callers' locks and retries into each object's implementation | Concurrent calls replayed per object against its sequential specification |
| Prove concurrent correctness | Moved into one proof per object, composed by the locality theorem | Each object's proof or test |
| Keep invariants spanning objects | Not kept by the move; left to a separate argument or coordination | The invariant list, each multi-object entry with its discharger |
| Answer from a replica while partitioned | Dropped on the availability branch, on the owner's recorded authorisation, with no preservation credit, whether or not a known caller remains | The published contract and the requirement record; the consumer inventory scopes who is affected, not whether a record is owed |

**Costs and failure modes.** Each object's synchronisation; an obligation left
outside every object for spanning invariants. The move fails where callers
need atomicity across objects, and where an object's operations cannot be
made to appear atomic.

## Check and recovery

Check **preservation** by replaying concurrent call histories on each object
against its sequential specification, and each multi-object scenario against
its separate argument. These are proposed checks, not results.

Check **improvement** with one recorded change: add a caller of an existing
object. Does it need only the object's sequential specification, with no
review of other callers' locking? Falsifiers include a caller that still
locks two objects together, a multi-object invariant found broken with no
discharger, an object whose history has no sequential explanation, and a
published availability promise dropped with no requirement record because no
known caller relied on it.

**Inverse/recovery.** Restore callers' locks around the object's calls before
replacing its implementation.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `composes-with` | [Keep the coordination: a real or faster distributed transaction](entry-keep-the-coordination.md) | Each object keeps its own agreement, and the coordination keeps the outcomes spanning objects |
| `alternative-to` | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | A spanning invariant's state can move into one object, which then keeps it |
| `alternative-to` | [Give each datum a single writer](entry-single-writer.md) | One writer can carry the object's update rate |
| `alternative-to` | [Make updates commute](entry-make-updates-commute.md) | The object's updates can be restated to commute, so no per-object agreement is needed |
| `alternative-to` | Baseline: leave as is | Callers' locking is small, stable and rarely extended |

## Evidence

**Origin.** Adapted from the combined research's D35 design choice. The
routing predicates, preconditions, near miss, cases and field structure are
our synthesis. They are not quotations or claims that the cited authors
endorsed this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| The locality theorem supports separate proofs of each linearizable object | CR D35 and CR-B's design-choice table: Herlihy & Wing 1990, §3 (T). One survey's corpus (B only); the combined survey rates it Moderate |
| A multi-object invariant or transaction needs its own argument; linearizability does not make calls on different objects atomic | CR D35; CR §8.1, with CR-B's synthetic debit–credit illustration |
| Discovering the intended global invariant may remain hard | CR D35's agent-premise column, from CR-B |
| The routing answers, near miss, boundary effect and availability branch | New synthesis; the availability branch has no surveyed support |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/compositional-reasoning.md` §10.1 row D35 and §8.1's item on
invariants that span components; and `docs/research/compositional-reasoning-b.md`
its design-choice table row and the paragraph on system-level limits. Access
is survey-mediated, not a fresh primary-source read.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-transactional-coordination-k153`. Admitter: the same session, acting
under the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Author and admitter of revision 2: the maintenance
session `publication-scoping-incidental-label-a-k552`, acting under the
repository owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Independence: **self-admitted** — each revision's
author and admitter are one session, so admission supplies no independent
support.
Rationale: the full entry was read against the entry form;
`step-coordination` answers `yes` because each object's promised order is
kept explicitly by its implementation; `joint-verification` answers `yes`
because correctness depends on callers' interference, which the locality
theorem confines to each object; the ledger near miss tests the single-object
condition. The evidence register holds the record.

**Revision record.** Substantive revision 2. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. Revision 2, by `publication-scoping-incidental-label-a-k552`, repairs the
availability branch's Classification bullet under the guide's Conditional
fields rule: a still-published promise labelled incidental needs its contract
owner's decision, only an evidenced never-published incidental choice or an
authorised revision lets the branch proceed, and an owed never-published
outcome still needs its accounting and approval for a drop. Changed with it as
a material claim: Affected consumers says an empty inventory retracts no
published promise; the Transition keeps the published replica-answers-alone
form until the record is complete whether or not a known reader relies on it
(it had named the readers who relied); the obligation row and a new falsifier
agree. The routes, routing answers, preconditions, near miss, contrast and
relations are unchanged, and no quotation was added. Revision 1 had no
recorded application, so no exposure is carried.

**Agent premise.** The locality theorem is independent of who writes the code
(CR-B). An agent adding a caller to a linearizable object reads one sequential
specification instead of every other caller's locking, which could lower its
context. Discovering the intended global invariant may remain hard (CR D35),
and an agent may mistake per-object correctness for correctness across
objects, as in the near miss. Both are hypotheses for the trials.

## Examples

**Invented positive case.** In the invented print-server scheduler, the job
queue becomes a linearizable concurrent queue and the status table a
linearizable map, each from a library that states the contract. Workers stop
locking; each takes a job and records its status through the objects'
operations. The one rule spanning both, that a taken job has a status entry,
is kept by recording the status before the job is offered, and is written down
with that discharger.

**Invented contrast.** An invented metrics library keeps one shared request
counter that every thread increments on every request, and a dashboard reads
the total every few seconds. The agreement concerns one object, unlike the
ledger near miss. The failing condition is the synchronisation (quality)
condition: every thread contends on the one object on every request. Since
readers need only a total now and then, [make updates
commute](entry-make-updates-commute.md), with per-thread counts summed on
read.
