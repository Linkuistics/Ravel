---
id: use-a-convergent-replicated-data-type
substantive-revision: 4
title: Use a convergent replicated data type (CRDT)
kind: re-conception
entanglements: [step-coordination, joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [CRDT, conflict-free replicated data type, convergent replicated data types, strong eventual consistency]
conditional: [transition, checkability, requirement]
---

# Use a convergent replicated data type

Adapted from row C37 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository) and row D17 of
the combined compositional-reasoning survey (CR:
`docs/research/compositional-reasoning.md`). The synthesis carries them as row
EK3.3. The cases below are invented; they are neither executions nor results.
Selection comes first: read the route for your tag, its preconditions and the
near miss before the application. The [guide](guide.md) owns the vocabulary,
questions and counter-move rules this entry answers to.

Replicas of some data each accept updates, and today every update is agreed
with the other replicas before it takes effect, or conflicting replicas are
reconciled by hand. The move represents the data as a replicated type whose
operations commute under its merge, so that "replicas converge without
synchronisation" (DM C37, citing Shapiro et al. 2011). The type's merge rule
decides every concurrent case, and users see it: a set that lets a concurrent
add beat a remove, or a text type whose merged insertions can "interleave
badly" (DM-A row 32, citing Kleppmann et al. 2019).

The move also splits a verification. Convergence is proved once, with "The
network … the only part of our proof in which we make any axiomatic
assumptions"; each algorithm then proves only "the commutativity and no-failure
properties" (Gomes et al. 2017, via the register, CC-15; earlier CR-A §5.2).
That split is for operation-based types, whose replicas send each other
operations; the model covers no other form (register §5.1). A state-based
type, whose replicas send whole states, rests on a separate sufficient
condition in Shapiro et al. 2011, whose per-type obligation this entry does not
state. What converges is the state, not the application's invariants: a global
invariant such as uniqueness is outside what the type keeps. Nor does
convergence keep every update: a register that resolves concurrent writes by
a tie-break keeps one and loses the rest.

## Selection

**Entanglement.** An invented field-inspection app lets inspectors record
findings and tags on sites while offline. Today each change is sent to a
server that orders them, so an inspector without a connection cannot record
anything, and two inspectors' simultaneous edits to one site's tags need a
manual merge.

### Route: step-coordination

**Choose when:** Replicas must agree on the order of updates before applying
them, or reconcile afterwards; the promise to users is that every replica ends
with the same state, not that updates happen in one order; a replicated type
exists, or can be designed, whose merge gives each concurrent case an outcome
the users accept; no published promise keeps an update that the merge would
lose, unless its owner authorises the change on the [requirement
branch](#requirement-change); and no listed invariant spans what the type's
merge can produce. Check [the preconditions](#conditions), especially the
merge-rule condition and the global-invariant condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. Convergence without synchronisation, metadata and garbage collection
costs, the visible merge rule and the failure cases are DM C37 (Shapiro et al.
2011; Kleppmann et al. 2019).

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering or agreement is required by the external promise. The move applies
where it is not: the promise is convergence, with each concurrent case decided
by a merge rule the users accept, and the type's merge decides concurrent cases
without an agreed order. An update the merge loses, such as a concurrent write
under last-writer-wins, is kept by no route; where a published promise kept it,
the requirement branch decides. Where the promise
requires agreement, such as a global uniqueness rule, the type does not keep
it, and the yes-stream entries apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: joint-verification

**Choose when:** The named property is that replicas converge; checking it
today means reasoning about every interleaving of every replica's updates and
the network's delivery; and the data can be expressed with types whose
operations can each be shown to commute. Check [the preconditions](#conditions)
and the [verification benefit](#verification-benefit).

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence),
verification claim. One convergence theorem, network axioms stated once and a
proof per type are CR D17 (Gomes et al. 2017), which reported commutation
alone; the register's read gives the commutativity and no-failure properties,
for operation-based types (CC-15, §5.1).

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `joint-verification` question asks whether the
named property depends on interference between state owners. Convergence does:
each replica's state depends on every other replica's updates and their
delivery. The move leaves that dependence in one reusable theorem and makes
each type's remaining check local to its own operations. Where the property
does not involve replicas' interference, there is nothing for the theorem to
absorb.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The replicas already exist and each keeps its
responsibilities; the move changes the data's representation and merge so that
replicas need not agree before applying updates. Nothing is separated from its
current owner, so the current-unit regroup counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to both routes.

**Signals:**

- `step-coordination`: replicas or devices cannot accept updates while
  disconnected, because each update waits for an agreed order.
- `step-coordination`: concurrent edits to the same data produce conflicts
  that people or ad hoc code reconcile after the fact.
- `joint-verification`: a convergence argument for replicated data has to
  consider every delivery order of every replica's updates, and a new data
  shape means redoing it.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The data can be expressed with replicated types whose operations commute under their merge | Well-formedness | Name each type, such as a counter, a set with a stated add–remove rule, a register, or a sequence. Name each register's rule: last-writer-wins keeps one of its concurrent writes by a stated tie-break and loses the others; a multi-value register keeps them all, for clients to reduce by a new write. Data with no such type stays coordinated |
| Each concurrent case's merged outcome is one the users accept | Preservation | Write each concurrent case and its outcome under the type's rule, including each concurrent write a register loses. The merge rule "becomes visible to users" (DM C37); merged text "can interleave badly" |
| No listed invariant spans what the merge can produce | Preservation | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) supplies the table. Global invariants, such as uniqueness, fail; graph vertex removal "needs synchronisation" (DM C37) |
| Every update reaches every replica eventually, the network's assumed behaviour is stated, and every replica follows the type's rules | Well-formedness | State the delivery assumptions the convergence argument uses; they are its axioms (CR D17). The argument also assumes replicas that are not byzantine (Shapiro et al. 2011): name who can issue operations to a replica, since any replica that can reach the others can interfere with them. Where that cannot be bounded, the convergence argument does not apply |
| Metadata and garbage collection fit the storage and latency bounds | Quality | Estimate the metadata per element and when tombstones can be collected. DM C37 names both as costs. Estimate them for the number of replicas and for the longest absence after which a replica may reconnect and merge: where that absence has no bound, the history it needs cannot be truncated (Kleppmann, Wiggins et al. 2019) |
| A replicated design is needed: users must update without a connection, or replicas without agreement | Quality | Name the requirement. A central authority that can order every update within the bounds is simpler (DM-A §11, the disagreement on convergent types) |
| Changing a published conflict outcome, losing a write a published promise kept, or serving reads from one replica, is authorised | Authority | Where a published contract names a conflict outcome, a kept write or an agreed read, the owner decides, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** If one server can order every update
within the required latency and users need no offline updates, keep the
central authority: DM-A reports it as the simpler design in one production
report, against convergent types, and the choice "depends on the invariants".
If a global invariant spans the data, coordinate the operations that threaten
it, using [coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md).
If the data is counters or simple aggregates, [make updates
commute](entry-make-updates-commute.md) may need no type library. If users
cannot accept any merge rule for a concurrent case, as with interleaved text
in some editors, keep that case coordinated or show the conflict to them.
Convergence "does not ensure usability" (DM-A §11, the disagreement on convergent
types).

**Near miss.** An invented shared shopping-list app has every phone send
changes to one server that applies them in arrival order, and phones never
edit offline. A designer proposes a replicated set type. It looks like the
entanglement: concurrent edits to one list. But the server already orders
every change within the latency users accept, and no requirement asks for
offline edits. The distinguishing fact is the replicated-design (quality)
condition, so the metadata and the visible merge rule buy nothing.

**Forces.** Replicas that accept updates without synchronisation keep working
through partitions and offline, and converge (DM C37); the convergence proof
is reused, and each operation-based type proves only the commutativity and
no-failure properties (Gomes et al. 2017, via the register; CR D17 reported
commutation alone). The costs are
metadata and garbage collection, a merge rule users can see, reads that differ
between replicas until updates arrive, and invariants the type does not keep.
The support is theory (Shapiro et al. 2011; Gomes et al. 2017) and one
anomaly study (Kleppmann et al. 2019); DM-A records one production report of a
central server preferred as simpler.

## Application

1. Name the replicated data, its replicas and the concurrent cases users
   create.
2. Choose a type for each part, and write its outcome for each concurrent
   case.
3. Add each type's operations to the invariant table; keep coordination for
   any pair that is not confluent.
4. State the delivery assumptions and the metadata and collection policy.
5. Move one part at a time to its type; replay concurrent and disconnected
   scenarios, and check that every replica reaches the same state.
6. Remove the agreement step once no update of that part waits for it.

**Transition (conditional field).** Where replicas already hold diverged or
reconciled state, convert one agreed snapshot into the type's initial state
before replicas start merging. Where the ordered path is a
published update form, keep it offered until its owner retires it on the
requirement record, whoever has moved; where it is not, keep it for clients
outside the change until they send type operations. A published agreed read,
conflict outcome and kept write stay served until the requirement record is
complete, whoever relies on them.

<a id="verification-benefit"></a>
**Verification benefit (conditional field).** The property is convergence:
replicas that have received the same updates hold the same state. For
operation-based types it is proved once, with the network's behaviour as the
only axioms, and each algorithm then proves only "the commutativity and
no-failure properties" (Gomes et al. 2017, T, via the register, CC-15;
earlier CR-A §5.2). That model covers operation-based types only (register
§5.1). For a state-based type, Shapiro et al. 2011 give a separate sufficient
condition for convergence (T, via the register's CC-15 and §5.1); the
register quotes none of it, and this entry
states no per-type obligation for it, so the split above is not claimed there.
The obligations left for composition are the network axioms, which the deployment
must meet, replicas that are not byzantine, and every application property
beyond convergence: invariants, merge outcomes users accept, writes a register
loses and freshness of reads. The source reports the sizes of its own proofs
(the Evidence); no measurement of the saving exists for this invented case.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on any of four
branches: a published contract named a conflict outcome, such as "a removed
item stays removed", and the type's merge rule replaces it (DM-A §3.2 reports
one such case: "deleted items can resurface"); a published contract promised
that every accepted write to a value is kept, and a last-writer-wins register
loses all but one of its concurrent writes; or a published read promised the
agreed current state, and a replica now serves its own; or a published update
form that clients send, the ordered path, is no longer served. Also mandatory
at a recovery that withdraws the type's operations, its stated merge outcomes
or updates accepted offline, once published. Each is mandatory
whether or not a known consumer relies on it, since it was published whoever
currently does. Where no branch applies, record that finding instead and leave
the rest empty. Keep the
record with the campaign's requirement record, apart from the decomposition
work, so that the new outcome does not pass for a simplification.

- **Current promise:** the published conflict outcome, kept write, agreed read
  or ordered update form; on a recovery, the type's operations, merge outcomes
  or offline updates.
- **Proposed revision:** the type's merge rule for each concurrent case,
  including the writes a register's tie-break loses, reads that may lack
  other replicas' updates, and the ordered update form where it is no longer
  served, named as dropped; on a recovery, each withdrawn operation, outcome or
  offline update, named as dropped.
- **Classification:** whether the outcome is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), with the evidence. Any still-published promise needs its
  contract owner's decision, even if labelled incidental. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed never-published outcome still needs its accounting
  and its owner's approval for a drop.
- **Affected consumers:** each user or client that relied on the old outcome.
  An empty inventory authorises no drop: the promise was published whoever
  relied on it.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** keep the affected case coordinated;
  for a kept write, a multi-value register whose clients reduce the values;
  for the update form, keep the ordered path offered beside the type's
  operations; or leave the design as it is.

## Result

**Contracts.** Each replica applies its own updates at once and merges others'
as they arrive. Replicas that have received the same updates hold the same
state. The type's merge rule is the stated outcome of every concurrent case.

**Preserved obligations.** Preserve each user's updates, apart from the
concurrent writes a last-writer-wins register loses, and every listed
invariant the table shows confluent.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Agree an order before applying an update | Removed: operations commute under the merge | Disconnected scenarios complete; no agreement step remains |
| Prove convergence | For operation-based types, moved into one reusable theorem with stated network axioms, plus one proof per type of the commutativity and no-failure properties. For a state-based type, discharged by the type's proof of the report's sufficient condition, not stated here | Each type's proof or test; the deployment meets the axioms, and its replicas follow the type's rules |
| Keep global invariants | Kept by coordination for the non-confluent pairs; not kept by the type | The invariant table |
| Decide each concurrent case | Moved into the type's merge rule, which users see | Each case's written outcome |
| Keep every concurrent write to one register | Dropped by a last-writer-wins register, whose arbitrary order loses all but one; kept by a multi-value register, which moves reducing the values to the clients, by a new write. Where a published promise kept every accepted write, dropped only on the requirement branch, on the owner's recorded authorisation, with no preservation credit | Each register's written rule; the requirement record |
| Store and collect metadata | Created, with the type's implementation | Metadata growth and collection under load |
| Read the agreed state; the published conflict outcome; the published ordered update form | Kept through a coordinated path, or, for the update form, kept offered; dropped on the requirement branches, on the owner's recorded authorisation, with no preservation credit, whether or not a known consumer remains | The consumer inventory and the requirement record |
| Keep the type's operations, merge outcomes and offline updates once published | Introduced for the replicas' owner. Withdrawn only at a recovery, on its own record and the owner's authorisation, with no preservation credit | The requirement record for each withdrawn element |

**Costs and failure modes.** Metadata and garbage collection, and history
that cannot be truncated while a replica may still reconnect; a merge rule
users see, which loses concurrent writes under last-writer-wins; divergent
reads until updates arrive. The move fails for global invariants, for graph
vertex removal, for merged text that interleaves in ways users reject (DM
C37), and where a replica does not follow the type's rules.

## Check and recovery

Check **preservation** by replaying concurrent and disconnected scenarios in
many delivery orders, checking that replicas converge and that each case's
outcome is the one written, including the write each register keeps, and
replaying the invariant table's scenarios.
These are proposed checks, not results.

Check **improvement** with one recorded change: add a new part of the data
using an existing type. Does it need only that type's proof and its concurrent
outcomes, with no new convergence argument? Falsifiers include a concurrent
case with no written outcome, a global invariant found broken after merge,
metadata that grows without collection, and a published conflict outcome, kept
write, agreed read or update form dropped with no record because no known
consumer relies on it.

**Inverse/recovery.** Route updates through an agreed order again, and take
one converged state as its starting point. Where the type's operations, its
merge outcomes or offline updates were published, withdrawing
them is a drop on its own requirement record, whoever has moved.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `requires` | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) | The type keeps convergence, not invariants; the table shows which pairs still need coordination |
| `alternative-to` | [Make updates commute](entry-make-updates-commute.md) | The data is counters or simple aggregates that need no type library |
| `alternative-to` | [Give each datum a single writer](entry-single-writer.md) | One authority can order every update within the bounds, and no offline update is required |
| `alternative-to` | [Keep the coordination: a real or faster distributed transaction](entry-keep-the-coordination.md) | A global invariant spans the data, or users reject every merge rule for a concurrent case |
| `alternative-to` | Baseline: leave as is | The agreement step fails no requirement |

## Evidence

**Origin.** Adapted from the combined research's C37 transformation and D17
design choice. The routing predicates, preconditions, near miss, cases and
field structure are our synthesis. They are not quotations or claims that the
cited authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| Replicas converge without synchronisation under a commuting merge; metadata and garbage collection costs; a visible merge rule | DM C37 and DM-A row 32 (§7.5): Shapiro et al. 2011 (T). One survey's corpus (A only). The register (CC-15) read the report and the conference paper in full and holds none of this row's quotations, so the row stays the survey's |
| The designer chooses each type's concurrent semantics (the first precondition and Application step 2) | Shapiro et al. 2011 (T), for sets: "a CRDT can only approximate the sequential set." The report's families differ by the outcome of a concurrent add and remove: grow-only, two-phase, last-writer-wins, add-wins and remove-wins sets, and registers that keep the last write or every concurrent write. Via the register, CC-15. Consistent with the precondition and the step, which name a set's stated add–remove rule, and no more. Bieniusa et al. 2012 (T): "If all sequential permutations of updates lead to equivalent states, then it should also hold that concurrent executions of the updates lead to equivalent states."; Preguiça et al. 2018 (A): "When modeling an abstract data type that has an established semantics under sequential execution, CRDTs should preserve that semantics." Consistent with the merge-outcome precondition. As a test of a type, the principle is an instrument that the register's §5.1 assigns to this entry's Application, the closing slice's |
| Last-writer-wins loses concurrent writes, and a multi-value register keeps them for clients to reduce (the first and merge-outcome preconditions, the register obligation row, the kept-write requirement branch, the Preserved obligations and the Costs) | Shapiro et al. 2011 (T): "LWW ensures a total order of operations (without consensus) but this order is arbitrary and some updates are inherently lost." Via the register, CC-15, whose §4.6 lists concurrent writes under last-writer-wins as a dropped guarantee and gives it to Shapiro et al. Of the multi-value register, the record quotes "Clients can later reduce multiple values to a single one, by a new assignment." without saying which of its sources holds the sentence. Adopted in revision 2: revision 1 offered a register with a tie-break beside a preservation clause that kept each user's updates. The branch that a published promise of every accepted write triggers is our reading of the guide's Conditional fields rule |
| Fails for global invariants, graph vertex removal and interleaved text | DM C37 and DM-A row 32: Kleppmann et al. 2019 (T, an anomaly study); the vertex-removal limit is the row's. The register (CC-15) read Kleppmann et al. 2019 in full: "strong eventual consistency is necessary but it is not sufficient, as it does not capture all of the consistency properties that we require."; by its reading, sequence types with dense identifiers can interleave concurrent insertions character by character, and the authors tested two open-source implementations and "observed this interleaving anomaly occurring in practice" (M). Via the register. Evidence for the merge-outcome precondition, the contraindication on interleaved text and the failure modes, which state the failure; the identifier condition locates it and adds no field. The register holds none of "interleave badly", "can interleave badly", "becomes visible to users" or "needs synchronisation", which stay the surveys'. For the global-invariant precondition, which states it: Bailis et al. 2014, "the CRDT OR-Set does not—by itself— enforce invariants" (register §4.11), and Preguiça et al. 2018 (A), of an auction: "closing the auction and selecting a single winning bid will require global agreement." Via the register. No study measures how often application invariants span what a type's merge can produce; Shapiro et al. list "the classes of invariants that can be supported by a CRDT" as future work (via the register, CC-15) |
| Convergence proved once with network axioms; each algorithm proves the commutativity and no-failure properties (the opening paragraphs, the Verification benefit and the convergence obligation row) | Gomes et al. 2017 (T, mechanised): "the first three assumptions are satisfied by our network model, and do not require any algorithm-specific proofs. For individual algorithms we only need to prove the commutativity and no-failure properties". Via the register, CC-15, which read §4 to §9 in full; CR D17 and CR-A §5.2 reported it earlier from a partial read. Revision 1 named commutation alone, and revision 2 adds the no-failure property. The register does not define it; by our reading, an operation delivered to a replica must apply there without failing. The register's §5.1 records the model as covering operation-based types only, so the opening paragraphs, the Forces, the Verification benefit and the convergence obligation row scope the split to them (revision 3). §5.1 records the state-based and operation-based sufficient conditions of Shapiro et al. 2011 as a separate strand, graded T and assigned to this entry's Application as an instrument, the closing slice's; the register quotes none of them. It holds no quotation of "The network … the only part of our proof in which we make any axiomatic assumptions", which stays CR-A's |
| Measured proof sizes, where the convergence proof was built (the Verification benefit) | Gomes et al. 2017: "around 620 lines for our network model, around 380 lines for the abstract convergence proof, 775 lines for the RGA proof, around 270 lines for the ORSet proof, and around 55 lines for the Counter proof", with the caution that "these anecdotes do not constitute a formal evaluation of ease of use". Via the register, CC-15 and §4.3. The builders' own costs; no comparison with a design without the theorem (register §6) |
| Who discharges what: the application developer, the system developer and the type's designer (the decide-each-case and convergence obligation rows and the delivery-assumption precondition) | Preguiça et al. 2018 (A): "An application developer uses the CRDT interface and concurrency semantics to reason about the behavior of her applications in the presence of concurrent updates. A system developer that needs to create a system that provides CRDTs needs to focus on another aspect of CRDTs: the synchronization model." Via the register, CC-15. The type's designer proves the merge or the commutation (the register's reading). Consistent with the rows and the precondition, which already place each obligation, and no more |
| History cannot always be truncated, and metadata grows with the replicas (the metadata precondition and the Costs) | Kleppmann, Wiggins et al. 2019 (R, the local-first essay): CRDT history "can’t easily be truncated because it’s impossible to know when someone might reconnect to your shared document after six months away and need to merge changes from that point forward." Adopted in revision 2. Preguiça et al. 2018 (A): "the metadata cost from causality tracking can limit the scalability of CRDTs when aiming for more than a few hundred replicas." Evidence for the precondition's replica count; the figure is one overview's and sets no bound. Via the register, CC-15 |
| The convergence argument assumes replicas that are not byzantine (the delivery-assumption precondition, the Verification benefit, the convergence obligation row and the failure modes) | Shapiro et al. 2011 (T) assume "non-byzantine behaviour."; Preguiça et al. 2018 (A): "any accessing replica has the potential to issue operations that can interfere with the other replicas." Via the register, CC-15. Adopted in revision 2 |
| The default merge semantics sufficed in one group's prototypes (the merge-outcome precondition) | Kleppmann, Wiggins et al. 2019 (R): "in all the prototypes we developed, we found that the default merge semantics to be sufficient, and we have so far not identified any case requiring customised semantics."; by their own account, "We did not follow a formal evaluation methodology". Via the register, CC-15. First-hand use by the authors of the anomaly study above, so not independent of it; it supports no field beyond the precondition, which asks each case's outcome to be written and accepted |
| A central server is simpler; convergence does not ensure usability; the choice depends on the invariants | DM-A §11 disagreement table, row on convergent types, citing a production report and Kleppmann et al. |
| A published conflict outcome replaced by a named anomaly | DM-A §3.2 table, the Dynamo shopping-cart case (DeCandia et al. 2007, R/M) |
| The routing answers, near miss, boundary effect and requirement branches | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.5 row C37;
`docs/research/decomposition-moves-a.md` row 32 (§7.5), §2.2's state-ownership
item on convergent types, §3.2's shopping-cart case and the disagreement
table's row on convergent types; `docs/research/compositional-reasoning.md`
§10 row D17; and `docs/research/compositional-reasoning-a.md` §5.2's item on
convergence of replicated data types. At admission, access was
survey-mediated, not a fresh primary-source read, and short quotations were
the surveys' quotations of their sources.

Revision 2 used `docs/research/catalogue-coordination-a.md` CC-15, with the
register's §1, §4.1, §4.3, §4.6, §4.11, §5.1, §5.2, §5.3 and §6. That
register read Shapiro et al.'s report and conference paper in full, Preguiça
et al. 2018 and Bieniusa et al. 2012, Gomes et al. 2017 §4 to §9 (the arXiv
version; the Isabelle theories were not fetched), Kleppmann et al. 2019 in
full, and the findings of Kleppmann, Wiggins et al. 2019. Each carries a
summarise-only licence, so each is summarised in our own words with short
attributed quotations. Wherever an evidence row above names the register, its
quotations are the register's checked quotations of those papers. Each other
quotation is still the surveys', and its row says so. The records' proposals
that were not adopted, and the reasons, are in the evidence register's
disposition for CC-15.

**Lifecycle/trial rationale.** Active after seed admission, and again after the
admissions of revisions 2 and 3. Untested, because no actual application of this
entry has been recorded. Known uses of this exact entry: none. The proofs,
tests and prototypes reported remain source evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned
seed session `seed-coordination-avoidance-k151`, acting under the repository
owner's scope grant for the seed catalogue (`strategy-catalogue-k29`). Author
and admitter of revision 2: the admission session
`coordination-accumulate-and-crdt-k362`, and of revision 3 the integration
`coordination-accumulate-and-crdt-k398`, each acting under the repository
owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`). Author and admitter of revision 4:
`publication-scoping-incidental-label-c-k554`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision was authored and admitted by
one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; `step-coordination`
answers `no` because the promise is convergence, not an agreed order, and
`joint-verification` answers `yes` because convergence depends on replicas'
interference, which the reusable theorem absorbs; the shopping-list near miss
tests the replicated-design condition. Revision 2 names the no-failure
property beside commutation as each type's obligation, says that a
last-writer-wins register loses concurrent writes and adds the requirement
branch for a published promise that every accepted write is kept, and adds
the non-byzantine assumption and history that cannot be truncated. Revision 3,
integrating review `coordination-accumulate-and-crdt-k397`, drops kept updates
from the `step-coordination` Choose-when and its rationale, sending a
published promise of a kept write to the requirement branch, and scopes the
network-axiom split and its two per-type properties to operation-based types.
No route, routing answer or question revision changes; the near miss still fails the
replicated-design condition, and the contrast the global-invariant condition.
The evidence register holds the record.

**Revision record.** Substantive revision 4 follows revisions 1 to 3. Consumers
identify this text by its enclosing VCS commit or export digest. Revision 1 was
the first admitted text. On revision 1, an editorial change by
`seed-transactional-coordination-k153` linked the now-admitted
keep-the-coordination (DM C41) alternative; no claim changed. Revision 2, by
`coordination-accumulate-and-crdt-k362`, merges the catalogue-coordination
register's CC-15, its primary read of Shapiro et al. 2011 with five
supplements. Changed: each type's proof obligation is the commutativity and
no-failure properties, not commutation alone, in the opening paragraphs, the
Verification benefit and the convergence obligation row; a last-writer-wins
register loses concurrent writes and a multi-value register keeps them, in
the opening paragraphs, the first and merge-outcome preconditions, a new
obligation row, the Preserved obligations, the Costs, the preservation check
and a third requirement branch with its bullets; replicas that are not
byzantine join the delivery assumptions, in that precondition, the
Verification benefit, the convergence obligation row and the failure modes;
and history that cannot be truncated while a replica may reconnect, in the
metadata precondition and the Costs. Evidence rows were added from the
register's checked quotations; each earlier row whose quotation the register
does not hold says so. Revision 3, by `coordination-accumulate-and-crdt-k398`,
integrates review `coordination-accumulate-and-crdt-k397`. Changed: the
`step-coordination` Choose-when and routing rationale no longer promise that
each user's updates are kept, which a last-writer-wins register contradicts;
the Choose-when asks instead that no published promise keep an update the
merge would lose without its owner's authorisation, and the Authority
precondition names the kept write (F1, F4); the network-axiom split and the
two per-type properties are scoped to operation-based types, in the opening
paragraphs, the Forces, the Verification benefit, the convergence obligation
row and its evidence row, with a state-based type left to the report's
separate condition (F3); the Forces, the route's predicate origin and the
Agent premise no longer say each type proves commutation alone (F2).
Revisions 1 and 2 had no recorded application, so no exposure is carried.
Revision 4, by `publication-scoping-incidental-label-c-k554`, repairs the
requirement branch under the guide's Conditional fields rule. Its
Classification bullet now says any still-published promise needs its contract
owner's decision, even if labelled incidental, that only an evidenced
never-published incidental choice or an authorised revision lets the branch
proceed, and that an owed never-published outcome still needs its accounting
and its owner's approval for a drop. The Transition kept the ordering path for
clients outside the change until they sent type operations and kept an agreed
read for readers outside the change, which keyed each retirement on who had
moved; both now rest on the record, and a published ordered update form is a
fourth branch of the field. The recovery, which routed updates through an
agreed order again, treats the type's operations, merge outcomes and offline
updates as elements whose withdrawal needs the record, with the Current
promise and Proposed revision lines, the Affected consumers bullet, the
alternatives, two obligation rows and a falsifier following. The routes, the
preconditions, the Verification benefit field and the examples were read whole
and left, and no quotation was added. Revision 3 had no recorded application,
so no exposure is carried.

**Agent premise.** The convergence theorem and each type's own proof are
independent of who writes the code (CR D17 records the agent premise as
unchanged). An agent could write and test many concurrent cases per type
cheaply; whether users accept the resulting merge outcomes is a human judgement
the agent does not supply. Both are hypotheses for the trials.

## Examples

**Invented positive case.** In the invented field-inspection app, each site's
findings become a grow-only set, and its tags a set in which a concurrent add
wins over a remove. Inspectors record findings offline; when devices
reconnect, every device ends with the same findings and tags. The team writes
down that a tag removed on one device while re-added on another stays, and
the site owner accepts that outcome.

**Invented contrast.** An invented conference app wants replicated seat
allocation so attendees can claim seats offline. A replicated set of claims
converges, and the app does need offline updates, unlike the near miss. The
failing condition is the global-invariant condition: "each seat has at most
one holder" spans every replica's claims, and no merge keeps it, so seat
claims stay coordinated.
