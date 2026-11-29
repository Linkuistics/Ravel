---
id: take-concurrency-out-of-the-verified-scope
substantive-revision: 3
title: Take concurrency out of the verified scope (single thread, event loop, big lock)
kind: re-conception
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [event-based kernel, single-threaded verified core, big kernel lock, uniprocessor verification, sequential core]
conditional: [checkability, requirement, transition]
---

# Take concurrency out of the verified scope

Adapted from row D3 of the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md` in the Grove repository), which the
synthesis carries as row EK10.1. The cases below are invented. They are not
executions or results. Selection comes first: read the route, its preconditions
and the near miss before the application. The [guide](guide.md) owns the
vocabulary, questions and counter-move rules that this entry answers to.

The part of a system whose properties are to be checked is made to run one
entry at a time: a single thread that runs each event handler to completion, or
one lock held across a whole entry. Other executions, such as interrupts, other
cores or other clients, reach the checked state only by queuing an entry. Each
entry is then checked as a sequential function, without the interleavings of
other entries, and the check decomposes along function boundaries. The move does
not check the concurrent design more cheaply. It removes the concurrency from
the scope of the check and pays for that in the requirement: latency, multicore
scaling, or both.

The move removes an obligation now and defers a larger one. If concurrency is
needed later, the sequential check no longer describes the system, and the
survey's only estimate says the check that would replace it costs far more than
the one it replaced.

## Selection

**Entanglement.** An invented telephony gateway keeps a table of call sessions.
Handlers for call set-up, media change and hang-up run on several threads, and a
timer interrupt also touches the table. The property to be checked is that every
handler keeps the table well formed. Each handler's check has to assume that any
other handler, or the timer, may run between any two of its steps, and the
effort goes into invariants that survive that interference, not into what the
handler does. Nobody has finished a check, and the invariants change whenever a
handler does.

### Route: joint-verification

**Choose when:** A named property is to be checked for operations that run
concurrently over shared state, and the check's cost lies in the interleavings,
not in each operation's logic; the requirement can be met by running each entry
to completion, one at a time, inside the checked part, with everything else
queuing entries; the serialised entries are short enough for the latency bound;
and the concurrency the move removes, and the guarantees that go with it, are
named and authorised. Check [the preconditions](#conditions), especially the
run-to-completion condition and the latency condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move and its stated price are Klein et al.'s, Elphinstone & Heiser's
and Peters et al.'s via CR D3 and CR-A §5.1. Requiring the entry point to be the
only route to checked state, and requiring the price to be recorded as a
requirement change, are synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the named
property depends on interference between state owners. Before the move it does:
concurrent entries interfere over shared state, and the interference is what
the move takes out of the checked scope. Where nothing interferes already, for
example a component that is single-threaded by construction, there is no
concurrency to remove and the entry is outside the `yes` stream. The move is not
offered under `no`, because the source evidence is of removing interference that
was there.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. Nothing now under one owner is separated from it. The
units keep their ownership, and what changes is that one entry runs in the
checked part at a time. The current-unit regroup counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `joint-verification`: each operation's check has to allow other threads',
  cores' or interrupt handlers' steps between its own, and the effort or the
  failures are in the invariants that must survive them (CR-A §5.1: seL4's
  event-based kernel with "a single kernel stack, and a mostly atomic
  application programming interface", whose proof "decomposes along function
  boundaries", Klein et al. 2009).
- `joint-verification`: the operations are short, or can be made to run to
  completion, so that serialising them costs little on the workload that
  matters.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Every entry into the checked part runs to completion, or holds the lock over the whole entry, before another starts | Well-formedness | Show the entry structure: one queue and one thread, or one lock taken on entry and released on exit. An operation that yields in the middle, or waits on another entry, brings interleaving back at the point where it yields; that point needs its own argument. This is the entry's condition, not a source claim |
| Everything outside the checked part reaches checked state only through an entry | Well-formedness | List each other execution (interrupt handlers, other cores, device paths, other clients) and how it enters. A path that touches checked state directly makes the sequential check unsound. Where the environment is assumed to behave this way, state it as an [environment assumption](entry-state-environment-assumptions.md) |
| The serialised entries meet the latency and throughput the requirement states | Quality | Measure or bound the longest entry against the latency budget, and the arrival rate against one entry at a time. CR-A records that no latency cost of seL4's non-preemptible design was measured (CR-A silence 16), so the price has no reported figure; Peters et al. 2015 is a performance result only |
| The guarantees given up are named: multicore scaling, interrupt latency, and any property of the concurrent form | Preservation | Compare what consumers may rely on before and after. Elphinstone & Heiser (2013) report that a multicore variant "retains the existing uniprocessor proof with only small modifications", but "the formal guarantees no longer cover the entire kernel". A guarantee that stays claimed but leaves the check has been dropped without a record |
| The cost of adding concurrency later is faced now | Quality | Record the expected need for concurrency over the requirement's horizon. Peters et al. estimate that verifying fine-grained locking "will far exceed the cost already paid for verifying the singlecore version": an estimate, not a measurement. If concurrency is likely to be needed, compare [confining it to one layer](entry-confine-crash-safety-and-concurrency-to-one-layer.md) |
| The owner of the requirement accepts the dropped concurrency | Authority | The named owner decides, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** If the requirement needs the
concurrency the move removes, such as several cores' worth of throughput or a
latency bound shorter than the longest entry, the move is a change of
requirement, not a design choice: keep the concurrent design and check its
interleavings, which is the kind's unchanged baseline, or confine the
concurrency and its recovery to one layer under a sequentially checked rest
([confine crash safety and concurrency to one layer](entry-confine-crash-safety-and-concurrency-to-one-layer.md)).
If the concurrency is over state that one owner could serialise, and the
requirement needs concurrent work elsewhere, [give that state one
writer](entry-single-writer.md) and leave the rest concurrent. If the check is
expensive because one entry does unbounded work, and not because entries
interleave, bounding each call is the answer ([make each call
finite](entry-make-each-call-finite.md)).

**Near miss.** An invented index of documents is checked per operation, and the
check slows as the index grows, which looks like a check that does not scale. The
index already runs on one thread and each operation runs alone. The cost is in
one operation's walk over the whole index, so nothing interferes and there is no
concurrency to remove. It looks like the entanglement: an expensive check on
shared state. The distinguishing fact is the route's premise, which fails: the
property does not depend on interference. Treat it as unbounded work in one
call.

**Forces.** The check of each entry becomes a sequential one, and CR-A records
the proof as decomposing along function boundaries in the reported kernel. The
price is the requirement: an entry's latency becomes the wait of every other
entry, cores beyond the first are not used by the checked part, and the
guarantees do not follow the system if concurrency is added later. The evidence
is one project's design choice and its authors' later account (CR D3: R, then D,
"Moderate"), with a performance-only result beside it.

## Application

1. The designer names the property, the concurrent executions that interfere
   over the checked state, and the entry points through which each would reach
   it.
2. The designer fixes the serialisation: one thread running each entry to
   completion, or one lock over each whole entry, and states which executions
   queue.
3. Each entry's longest run and the arrival pattern are measured or bounded
   against the latency and throughput the requirement states.
4. The guarantees lost are listed and go through the requirement change record.
5. Each entry is checked as a sequential function, and the entry-point
   assumption is stated where the environment is trusted to obey it.
6. The record names the observation that would end the arrangement: a measured
   latency miss, or a requirement for concurrent execution inside the checked
   part.

**Transition (conditional field).** Where the concurrent implementation exists
and consumers depend on its interface, the serialised form keeps the interface
and changes only what may run at once. Queue or lock the entries first, and run
both forms' tests against the serialised one before any concurrency is
removed from the checks. The supported stopping states are the concurrent form
as it is, and the serialised form with the requirement record complete. Where a
latency bound, parallel progress or another property of the concurrent form
was published, the requirement record covers it whoever relies on it, and the
serialised form takes effect only after the record is authorised.

**Verification benefit (conditional field).** The property is the one named for
each operation, and the boundary is each entry, checked alone. The proxy for
joint extent is the interleaving a check must consider, which is one entry
against none. The claimed benefit is that a check needing arbitrary
interleavings becomes a sequential one; it rests on one project's account. The
composition obligations that remain are that every path into the checked state
is an entry, that entries run to completion, and that the environment obeys the
entry point (an assumption, not a proved fact). No count of removed interleavings
shows a saving.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the requirement, or
any published promise, needs concurrent execution inside the checked part:
parallel progress on several cores, a latency bound that a serialised longest
entry can miss, or another property of the concurrent form, such as an entry
not waiting for another. It is also mandatory on recovery where the serialisation
was published, as part of the interface, and the recovery removes the queue or
lock: that drops what the serialisation promised, such as one entry at a time
and run to completion, which is a published outcome of its own and not the
forward move's. Both are mandatory whether or not a known consumer relies on
the promise, since it was published whoever currently does. Where neither the
requirement nor any published promise stated the concurrency, and no published
serialisation is removed, record that finding and leave the rest empty. Keep
the record with the campaign's requirement record.

- **Current promise:** the concurrency, throughput and latency consumers rely
  on, and any property of the concurrent form, such as an entry not waiting for
  another; on recovery, each guarantee the published serialisation gives.
- **Proposed revision:** the serialised form's stated bounds, with each promise
  that the queue or lock removes named as dropped; on recovery, each
  serialisation guarantee that removing the queue or lock ends, named as
  dropped.
- **Classification:** for each, whether it is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), and the evidence. Any still-published promise needs its
  contract owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each consumer that needs parallel progress or a
  latency bound, and whether the serialised form meets it; on recovery, each
  consumer that relies on one entry at a time or on run to completion. An empty
  inventory authorises no drop: the promise was published whoever relied on it.
- **Authorising owner:** the party who owns the requirement and the recorded
  decision. The branch stays a proposal until that decision exists.
- **Alternatives that keep the promise:** keep the concurrent design and check
  its interleavings; confine the concurrency to one layer; give shared state one
  writer; or leave the design as it is.

## Result

**Contracts.** The checked part offers the same operations, each specified and
checked as a sequential function. Entries are serialised by a queue on one
thread or by a lock, and the serialisation is part of the interface. Executions
outside the checked part reach it only through an entry. Concurrency that the
requirement needs is either outside the checked part or recorded as dropped.

**Preserved obligations.** Preserve each operation's specified behaviour for
each entry, the interface consumers use, and every property that does not need
concurrent execution.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Each operation's functional property | Retained, now checked as a sequential function | The per-entry check |
| Interleavings of concurrent entries | Removed from the checked scope by serialising | The entry-structure argument: one queue and thread, or one lock over each whole entry |
| Every path into checked state is an entry | Introduced for the environment, as an assumption | The list of executions and their entries; the environment assumption |
| Latency and throughput the requirement states | Retained if the measured serialised bounds meet them; otherwise dropped, on the owner's recorded authorisation, with no preservation credit | The measured longest entry and arrival rate against the budget |
| Multicore scaling of the checked part | Dropped, on the owner's recorded authorisation, with no preservation credit | The requirement record |
| Any other promise of the concurrent form, such as an entry not waiting for another | Dropped, on the owner's recorded authorisation, with no preservation credit | The requirement record, one line for each such promise |
| On recovery, each guarantee of a published serialisation, such as one entry at a time and run to completion | Dropped by removing the queue or lock, on the owner's recorded authorisation, with no preservation credit, whoever has moved | The requirement record, one line for each such guarantee, dated no later than the removal |
| The check's validity if concurrency is added | Not carried: the guarantees shrink to the serialised part | Rerun the scope decision before any concurrency enters the checked part |

**Costs and failure modes.** Entries wait for each other, so worst-case latency
is the longest entry. Cores beyond one are idle for the checked part. A path
that touches checked state without an entry makes the sequential check false,
and nothing in the check finds it. If concurrency is needed later the check
does not carry over: the survey's estimate for fine-grained locking is that it
"will far exceed" what was paid, so an early choice can become an expensive one
to reverse. The latency price of the reported design was not measured.

## Check and recovery

Check **preservation** by running the operations' tests through the queue or
lock, by listing every execution that reaches checked state and confirming each
passes through an entry, and by confirming each dropped guarantee has its
record. These are proposed checks, not results.

Check **improvement** by comparing the check's effort per operation before and
after, and by measuring the longest entry and the wait under the arrival rate
the requirement states. Falsifiers include an entry that yields or waits on
another, a path into checked state that skips the entry point, a latency bound
that the longest entry misses, a published concurrency, latency or progress
promise dropped with no record because no known consumer relies on it, a
published serialisation removed on recovery with no record because no known
consumer relies on it, and an
invariant that the sequential check still
needs because an interleaving remained.

**Inverse/recovery.** Return to the concurrent form by removing the queue or
lock and checking the interleavings again. Where the serialisation was
published, as part of the interface, removing it drops what it promised, such
as one entry at a time and run to completion, on its own requirement record and
the owner's decision, whoever has moved. Recovery is a large piece of work
where the concurrent form was never checked, and the record should say so before
the choice is made.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The requirement needs concurrent execution in the checked part, or the check of the concurrent design is affordable |
| `alternative-to` | [Confine crash safety and concurrency to one layer](entry-confine-crash-safety-and-concurrency-to-one-layer.md) | Concurrency is needed, and one layer can hold it while the rest is checked sequentially |
| `alternative-to` | [Give shared state a single writer](entry-single-writer.md) | The interference is over state one owner could serialise, and the workload needs concurrent work elsewhere |
| `alternative-to` | [Make each call finite](entry-make-each-call-finite.md) | The check is costly because one call does unbounded work, and entries do not interfere |
| `composes-with` | [State the environment's assumptions](entry-state-environment-assumptions.md) | The rule that everything outside reaches checked state through an entry is an assumption about the environment |
| `inverse-of` | Add concurrency to the checked part (unlinked) | A requirement now needs parallel progress; the guarantees shrink to the serialised part until the interleavings are checked |

## Evidence

**Origin.** Adapted from CR's D3 design choice, carried as the synthesis's row
EK10.1 under joint verification scope. The routing predicate, the
entry-point and run-to-completion conditions, preconditions, near miss, cases
and field structure are our synthesis. They are not quotations or claims that
the cited authors endorsed this entry. No source code, diagram or long passage
is reproduced.

| Claim | Support and limits |
|---|---|
| seL4 uses an event-based kernel "with a single kernel stack, and a mostly atomic application programming interface", and "the proof … decomposes along function boundaries" | CR-A §5.1 reports Klein et al. 2009 (R, a first-hand account of one project). One survey only (CR-A); CR-B does not treat the row. CR grades the row "Moderate" |
| Hyperkernel, FSCQ, Vigor and Yggdrasil "made single-threaded or uniprocessor choices of the same kind" | CR-A §5.1 states this in one sentence with no detail. Not counted as corroboration: the survey gives none of these systems' reasons, costs or results |
| Verifying fine-grained locking "will far exceed the cost already paid for verifying the singlecore version" | CR-A §5.1 reports Peters et al. 2015 (X for performance; the verification cost is the authors' estimate, not a measurement) |
| A multicore variant "retains the existing uniprocessor proof with only small modifications", but "the formal guarantees no longer cover the entire kernel" | CR-A §5.1 reports Elphinstone & Heiser 2013 (R) |
| The latency cost of the non-preemptible, event-based design was not measured | CR-A's list of silences, item 16 |
| The move removes an obligation now, and the price returns "when concurrency is needed" | CR-A §5.1 and CR D3's R/M/D column, "R, then D" |
| Architectural-refactoring catalogues name the move and its inverse as a pair, motivated by throughput alone | Zimmermann's 2015 table pairs "Distribute Processing (Introduce Concurrency)" with "Consolidate Processing (Remove Concurency)", as names only ("Concurency" is the source's spelling). Bisig's tool knowledge base carries "Convert application from single- to multi-threading to improve scalability" (ar/23). Zimmermann's gloss motivates it by "poor throughput, blocking of input channels, and frequent timeouts". Via the catalogue-moves register, CM-75 (A). This supports the price named in the `inverse-of` row: the requirement that returns concurrency is throughput or latency. No mined source gives a verification rationale, so none supports the verification benefit, and the consolidating direction has no stated fields |
| The `yes` routing answer, the entry-point and run-to-completion conditions, the telephony and index cases | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/compositional-reasoning.md`, §10.3 row D3; the underlying
`docs/research/compositional-reasoning-a.md`, §5.1 (the removal of concurrency
and its price), the D3 row of its design-choice table and its list of silences.
Access here is survey-mediated, with no fresh read of Klein et al., Elphinstone
& Heiser or Peters et al. No primary text is quoted beyond the survey's short
quotations.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-75. Its
access was names only for Zimmermann's 2015 table and full for the tool's
knowledge base entry. The quotations are the register's, which it checked
against its saved source texts. The pair gave no alias here. Its sources
consolidate processing for throughput, not to narrow a check, so a reader
looking them up by name would reach an entry whose route they do not meet.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The reported kernel remains source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-verified-layering-k169`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Revision 2 by the maintenance session
`publication-scoping-incidental-label-c-k554`, its author and admitter, under
the commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`).
Author and admitter of revision 3: the integration session
`publication-scoping-incidental-label-c-k574`, integrating review
`publication-scoping-incidental-label-c-k573`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted**. Each revision's author and admitter are one
session, so admission supplies no independent support. Rationale: the full entry was read
against the entry form. The `yes` answer follows because the interference is
what the move removes; it is admitted as its own entry because it has a
contract (one entry at a time, entry point as the only route), its own
selection fields and its own failure case (the price returns when concurrency
is needed), which `make-each-call-finite` does not carry. The `requirement`
field is triggered because the move can drop a published concurrency or latency
promise. The index near miss tests the route's premise (interference), and the
audio-mixer contrast tests the latency condition (quality). The evidence
register holds the record.

**Revision record.** Substantive revision 3 follows revisions 1 and 2. Revision 1 was the first
admitted text. Consumers identify this text by its enclosing VCS commit or
export digest. An editorial change by `moves-over-split-k196` merged the
catalogue-moves register's CM-75 as evidence for the inverse's price. No claim
changed. Revision 2, by `publication-scoping-incidental-label-c-k554`, repairs
the requirement branch under the guide's Conditional fields rule. Its
Classification bullet now says any still-published promise needs its contract
owner's decision, even if labelled incidental, that only an evidenced
never-published incidental choice or an authorised revision lets the branch
proceed, and that an owed never-published outcome still needs its accounting
and its owner's approval for a drop. The field's trigger now covers any
published property of the concurrent form, such as an entry not waiting for
another, and is stated as holding whoever relies on it; the Transition no
longer makes the record depend on a consumer's reliance; the obligations gain a
row for those properties; the recovery treats a published serialisation as an
element whose removal needs its own record; and a falsifier names the unrecorded
drop. The route, the preconditions, the Verification benefit field and the
examples were read whole and left, and no quotation was added. Revision 1 had
no recorded application, so no exposure is carried.

Revision 3, by `publication-scoping-incidental-label-c-k574` integrating
review `publication-scoping-incidental-label-c-k573` (F2), gives the
recovery's published-serialisation drop a field to rest on. Revision 2's
recovery called withdrawing a published serialisation a drop on its own
record, yet the field triggered only on a requirement or published promise
that needs concurrent execution and left the rest empty, which a published
one-entry-at-a-time or run-to-completion promise does not meet. The field now
has a recovery branch, and its Current promise, Proposed revision and Affected
consumers lines, an obligation row and a falsifier agree. The route, the
preconditions, the Transition and the forward branch were read and left, and
no quotation was added. Revision 2 had no recorded application, so no exposure
is carried.

**Agent premise.** The price of removal does not change with who pays it
(CR D3's agent-premise column, from CR-A): a queue or lock costs the same
latency whoever designed it, and the estimate for later fine-grained locking
was a human-era estimate that no agent-era figure replaces. What agents may
change is the labour of a larger check. That is a hypothesis for the trials, and
it would weaken the case for removal against checking the concurrent design.

## Examples

**Invented positive case.** In the telephony gateway above, the timer interrupt
and the handlers are changed to queue events to one loop, which runs each
handler to completion. Every handler is short, and the longest is measured well
inside the set-up latency budget. The session table's handlers are then checked
one at a time as sequential functions, and the invariants no longer need to
survive another handler's step. The record lists what is dropped: use of more
than one core for the table, and the promise that a hang-up is never behind a
long set-up, which the requirement owner accepts. The assumption that nothing
else writes the table is stated for the environment.

**Invented contrast.** An invented audio mixer has a 2 ms latency bound, and one
of its verified handlers, rebuilding a filter bank, takes 9 ms. Serialising all
entries behind one loop would put a 9 ms wait in front of the mixer's
time-critical entries. Unlike the near miss, the design does have concurrency to
remove. The latency condition fails instead (quality), and the promise the
requirement states would be dropped, which the owner will not authorise. Keep
the concurrent design and check its interleavings, or confine the filter bank's
work to a layer that is checked separately.
