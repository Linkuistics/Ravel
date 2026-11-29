---
id: accumulate-then-coordinate-once
substantive-revision: 3
title: Accumulate monotonically, then coordinate once at a late point
kind: re-conception
entanglements: [step-coordination]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [reformulate so state only grows, coordinate at one late point, disorderly programming, monotonic accumulation, seal then decide]
conditional: [transition, requirement]
---

# Accumulate monotonically, then coordinate once

Adapted from rows C26 and C54 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The synthesis
carries them together as row EK3.5. The cases below are invented; they are
neither executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to.

A process takes many small steps, such as adding and removing items, and each
step is coordinated because deletes and overwrites must be applied in order.
The move restates the steps so that state only grows: a deletion becomes a
recorded fact in a growing set rather than a removal, and an overwrite becomes
a new entry. Growing state needs no agreed order while it grows. The
agreement the promise does need is taken once, at a late point where the
accumulated facts are sealed and a decision is made: a checkout, a commit, a
seal on a partition. The source's worked case coordinates "once per session
(at checkout), rather than once per shopping action" (Alvaro et al. 2011, via
DM-A §2.2).

C26 and C54 are one mechanism: C26 names the growing state and C54 the one
late point. Neither works alone. Growing state without a late decision never
settles what a delete meant; a late point over non-monotonic steps must still
order them. The limit is Alvaro et al. 2011's: "Strictly monotonic programs
are rare in practice" (via the register, CC-14; earlier DM-A row 23), so the
move usually applies to one phase of a process, not to all of it.

The facts a deletion leaves behind are collected later, and collecting them is
not one holder's act. A replica may drop a fact only when every replica has
received it and everything concurrent with it, which needs the set of replicas
known, or when the replicas agree to drop it; either can run in the
background, off the critical path (Shapiro et al. 2011; Hellerstein & Alvaro
2020, via the register, CC-14).

Where no published read promised the activity's agreed current state before its
late point, or a read that did keeps an agreed path, and the in-place delete
form is never published or stays offered, the move keeps every promise. Where
a published interim read promised that state, the move stops delivering it,
whether or not any known reader would notice the lag; and where the move
retires a published in-place delete form, it drops that form whoever has moved
off it. Publication and the current reader and client inventory are different
facts. Either branch earns no preservation credit and proceeds only once its
[requirement change](#requirement-change) record is complete.

## Selection

**Entanglement.** An invented group-gift service lets several friends add and
remove items on a shared list for a week before one of them pays. Every add
and remove is coordinated across the friends' devices so that a remove is
never lost to a concurrent add. A friend with a poor connection cannot edit,
and the coordination runs on every edit although only the final list is
charged.

### Route: step-coordination

**Choose when:** Many steps are ordered or agreed because they delete or
overwrite; the promise needs agreement only on an outcome decided at one
point, such as the paid list or the committed record, not on each step; the
steps can be restated as facts added to growing sets; and the late point can
be identified, including which units must have contributed by then. Check
[the preconditions](#conditions), especially the late-point condition and the
interim-reads condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. Growing sets with coordination once at a late point are DM C26 and C54
(Alvaro et al. 2011; Hellerstein & Alvaro 2020; Bailis et al. 2014; Alvaro et
al. 2014).

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the `step-coordination` question asks whether the
ordering or agreement is required by the external promise. For the individual
steps it is not: the promise concerns the outcome at the late point, and the
growing facts need no order. The agreement the promise does require is kept,
once, at that point. Where the promise names an agreed result after each step,
such as telling a bidder at once whether they lead, the steps' agreement is
required, and the yes-stream entries apply.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The units that take the steps keep them, and the
unit that decides at the late point was already the one whose outcome is
promised. The move changes when agreement happens and what the steps record;
it separates no responsibility from its current owner, so the current-unit
regroup counter-move is not owed.

<a id="conditions"></a>
### Conditions and route scope

**Signals:**

- `step-coordination`: every step of a long-running activity takes a lock or
  agreement, but only the activity's final outcome is ever charged, committed
  or reported.
- `step-coordination`: deletes or overwrites are what force the ordering; the
  adds alone could run anywhere.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each step can be restated as a fact added to a growing set, with deletions recorded as facts | Well-formedness | Write each step's fact. A step whose meaning depends on the current state before it, such as "take the last one", does not become monotonic |
| The late point is defined, with the set of contributors that must have been heard from by then | Well-formedness | Name the point and how it is sealed. Sealing a partition needs its keys "known up front" (DM C54); an open-ended contributor set has no seal. Where the client that requests the decision knows the updates that must precede it, it can send a manifest of them, and units delay the decision until they have processed every listed update (Hellerstein & Alvaro 2020) |
| The promise needs agreement only on the outcome at the late point | Preservation | Name each consumer's need. A consumer that needs an agreed result after each step keeps coordination for those steps |
| Each published interim read promised no more than the facts the serving unit has, or keeps an agreed path | Preservation | Name each interim read and read its published contract for what it promised, not whether its known readers would notice the lag. "Readers may see anomalies until that point" (DM C54) states the cost of the design, not a test that a published read allows it; a read that promised the agreed current state takes the [requirement change](#requirement-change) branch whoever reads it |
| Each late decision's invariants are confluent or coordinated there | Preservation | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) supplies the table for the decision's operations |
| Tombstones and metadata fit the storage bounds, with a rule for collecting them after the late point | Quality | Estimate growth over the activity's life. DM C26 names tombstones and metadata as costs. Choose how a fact is collected: once every replica has received it and everything concurrent with it, which needs the set of replicas known and none crashed permanently without detection; or by an atomic, unanimous agreement among the replicas, which a small stable core can take (Shapiro et al. 2011). Either can run lazily in the background |
| The per-step coordination fails a named requirement | Quality | Name the bound, such as availability or latency. Without one, restating the steps buys nothing |
| Serving interim reads without agreement, and retiring a published in-place delete form, are authorised | Authority | Where a published read promised the agreed current state, or the in-place delete form was published, the owner decides even when no known reader or client is affected, and the [requirement change record](#requirement-change) is completed first |

**Contraindications and alternatives.** If only part of the process is
monotonic, apply the move to that phase and coordinate the rest; "strictly
monotonic programs are rare in practice" (Alvaro et al. 2011, via the
register, CC-14). If the late decision
needs a specific value, such as the next sequential number, assign it at the
late point, or weaken the promise with [weaken an over-specified
promise](entry-weaken-an-over-specified-promise.md) where the promise's owner
will give up the specific value by that entry's recorded decision (DM-A §3.2,
the commit-time identity case). If the steps are
counters or aggregates, [make updates commute](entry-make-updates-commute.md)
needs no late point. If neither the contributors nor, through a client's
manifest, the updates that must precede the decision can be known by then,
the late point cannot be sealed; [keep the coordination](entry-keep-the-coordination.md). If the process's steps must be
reversed on a failed late decision, [run local transactions with
compensations](entry-run-local-transactions-with-compensations.md) (a saga),
which states that reversal.

**Near miss.** An invented online auction coordinates every bid, and a
designer proposes collecting bids as a growing set and deciding the winner
once at the close. It looks like the entanglement: many steps, only one
winner. But the auction promises each bidder, at once, whether they now lead.
The distinguishing fact is the late-point promise condition: agreement is
required after each step, so the bids keep their coordination.

**Forces.** Growing state lets steps run anywhere and in any order, and one
agreement at the end replaces one per step (Alvaro et al. 2011). The CALM
theorem gives the boundary: consistent coordination-free programs are exactly
the monotonic ones (Hellerstein & Alvaro 2020, via DM-A §1.3). It is not a
construction, and the coordination that remains is moved, not removed: a
monotonic design "moves it off the critical path" (Hellerstein & Alvaro 2020,
via the register, CC-14). The costs are tombstones and metadata and their
collection, anomalies visible until the late point, contributor sets that
must be known to seal, and the rarity of wholly monotonic programs. The
support is theory and one worked case, a report and a program analysis tool,
all from DM-A at admission; the register's primary reads add a formal
property (Ameloot et al. 2010, T), two case studies in a prototype language
(Alvaro et al. 2011, A) and the conditions for collection (Shapiro et al.
2011, T).

## Application

1. List the process's steps, the deletes and overwrites that force their
   order, the outcome decided at the end, and which interim reads and which
   in-place delete forms are published.
2. Restate each step as a fact added to a growing set.
3. Define the late point: its seal, its contributors, or the manifest of
   updates a client sends with its request, and the decision made there.
4. Add the late decision's operations to the invariant table; coordinate the
   pairs that need it at that point.
5. Move one step type at a time to the growing form; replay concurrent and
   disconnected scenarios up to the late point, and compare the decided
   outcome with the ordered design's.
6. Remove per-step coordination once no step of the process deletes or
   overwrites; set the rule for collecting tombstones after the late point,
   by stability where the set of replicas is known or by an agreement among
   the replicas, run in the background. Retire a published in-place delete
   form only as the requirement record drops it.

**Transition (conditional field).** Where activities are already in progress
under per-step coordination, let them finish under it, and start new ones in
the growing form; or convert an in-progress activity's current state into its
initial facts. Clients outside the change that still delete directly keep the
ordered path until they record facts; the end condition says when the owner of
a published in-place delete form may retire it, never whether a record is owed,
since retiring it drops the form whoever has moved. Published interim reads keep
an agreed read until the interim-read branch's requirement record is complete.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on two branches. The
interim-read branch: a published read promised the agreed current state of the
activity before its late point, and a unit now serves the facts it has, in
which a concurrent delete may not yet appear. The delete-form branch: the move
retires a published in-place delete form once clients record facts instead.
Each is mandatory even when every known reader or client is inside the change
or none is known, and even when every reader known would tolerate the lag,
since the promise was published whoever currently uses it or notices. Where no
published read promised the agreed state before the late point, a read that did
keeps an agreed path, a read's contract offers it only after the late point, or
the in-place delete form was never published, record that finding for that
element instead and leave the rest empty. Keep the record with the campaign's
requirement record, apart from the decomposition work, so that interim
anomalies and a lost delete form do not pass for a simplification.

- **Current promise:** the published interim read and its agreement; the
  published in-place delete form and what it guarantees.
- **Proposed revision:** the read returns the serving unit's facts, which may
  lack concurrent steps until the late point; the in-place delete form is named
  as dropped where it is retired.
- **Classification:** whether the agreed interim state, and the in-place delete
  form, are each a required user outcome, an external compatibility
  constraint, an incidental choice or a proposed revision (DM C58), with the
  evidence. A still-published read promise or delete form needs its contract
  owner's decision even if labelled an incidental choice. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. A never-published outcome the activity was owed to deliver
  still needs its accounting and its owner's approval for a drop.
- **Affected consumers:** each reader that relied on the agreed interim state
  and each client that deletes in place, and whether the facts-based read or a
  recorded fact meets its need; also any whose use the inventory cannot see, or
  the finding that none is known, which does not retract the promise.
- **Authorising owner:** the party who owns the published contract, and the
  recorded decision. The branch stays a proposal until it exists.
- **Alternatives that keep the promise:** serve that read through an agreed
  path; keep the in-place delete form offered, implemented by recording the
  fact; or leave the design as it is.

## Result

**Contracts.** Steps add facts to growing sets and complete without
agreement. At the late point the contributors' facts are sealed, and one
agreed decision derives the outcome from them. The outcome is what the
promise covers, and the interim state only where no published read promised it;
where a published interim read or in-place delete form was dropped, the
requirement record names it and who authorised it.

**Preserved obligations.** Preserve the decided outcome, every listed
invariant, and every published interim read and in-place delete form unless
its drop is authorised.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Order deletes and overwrites against other steps | Removed: steps add facts | Steps complete during a partition |
| Agree the outcome | Kept, moved to one decision at the late point | The decided outcome matches the ordered design's for replayed scenarios |
| Know every contributor at the seal | Created, with the unit that seals; or moved to the client that requests the decision, which sends a manifest of the updates that must precede it | The seal's contributor set, or the manifest, per activity |
| Store and collect tombstones and metadata | Created. Storage is with the units that hold the facts. Collection is with all of the replicas together: by stability, which needs their set known, or by an atomic, unanimous agreement among them, which a core can take; either runs off the critical path | Growth over an activity's life; collection after the late point; the replica set or the agreement each collection rests on |
| Read the agreed interim state | Where no published read promised it, or a read's contract offers it only after the late point, nothing is owed. Where a published read promised it, kept through an agreed read, or dropped on the interim-read branch, on the owner's recorded authorisation, with no preservation credit, whoever reads it | The published read contracts and the requirement record, then the reader inventory |
| Offer the published in-place delete form | Kept while it stays offered, implemented by recording the fact; retired only as dropped on the delete-form branch, on the owner's recorded authorisation, with no preservation credit, whoever has moved off it | The published delete forms and the requirement record, then the client inventory |

**Costs and failure modes.** Tombstones and metadata, and a collection that
needs a known replica set or an agreement among replicas; interim anomalies;
contributor sets that must be known; a process that is only partly monotonic.
The move fails where a step's meaning depends on the state before it, where a
late contributor arrives after the seal, and where a published read promised
the interim state agreed and is served facts with no recorded drop, whether or
not a consumer needed it. Collection by stability never completes if a replica
crashes permanently without being detected.

## Check and recovery

Check **preservation** by replaying concurrent and disconnected scenarios,
including a delete concurrent with an add, and comparing the outcome decided
at the late point with the ordered design's. These are proposed checks, not
results.

Check **improvement** with one recorded change: cut one participant off
mid-activity, let them keep taking steps, and reconnect before the late point.
Does the decided outcome include their steps with no manual merge? Falsifiers
include a step type that still deletes in place, a seal taken before a
contributor was heard from, a fact collected before every replica had
received it, interim anomalies that consumers report as errors, a published
interim read that promised the agreed state and is served facts with no
requirement record because no reader is known to notice, and a published
in-place delete form retired once clients had moved, with no record.

**Inverse/recovery.** Restore per-step coordination and apply the accumulated
facts, in any order, as the starting state. A dropped agreed read or in-place
delete form returns only as a new offer under its owner's decision; the
requirement record stays.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `requires` | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) | The late decision's operations must be classified, and its non-confluent pairs coordinated there |
| `alternative-to` | [Make updates commute](entry-make-updates-commute.md) | The steps are counters or aggregates, which commute without a late point |
| `alternative-to` | [Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md) | The late decision needs a specific value that the promise's owner will give up |
| `alternative-to` | [Run local transactions with compensations](entry-run-local-transactions-with-compensations.md) | The late decision can fail, and steps with external effects must then be reversed |
| `alternative-to` | Baseline: leave as is | The per-step coordination fails no requirement |

## Evidence

**Origin.** Adapted from the combined research's C26 and C54 transformations,
merged because the growing state and the one late point are two halves of one
mechanism. The routing predicate, preconditions, near miss, cases and field
structure are our synthesis. They are not quotations or claims that the cited
authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| Record deletions as growing sets; coordinate once, at checkout rather than per action | DM C26 and DM-A row 23 (§7.4): Alvaro et al. 2011 (A, a worked case), quoted in DM-A §2.2. One survey's corpus (A only). The register (CC-14) read Alvaro et al. 2011 and Hellerstein & Alvaro 2020 in full and holds no quotation of the checkout sentence, so this row stays the survey's |
| Consistent coordination-free programs are exactly the monotonic ones; strictly monotonic programs are rare | DM-A row 23 and §1.3: Hellerstein & Alvaro 2020 (A, restating the CALM theorem, T). The register holds no quotation of the theorem's statement, so that half stays the survey's; Hellerstein & Alvaro add that it is not a construction: "CALM falls short of being a constructive result—it does not actually tell us how to write consistent, coordination-free distributed systems." The rarity is Alvaro et al. 2011's (A: two case studies in a prototype language): "Strictly monotonic programs are rare in practice, so adding some amount of coordination is often required". Via the register, CC-14. DM-A row 23 reported the rarity earlier, citing both papers, and revision 1 attributed it to the row |
| What coordination is for: a component that never asks who else is in the system needs none (consistent with the late-point precondition, and no more) | Ameloot et al. 2010 (T, the arXiv version of the formal CALM property): a program that never consults "the relations Id and All" needs no coordination. Via the register, CC-14. Our reading: knowing which contributors the seal waits for is such a question, which is why the late point keeps its agreement. The register's §5.1 row on monotonicity as a syntactic test names this entry's check, and is the closing slice's |
| The coordination left is placed as late as possible, and runs off the critical path (the route, Application step 3, the Forces) | Alvaro et al. 2011 refine a program to push its points of order back to "the points to as late as possible in the dataflow"; Hellerstein & Alvaro 2020: "monotonic design does not stamp out coordination entirely, it moves it off the critical path." Via the register, CC-14. Both state the late point the entry already has. The paper's second refinement, to localise a point of order where "the coordination can be implemented on individual nodes without communication", is a different placement, which this entry does not state; it is the register's CC-13, a later slice's |
| The late decision's own coordination must keep its outcome independent of order (the agree-the-outcome obligation row and the preservation check) | Alvaro et al. 2011: "the coordination module itself must be verified for order independence, either manually or via a refined monotonicity test during analysis." Via the register, CC-14. Consistent with the row and the check, and no more; the monotonicity test is the register's §5.1 instrument, the closing slice's |
| A client can send, with its decision, a manifest of the updates that must precede it (the late-point precondition's enabling work, Application step 3 and the contributor obligation row) | Hellerstein & Alvaro 2020 (A, the shopping cart): "the checkout operation is enhanced with a manifest from the client of all its update message IDs that preceded the checkout message: replicas can delay processing of the checkout message until they have processed all updates in the manifest." Via the register, CC-14. Adopted in revision 2. One worked case; the manifest serves where the requesting client knows the updates its decision follows |
| Collecting marked facts needs every replica to have received them, or an agreement among the replicas, and can run in the background (the tombstone precondition's enabling work, Application step 6, the collection obligation row and the Costs) | Shapiro et al. 2011 (T): by stability, without consensus, "Once f is stable, i.e., all operations concurrent with f have been delivered", with the condition that "Liveness of Φ requires that the set of replicas be known and that they not crash permanently (undetectably)."; or by commitment, which "requires an atomic, unanimous agreement between all replicas", confinable to "a small, stable subset of replicas, called the core". Hellerstein & Alvaro 2020 (A): "memory for tombstoned items must be reclaimed, so eventually all machines need to agree to delete some items. Like GC, this distributed deletion can be coordinated lazily in the background on a rolling basis." Via the register, CC-14. Adopted in revision 2; revision 1 placed collection with the unit that holds the facts. The core is the register's CC-19, a later slice's |
| Coordinate once at a checkout, commit or seal; anomalies until then; partition keys known up front | DM C54 and DM-A row 48 (§7.7): Alvaro et al. 2011; Bailis et al. 2014 (the commit-time identity case, DM-A §3.2); Alvaro et al. 2014. One survey's corpus (A only) |
| The routing answer, near miss, boundary effect, merge of C26 and C54, the interim-read and delete-form branches, and their keying on what was published rather than on what known readers tolerate | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.4 row C26 and §8.7 row C54;
`docs/research/decomposition-moves-a.md` rows 23 (§7.4) and 48 (§7.7), §1.3's
CALM paragraph, §2.2's "Algorithms and operations" item on growing state and
its coordination item on one late point, and §3.2's commit-time identity case.
Access is survey-mediated, not a fresh primary-source read. Short quotations
are the surveys' quotations of their sources.

Revision 2 used `docs/research/catalogue-coordination-a.md` CC-14, with the
register's §1, §4.1, §4.10, §5.1, §5.3 and §8.3. That register read
Hellerstein & Alvaro 2020 (the arXiv version), Alvaro et al. 2011 and Shapiro
et al.'s report in full, and Ameloot et al.'s 2010 arXiv preprint, not the
2013 journal text. Hellerstein & Alvaro 2020 and Alvaro et al. 2011 carry
Creative Commons attribution licences, and the others are summarise-only, so
each is summarised in our own words with short attributed quotations. Wherever
an evidence row above names the register, its quotations are the register's
checked quotations of those papers. Each other quotation is still the
surveys', and its row says so. The records' proposals that were not adopted,
and the reasons, are in the evidence register's disposition for CC-14.

**Lifecycle/trial rationale.** Active after seed admission, and again after the
admission of revisions 2 and 3. Untested, because no actual application of this
entry has been recorded. Known uses of this exact entry: none. The worked
cart and the case studies remain source evidence only.

**Admission record.** Author and admitter of revision 1: the commissioned
seed session `seed-coordination-avoidance-k151`, acting under the repository
owner's scope grant for the seed catalogue (`strategy-catalogue-k29`). Author
and admitter of revision 2: the admission session
`coordination-accumulate-and-crdt-k362`, acting under the repository owner's
commission for the catalogue's admission leaves (`catalogue-breadth-k20`).
Author and admitter of revision 3: the maintenance session
`publication-scoping-consistency-reads-k551`, acting under the repository
owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`).
Independence: **self-admitted** — each revision was authored and admitted by
one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; `step-coordination`
answers `no` because the promise needs agreement only on the late outcome,
which the move keeps; the auction near miss tests the late-point promise
condition. Revision 2 places the collection of marked facts with all the
replicas, by stability or by agreement, and adds the client's manifest as a
way to know what the seal waits for. No route, routing answer or question
revision changes; the near miss still fails the late-point promise
condition, and the contrast the late-point condition, since no client knows
every ballot. The evidence register holds the record. Revision 3 adds that the
requirement branches are keyed on what was published, as the revision record
states.

**Revision record.** Substantive revision 2. Consumers identify this text by
its enclosing VCS commit or export digest. Revision 1 was the first admitted
text. On revision 1, an editorial change by
`seed-transactional-coordination-k153` linked the now-admitted saga (DM C40)
alternative; no claim changed. Revision 2, by
`coordination-accumulate-and-crdt-k362`, merges the catalogue-coordination
register's CC-14, its primary read of Hellerstein & Alvaro 2020 with Alvaro
et al. 2011, Ameloot et al. and Shapiro et al. Changed: collection of tombstones, which revision 1 gave to the
unit that holds the facts, now needs every replica to have received a fact or
an agreement among the replicas, in the opening paragraphs, the tombstone
precondition's enabling work, Application step 6, the collection obligation
row, the Costs and a falsifier; and a client's manifest of the updates that
must precede its decision is added as a way to seal, in the late-point
precondition's enabling work, the contraindication on unknown contributors,
Application step 3 and the contributor obligation row. Editorial in the same
revision: the rarity sentence is now attributed to Alvaro et al. 2011 through
the register, and the Forces add that the coordination left is moved off the
critical path. Evidence rows were added from the register's checked
quotations; each earlier row whose quotation the register does not hold says
so. Revision 1 had no recorded application, so no exposure is carried.

Revision 3, by `publication-scoping-consistency-reads-k551`, repairs the
entry's requirement scoping under the guide's Conditional fields rule. Changed
as a material claim: the interim-read branch no longer exempts itself when
every published read tolerates the lag, since tolerance is a fact about the
known readers and the trigger is what the published read promised; the
preservation precondition, the Authority precondition, the opening paragraphs,
the requirement paragraph with its Classification, Affected consumers and
Alternatives bullets, the Preserved obligations, the failure modes, the
falsifiers and the Inverse/recovery paragraph follow. The incidental-label
sentence is replaced by the contract owner's decision for any still-published
promise. The Transition's end condition for clients that still delete in place
said when they had moved, and so let a published in-place delete form retire on
an empty inventory; it now says when the owner may retire the form, and a new
delete-form branch records the drop whoever has moved. The entry's route,
routing answer, signals, near miss, contrast, relations and source rows are
unchanged apart from the wording of the weakened-promise contraindication and
relation, which now defer to that entry's recorded decision. No quotation was
added; the Application's first and sixth steps and the positive case are
updated. Revision 2 had no recorded application, so
no exposure is carried.

**Agent premise.** Monotonicity is a property of the program, not of who
writes it. An agent could restate steps as facts and test concurrent
scenarios cheaply; finding the late point the promise really needs, and
whether interim anomalies are acceptable, rests on the consumers. Both are
hypotheses for the trials.

## Examples

**Invented positive case.** In the invented group-gift service, adding an item
records an "added" fact and removing one records a "removed" fact, each in a
growing set. Friends edit offline for the week. When the organiser closes the
list, the service seals it, derives the final list from the facts and charges
once. Until then, a friend's screen can briefly show an item another friend
removed, and the service says so. No published read promised an agreed list
before the close, and the service never offered an in-place delete to outside
clients, so both branches' findings are that nothing published was dropped;
had a published read promised the agreed list, serving the facts would be the
interim-read branch's drop even if no friend noticed.

**Invented contrast.** An invented community vote collects ballots from
polling points as a growing set and plans to seal and count once at the
close. The count is the only agreed outcome, unlike the near miss. But new
polling points are added during the day without notice, so nobody knows which
contributors to wait for. The failing condition is the late-point condition:
without a known contributor set there is no seal, so the close keeps its
coordination with the points that exist.
