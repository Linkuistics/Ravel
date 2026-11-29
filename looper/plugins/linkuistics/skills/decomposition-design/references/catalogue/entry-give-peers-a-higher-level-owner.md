---
id: give-peers-a-higher-level-owner
substantive-revision: 3
title: Give peers that own each other a higher-level owner (manager class)
kind: redraw
entanglements: [dependency-tangle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [manager class]
conditional: [requirement, transition, checkability]
---

# Give peers that own each other a higher-level owner

Adapted from candidate CM-23 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository), which read
Lakos's Manager Class through his CppCon 2016 slides and the contents of
*Large-Scale C++* vol. I. The slides permit adaptation with attribution, but
this entry adapts none of their wording; the book is summarise-only. The
source supplies the mechanism and its result and leaves the trade-offs,
inverse, transition and invariant empty; this entry fills them as labelled
synthesis. The cases below are invented. They are not executions or results.
Selection comes first: read the route, its preconditions and the near miss
before the application. The [guide](guide.md) owns the vocabulary, questions
and counter-move rules that this entry answers to.

Two or more peer units depend on each other because each creates, holds,
links or releases the other's instances: a node keeps its edges and an edge
keeps its nodes. The move establishes a new unit above them, the owner, which
holds every peer instance and every link between them and performs every
operation that creates, relinks or releases them. Lakos: "Manager Class –
Establishing a class that owns and coordinates lower-level objects." (via the
register, CM-23). The peers keep their own data and behaviour and stop
depending on each other; the owner depends on each of them.

Where the peers' operations that name each other were never published, the
move keeps every promise. Where such an operation was published and the peers
stop offering it, whoever called it loses an outcome the interface promised,
even though the owner offers the same effect and even when every known caller
is inside the change, has moved to the owner, or none is known: the promise
was published whoever currently uses it. That branch earns no preservation
credit, and proceeds only once its [requirement change](#requirement-change)
record is complete.

## Selection

**Entanglement.** An invented workflow editor has a step unit and a transition
unit. Each step creates and holds its outgoing transitions; each transition
holds its source and target steps and, when deleted, removes itself from its
source's list. Neither unit can be built or tested without the other. The rule
that deleting a step deletes the transitions that name it is kept half by each
unit, and a change to how transitions are stored changes both.

### Route: dependency-tangle

**Choose when:** Two or more named peer units depend on each other in a
cycle; each edge of that cycle is one peer creating, holding, linking or
releasing the other's instances, or calling the other to keep their links
consistent; those instances and links form one structure whose role can be
stated without naming the peers, such as a graph, a list or a hierarchy; a new
owner above the peers can hold every instance and link and perform every
operation that creates, relinks or releases them; and, once those operations
move, no peer's remaining operation needs the other peer, so neither depends
on the other. Check [the preconditions](#conditions), especially the
mutual-ownership condition and the no-remaining-use condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. An owner above the peers that owns and coordinates them, and the result
in which the peers have no dependency between them, are Lakos's Manager Class,
via the catalogue-moves register (CM-23). The mutual-ownership,
coherent-structure and no-remaining-use conditions are our synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `dependency-tangle` question asks whether the
obstructing dependency participates in a cycle. The predicate requires peers
that depend on each other, and the move exists to remove that cycle by lifting
their ownership above both. Where ownership runs one way, as a parent that
owns children that never name it, there is no cycle for this move to break;
a rule over that state is `one-consistency-unit-per-invariant`'s.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. Before, each peer owns part of the structure:
the instances it creates, holds or releases and the links it keeps, together
with its own data and behaviour. Afterwards, the owner holds the whole
structure, and each peer holds only its own data and behaviour. A
responsibility under one owner is separated across two, so the current-unit
regroup alternative is owed: merge the peers into one unit and compare (see
[Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `dependency-tangle`: two units import each other, and every edge between
  them creates, stores, links or releases the other's instances.
- `dependency-tangle`: releasing an instance of one unit needs code in the
  other to unlink or release what refers to it, and neither unit can be built
  or tested without the other.
- `dependency-tangle`: a rule about how the instances of two units connect,
  such as every link naming live members, is enforced partly in each unit.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each edge of the cycle is ownership or coordination between the peers' instances | Well-formedness | Trace each edge to the creation, storage, linking or release it performs, or the consistency call it makes. An edge that is an operation relating the peers, such as a comparison or a conversion that neither peer's instances need, belongs to [moving a responsibility to break the cycle](entry-move-responsibility-to-break-a-cycle.md); an edge that is a shared concept or rule is moved to its owner there. Where some edges are ownership and others are not, break the other edges first with their own moves; until then this route does not apply, since the owner alone would leave the cycle |
| The structure has a coherent role | Quality | State the owner's role in one sentence without naming the peers: "a directed graph of steps", "an ordered list of entries". An owner whose only description is "whatever holds A and B" conceals the coupling rather than removing it, the failure `move-responsibility-to-break-a-cycle` records for pooled units (DM C13); regroup instead |
| Once the structure operations move, no peer's remaining operation needs the other peer | Well-formedness | List each peer operation that reads or calls the other, such as a step's count of its outgoing transitions or a transition's check that its target is live. Each moves to the owner, which answers it given the peer. Where a peer must keep the other's identity, it is a value whose type neither peer defines, only the owner writes it, and the owner resolves it; the structure's rules then span that field and the owner's state, which is why the owner must be its only writer. A peer operation that still needs the other, or an identity type the other peer defines, keeps the cycle |
| The structure's rules hold at the end of every owner operation, and each operation's observable result is preserved | Preservation | Name the rules, such as every link naming live members and a release removing or re-pointing the links that name the released member, and every operation that can break them. Each moves into the owner. Replay each operation, including a release with links outstanding, before and after. Where the links are stored inside the peers' records, moving them is a state move (the transition below) |
| Building, changing or checking a peer apart from the other has value | Quality | Name the change scenarios or checks that need one peer without the other. Peers that are always built, released, changed and tested together gain nothing from the owner; keep them as one unit |
| Callers can hold the owner where they now hold a peer | Quality | List each caller that goes from one peer to the other. It now needs the owner passed in or reachable. Count each caller's dependencies from the actual before-and-after graph: through the cycle, a caller of either peer already reached both, so the added dependency is on the owner. An unsupported estimate of the extra threading makes this a probe candidate |
| One owner can perform every structure-changing operation within the workload's bounds | Well-formedness | Estimate the rate of structure changes and whether they are concurrent. An owner that serialises them all can become contention; [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) records the same bound and its partitioned alternatives |
| The peers' owners accept the new owner, and removing a peer's published operation that names the other is authorised | Authority | Name who owns each peer and who will own the new unit. Test each peer operation that names the other peer, a structure operation or a question about the peer's relations, for publication from the interface's own statement, not from the list of callers known today. Where one was published and the peers will stop offering it, the peer's owner decides, even if no known caller is outside the change or none is known, and the [requirement change record](#requirement-change) is completed first. A peer operation never published needs only the finding |

**Contraindications and alternatives.** If the cycle runs through an
operation that relates the peers, or a concept both use, rather than through
their instances, move, demote or escalate that responsibility and leave the
instances where they are:
[move a responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md).
If the concern is a rule over the peers' state and the peers need not stop
depending on each other, group that state under one owner without claiming
levels: [one consistency unit per
invariant](entry-one-consistency-unit-per-invariant.md). If a peer only names
the other and changes none of its state, hold the other's identity and resolve
it outside, without a new owner: [hold an identity and resolve it
explicitly](entry-hold-an-identity-and-resolve-it-explicitly.md). If several
units hold and write one instance by accident, rather than owning each other's
instances, give it one owner among them:
[make ownership exclusive](entry-make-ownership-exclusive.md). If the peers
are always built, changed and checked together, or the owner would have no
role but holding them, compare merging them into one unit (the regroup in
Relations), or leaving the cycle inside the unit they already form. Those facts
are signals, and merging's whole predicate decides: at least one of its
two-sided tests met by a recorded observation or a stated scenario, the reason
the peers were separated no longer holding, with no isolation, trust, scaling
or independent-ownership need keeping them apart, no other consumer depending
on them staying apart, and a merged unit that joins no larger coupled cluster.
The peers being built, changed and checked together bears on its tests, and an
owner with no role but holding them is none of them; neither fact shows that
nothing keeps the peers apart.

**Near miss.** An invented staff-scheduling library has a shift unit and a
rota unit that import each other: a shift can report whether it clashes with a
rota, and a rota whether it covers a shift. A designer proposes a roster unit
above both that owns every shift and rota. It looks like the entanglement: two
peers in a cycle. But shifts are created and released by the booking
subsystem and rotas by planning, and neither holds or links the other's
instances; the cycle runs through two comparisons. The distinguishing fact is
the mutual-ownership condition. An owner would own nothing but the
comparisons. Neither unit uses the comparisons itself, so escalate them into a
unit above both, as `move-responsibility-to-break-a-cycle` allows, and leave
ownership where it is.

**Forces.** The peers can be built, changed and checked without each other,
and the structure's rules are kept by one unit instead of half by each. The
owner's role is the structure, a graph or a list, which callers already think
in. By our reading, the costs are an owner that callers must now hold,
operations that were a call on one peer and become a call on the owner taking
that peer, an owner that serialises every structure change, and a new unit
that becomes a bucket if its role is only its users. Lakos's slides pose costs
as questions and state none for this technique (register §6), so these costs
are synthesis.

## Application

1. The designer draws the cycle from a dependency analysis and labels each
   edge with the creation, storage, linking, release or consistency call it
   performs.
2. The designer names the structure, states the owner's role without naming
   the peers, and lists the structure's rules and every operation that can
   break them.
3. The owner is created above the peers. At first it serves each structure
   operation and each question about relations by calling the peers' existing operations, so the peers are
   unchanged and the cycle remains.
4. Callers move, one at a time, from the peers' operations that name each
   other, structure operations and questions about relations alike, to the
   owner's, with results compared before and after each move.
5. Once no caller uses those peer operations, and the
   [requirement change](#requirement-change) record is complete for each one
   that was published, the owner takes the instances and links into its own
   state and performs each operation itself, and the peers' operations are
   removed. Callers having moved does not discharge the record: removing a
   published operation drops it. Where a peer keeps the other's identity, only
   the owner writes it and resolves it.
6. The designer re-runs the dependency analysis and stops when neither peer
   depends on the other or on the owner. Record the owner, its rules and any
   edge still needing joint context.

**Transition (conditional field).** Callers of the peers' operations that name
each other, known today or not, move to the owner while those operations
remain.
A forwarding operation left in a peer would call the owner, which depends on
that peer, so the cycle persists while any forwarder remains; the cycle breaks
only when those peer operations are removed, as for escalation in
`move-responsibility-to-break-a-cycle`. The supported stopping states are the
baseline; the owner beside the unchanged peers, serving through them with the
cycle intact and callers moving to it; and the owner alone holding the
structure, with those peer operations removed. Only the last breaks
the cycle. The move to the last state begins only when nothing calls the
peers' operations that name each other, so the peer code that wrote the links
is no longer reached, and the owner stops serving through it; where any of
those operations was published, the move also waits for the owner's recorded
decision in the requirement change below. The owner then
takes the links into its own state and is their only writer from that moment;
the peers' copies and operations are removed with it. Where the links are
stored inside the peers' records, that move is a state move with its own
transition, completed before the peers' operations are removed. The temporary
owner of the intermediate state is the new unit's owner; the condition for
removing the peers' operations is a consumer inventory showing no caller of a
peer operation that names the other peer. That condition says when the owner
may remove them, never whether a record is owed: removing a published
operation is a drop whoever has moved, and the record and the owner's decision
come first.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when a peer operation
that names the other peer, one that creates, links, relinks or releases the
other's instances or one that answers a question about the peer's relations,
was published and the peers stop offering it, or an outcome that such a call
gave, such as a link kept or a relation answered, is no longer delivered. It
is mandatory even when every known caller is inside the change, has moved to
the owner or none is known, since the promise was published whoever currently
uses it. Where the operation was never published, or it stays offered, record
that finding instead and leave the rest empty, element by element: a retained
operation exempts only itself; while it stays the cycle does too. Keep the
record with the campaign's requirement record, apart from the decomposition
work, so that removing an operation does not pass for a simplification.

- **Current promise:** the peer's published interface, including each
  structure operation and what it guarantees about the links it changes, and
  each question about the peer's relations and what it answers.
- **Proposed revision:** the owner's operations as where the structure is now
  changed and queried, and each removed peer operation named as dropped.
- **Classification:** whether each operation is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Calling a published operation incidental does
  not bypass its contract owner: any still-published operation needs that
  owner's decision. Only an evidenced never-published incidental choice, or an
  authorised revision, lets this branch proceed. An owed outcome that was
  never published still needs its accounting and its owner's approval for a
  drop.
- **Affected consumers:** each known consumer that calls one of those peer
  operations, and whether it can hold the owner and call it instead; or the
  finding that none is known, which does not retract the promise.
- **Authorising owner:** the party who owns the peer's published interface,
  and the recorded decision. The branch stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** keep the operations and the cycle,
  with the owner beside them; merge the peers into one unit whose interface
  keeps them; or leave the design as it is. Register these as alternatives
  before the revision is chosen.

## Result

**Contracts.** The owner holds every peer instance and link, performs every
operation that creates, relinks or releases them, and keeps the structure's
rules at the end of each. It answers questions about a peer's relations given
the peer. The peers sit below it with no dependency between them; each holds
its own data and behaviour. Where a peer keeps the other's identity, it is a
value whose type neither peer defines, which only the owner writes and
resolves. Callers change and query the structure through the owner.

**Preserved obligations.** Preserve every operation's observable result and
the structure's rules, and every published element that the peers still offer.
A published element they stop offering is dropped, not preserved.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Create, hold and release the peers' instances | Moved from the peers to the owner | No peer creates or releases the other's instances; each creation and release goes through the owner |
| Keep the structure's rules: every link names live members, and a release removes or re-points the links that name the released member | Moved from being kept half by each peer to the owner, discharged in one unit | Each structure operation replayed, including a release with links outstanding |
| Answer questions about a peer's relations | Moved from the peers to the owner, which answers given the peer, where the question was never published. Where such a question was published and is removed from a peer's interface, dropped there, on the owner's recorded authorisation, with no preservation credit, even if every caller has moved to the owner's answer | Each caller's results compared before and after; the requirement record where one was removed |
| Reach the structure | Moved for each caller, which now depends on the owner and, through it, on both peers. Through the cycle, a caller of either peer already reached both, so the added dependency is on the owner; any other is whatever the before-and-after graph shows | Each caller's dependencies, listed before and after, with the added ones named rather than credited as isolation |
| Hold the owner where the caller works | Introduced for each caller that held only a peer | Review of each caller: the owner passed in or reachable |
| Keep the peers acyclic as the code changes | Introduced for the owners of the scope, where a dependency rule is recorded | A dependency check against the recorded rule on each change |
| The peers' published operations that name each other | Unchanged while kept, with the cycle, and only the elements still offered. Where the peers stop offering one, dropped, on the owner's recorded authorisation, with no preservation credit, whoever has moved | The requirement record and the owner's decision, taken from the interface's publication and not from the consumer inventory; the inventory says only when removal may happen |

**Verification benefit (conditional field).** The local property is each
peer's own behaviour, checked with no other peer present. The structure's
rules become the owner's local property, checked against the owner's
operations with both peers below it, and the peers' contracts are assumptions
of that check. Properties that relate the peers therefore remain joint over
the owner and both peers; the move puts them in one unit, it does not make
them local to either peer. Edges still named as needing joint context remain
joint obligations. No joint-extent counts or savings have been measured for
this invented case.

**Costs and failure modes.** Callers must hold the owner, and an operation
that was a call on one peer becomes a call on the owner that takes the peer.
The owner's interface grows with the structure, and it serialises every
structure change. An owner whose role is only its peers is a bucket that
conceals the coupling. A forwarder left in a peer keeps the cycle. Moving the
links without moving the rules that constrain them leaves those rules kept by
no one.

## Check and recovery

Check **preservation** by replaying each structure operation, and each
question about a peer's relations, on the same inputs before and after every
step, including a release with links outstanding. These are proposed checks,
not results.

Check **improvement** with a dependency analysis of the scope, by building and
testing each peer alone, and with one change scenario to a peer's own
behaviour: does it touch only that peer? Falsifiers include a peer that still
names the other beyond an identity, a peer operation that names the other still
offered once its callers have moved and its drop has been decided, a published
peer operation removed because no known caller remained, with no record or
owner decision, a structure rule broken by an operation outside
the owner, and an owner that grows with every new operation on either peer.

**Inverse/recovery.** While the owner only serves through the unchanged peers,
removing it restores the baseline and moves no state; callers move back to the
peers' operations. After the owner holds the instances and links, returning
them to the peers is a state move of its own and restores the cycle; a
published peer operation that was dropped returns only by a new decision of its
owner, since restoring it is a new promise. If the
move was abandoned because the owner concealed coupling, the regroup
alternative is the next candidate, not the old structure.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The peers are always built, changed and checked together, and the cycle is benign inside the unit they form |
| `alternative-to` regroup | [Merge the peers into one unit that holds them and their links](entry-merge-units-that-change-together.md) | The peers change together for one reason and are never used or checked apart, or the owner would have no role but holding them |
| `alternative-to` | [Move a responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md) | The cycle runs through an operation that relates the peers, or a concept both use, rather than through their instances: escalate, demote or move it, and leave the instances where they are |
| `alternative-to` | [One consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) | The concern is a rule over the peers' state, and the peers need not stop depending on each other |
| `alternative-to` | [Make ownership exclusive](entry-make-ownership-exclusive.md) | Several units hold and write one instance by accident, rather than owning each other's instances: give it one owner among them, with no new unit |
| `alternative-to` | [Hold an identity and resolve it explicitly](entry-hold-an-identity-and-resolve-it-explicitly.md) | A peer only names the other and changes none of its state, and no rule spans them: hold the identity and resolve it outside, without a new owner |
| `composes-with` | [Give one owner the lifetime and cleanup guarantee](entry-one-owner-for-cleanup.md) | Releasing peers and their links must happen on every exit path, including failures: the owner is the owning value that gives that guarantee |
| `inverse-of` | Return the ownership to the peers (named unlinked alternative) | Callers cannot hold the owner where they work; restores the cycle, structural only; a published peer operation dropped on the way back is re-offered only by its owner's decision. Where the owner concealed the coupling, the regroup is the next candidate instead |

## Evidence

**Origin.** Adapted from Lakos's Manager Class, via the catalogue-moves
register's CM-23. The routing predicate, preconditions, near miss, cases,
application steps, transition, obligations, costs and field structure are our
synthesis. They are not quotations or claims that the cited author endorsed
this entry. No source code, diagram or long passage is reproduced, and the
slides' wording is not adapted.

| Claim | Support and limits |
|---|---|
| An owner above peer objects that owns and coordinates them is a levelization technique | Lakos: "Manager Class – Establishing a class that owns and coordinates lower-level objects." (CppCon 2016 summary slide 535; slides 367–397; vol. I §3.5.8 heading; summary access). Via the catalogue-moves register, CM-23 (A: the author's assertion, with worked examples) |
| The technique applies to structures of linked instances, and leaves the peers below the owner with no dependency between them | The register's summary of Lakos's examples, which move ownership of list links, and of graph nodes and edges, into a list and a graph, and of slide 389's diagram, in which the peers sit one level below the owner with no dependency between them. Via the register, CM-23 (A). A summary of a diagram, not a quotation. Supports the mechanism, the coherent-structure condition's examples and the contracts |
| The register reads a specification pattern as the same separation | Stepney, Polack & Toyn's Promotion separates per-instance state and operations from the collection that indexes them, with a framing schema between: "no details of the global operation or the local operation are required; the frame merely deals with states established by operations defined elsewhere." (*A Z Patterns Catalogue I* §4.2; full access). Via the register, §5.3 (A/R). That Promotion is the specification-level form of this move is the register's inference, not the catalogue's claim |
| Once the owner holds the peers, they have no dependency between them, and none on the owner | Riel's heuristics 4.14, "Objects which share lexical scope, i.e. those contained in the same containing class, should not have uses relationships between them.", and 4.13, "A class must know what it contains, but it should never know who contains it." (1996 list; summary access, the book's chapters not read). Via the catalogue-forces register, CF-60 (A: one-sentence statements). 4.14 supports the Contracts' end state: peers that one owner holds, with no dependency between them. 4.13 supports Application step 6, which stops only when neither peer depends on the owner, and the Transition's refusal of a forwarder in a peer. The list as read gives each as a rule with no reason; the reason given here, that a peer which reaches the owner keeps the cycle, is this entry's. Neither sentence states a cycle, or a peer that creates, holds, links or releases the other's instances, so neither supports a clause of the route. 4.14 speaks only of objects that one class contains. It says nothing of peers that no class contains: the peers this entry starts from, and those of the baseline row and the contrast, whose cycle stays inside the unit they form. **Recorded, not adopted:** 4.14 as a signal, which the register proposes. A use between two objects that one class contains need not lie on a cycle and need not be ownership, so as a signal it would point here where the route's first two clauses fail. A new signal would be a material change |
| The links between the peers are kept by a new unit | Wirfs-Brock: "Assign responsibilities for maintaining nonessential relations to new structurers." (2006 tutorial notes; summary access, the book not read). Via the catalogue-forces register, CF-60 (A: a guideline with no case). Supports, in general form, the mechanism as far as the links go: a new unit keeps the links that the peers kept. It says nothing of instances, which this entry's owner also holds, and it states no cycle, so it supports no clause of the route. It is cited here because the register proposes it for this entry, and in no other entry, a visible trade-off: a sentence about relations alone would fit, as well in general form, the composition that holds a pairing in [lifting a mapping into the composition](entry-lift-a-mapping-into-the-composition.md), and nothing in it tells the two apart. Her observation, "An object that has a lot of links to others is going to be harder to maintain and move to a new context.", speaks of one object's links and shows no peer that owns the other's instances. It is consistent with the gain the Forces state, peers that can be built, changed and checked without each other, and no more. **Recorded, not adopted:** her limit on the remedy, "Too many objects with responsibilities to “glue” others together can also make a design brittle and hard to understand.", which the register proposes as a contraindication. It gives no number, no case and no alternative. It is consistent with the cost stated here of an owner whose role is only its users, and no more: she speaks of many such objects, and this entry of one. **No alias:** a structurer names a role an object plays, not this move |
| **Recorded:** the smell catalogues' dependency cycle, and where the studies of cycles that a detector counts are recorded | The catalogue-smells register's CS-50 files the smell catalogues' dependency cycle as a duplicate of the signals of three entries, this one among them, and makes no proposal for this entry. Its definitions state that units depend on each other and no more. That fits the first clause of this entry's first signal, two units that import each other, and says nothing of what the edges do, which the signal's second clause and the route's mutual-ownership condition ask. The definitions are cited for no signal. What studies report of cycles that a detector counts is in [moving a responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md), beside that entry's first signal. No study in the record sorted cycles by whether their edges are ownership, so none is shown to be of the cycles that this entry starts from. Two sources' statements on cycles inside one unit are recorded in the evidence register and cited for no field here. No field is credited. Via the catalogue-smells register, CS-50. The evidence register's disposition for CS-50 has the quotations |
| The mutual-ownership, coherent-structure, no-remaining-use, independent-value, caller and serialisation conditions | New synthesis. The coherent-structure condition applies the pooled-unit failure `move-responsibility-to-break-a-cycle` records from DM C13; the serialisation condition applies the write-rate bound of `one-consistency-unit-per-invariant` (DM C30) |
| No forwarder in a peer, the staged transition and the supported stopping states | New synthesis, applying the escalation transition of `move-responsibility-to-break-a-cycle`: a forwarder in a peer would depend on the owner, which depends on that peer |
| The obligations and costs, including the caller-dependency count | New synthesis. The count applies the lesson of review `dependency-shape-merges-k215`: through a cycle, every caller of one peer already reaches the other |
| The requirement branch, keyed on publication and not on the consumer inventory | New synthesis, applying the requirement-field pattern settled by `seed-contract-weakening-k142`, as in `link-to-related-data-instead-of-embedding-it`, and the guide's Conditional fields rule that an outcome a provider stops delivering is dropped even when every known consumer's need survives |
| The routing answer, boundary effect and near miss | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Distinctions.** [Move a responsibility to break a
cycle](entry-move-responsibility-to-break-a-cycle.md) escalates an operation
that relates two components into a unit above both; the escalated unit holds
no instances, and a responsibility whose invariant spans both sides is sent to
`split-invariant`. This entry moves the instances, the links and their rules,
which is why it is not a fourth technique there. [One consistency unit per
invariant](entry-one-consistency-unit-per-invariant.md) groups an invariant's
state under one owner and claims nothing about whether the grouped parts still
depend on each other; this entry's result is peers with no dependency between
them. [Hold an identity and resolve it
explicitly](entry-hold-an-identity-and-resolve-it-explicitly.md) has a
coordinator that sequences calls to peers that keep their own state, with no
rule spanning them; this owner holds the peers and their rules. Lakos's dumb
data, merged there as evidence (CM-51), resembles how a peer below this owner
may still keep another's identity, but here the owner is that field's only
writer, because the structure's rules span it.

**Kinds considered.** The register proposed `dependency-tangle` as primary and
`split-invariant` as secondary. This entry routes only `dependency-tangle`.
Under `split-invariant`, the owner is `one-consistency-unit-per-invariant`'s
move with a new unit as the owner, and that entry's question and conditions
decide it; this entry adds only the claim that the peers stop depending on
each other, which is a dependency fact. A reader who classifies the instance
as `split-invariant` keeps that rationale and reaches this entry by key. This
mirrors `dependency-shape-merges-k212` in the other direction: there, Lakos's
physical-dependency techniques gave no `dependency-tangle` route to entries
routed by an invariant; here, an entry routed by the dependency takes no
`split-invariant` route that `one-consistency-unit-per-invariant` already
answers.

**What each source preserves.** The register records no invariant for Lakos's
techniques (CM-23's invariant is empty). Stepney, Polack & Toyn's refactorings
preserve a specification's meaning under one of six stated notions, from
model equality to essential meaning equivalence (register §5.3). This entry's
preservation condition is its own (catalogue-moves register §8.1). Riel's
heuristics and Wirfs-Brock's guidelines, cited from the catalogue-forces
register's CF-60, state no preserved property.
The catalogue-smells register's record for CS-50 describes a smell and states
no preserved property.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-23, CM-50 and CM-51 for the
neighbouring Lakos techniques, §1 (access and licences), §5.2 (its
accounting of the Z catalogue's evidence for CM-23), §5.3 (Promotion), §6 (silences) and §8.1. Access was summary for Lakos's CppCon
2016 slides and vol. I contents, through the register, and full for the Z
catalogue. The quotations are the register's, which it checked against its
saved source texts. The slides permit adaptation with attribution; the book
and the Z catalogue are summarise-only; nothing here adapts their wording. The
register leaves the trade-offs, inverse, transition and invariant empty.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-60,
§1 (access and licences) and §5.3. Its access was summary for Riel's 1996
list of heuristics and for Wirfs-Brock's 2006 tutorial notes; neither book
was read. Both are summarise-only. The quotations are the register's, which
it checked against its saved source texts, and nothing here adapts their
wording. No alias: the heuristics have numbers and no names, and a structurer
names a role. The record also lists Lakos's Manager Class, this entry's own
source through CM-23, without a quotation. The register leaves every field
beyond the statements empty.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-50,
with its §1. Nothing is quoted here and no field is supported: the record's
heading names this entry, and its row records why the record's sentences and
studies are cited elsewhere. The record lists Riel's heuristic 4.13, which
this entry already quotes through the catalogue-forces register's CF-60,
without a quotation. Its Kinds line gives `dependency-tangle`, this entry's
route, and no route is added.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. The source's examples remain source evidence only.

**Admission record.** Author: the commissioned admission session
`dependency-shape-delegates-and-owners-k213`. Admitter: the same session,
acting under the repository owner's commission for the catalogue's admission
leaves (`catalogue-breadth-k20`). Independence: **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form.
`dependency-tangle` answers `yes`, because the predicate requires peers that
depend on each other in a cycle; one-way ownership is outside the route. The
Boundary effect separates the structure from the peers, and the typed regroup
alternative is present. The `transition` field is triggered by callers of the
peers' operations that name each other and by stored links; `requirement` by
the branch that removes such an operation from a published interface, scoped
to it; `checkability` by
the claim that each peer can be checked alone, which names what stays joint.
The shift-and-rota near miss tests the mutual-ownership (well-formedness)
condition. That is a different fact from the contrast, which tests the
independent-value (quality) condition. The evidence register holds the
record. Author and admitter of revision 3: the maintenance session `merge-contraindications-k580`, a child of `merge-inverse-whole-predicate-k242`, acting under the repository owner's commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf, self-admitted in the same way.

**Revision record.** Substantive revision 1, the first admitted text.
Consumers identify this text by its enclosing VCS commit or export digest. An editorial change by `forces-ownership-k273` merged the catalogue-forces register's CF-60 as evidence, with no alias, signal, contraindication, route or relation. Riel's heuristics support the Contracts, Application step 6 and the Transition, and Wirfs-Brock's remedy supports the mechanism in general form, for the links only. His heuristic 4.14 as a signal and her limit on glue objects as a contraindication are recorded as not adopted. No claim changed. An editorial change by `smells-cycles-and-direction-k330` recorded that the catalogue-smells register's CS-50 names this entry's signals, and why its sentences and the studies of cycles that it reports are cited in another entry. No field is credited. No alias, signal, contraindication, route or relation was added. No claim changed.

**Revision 2.** Substantive revision 2, by `publication-scoping-interface-elements-a-k548`, keys the requirement change on publication of a peer operation or outcome, not on whether every caller is inside the change; it holds even when every known caller has moved to the owner or none is known. The incidental-label sentence is replaced by the contract owner's decision for any still-published operation, and the Authority precondition, Application step 5, the Transition, the obligation rows, falsifiers, recovery, an inverse caveat and the positive case state the same test. Routes, aliases, relations and sources are unchanged; no quotation was added.

**Revision 3.** Substantive revision 3, by `merge-contraindications-k580` under `merge-inverse-whole-predicate-k242` (classification record `docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material: the contraindication said that if the peers are always built, changed and checked together, or the owner would have no role but holding them, they are to be merged into one unit instead, on two tests or an unowned role, with no hand-over. It now compares merging them, takes those facts as signals, lists that entry's whole predicate and says that the peers being built, changed and checked together bears on its tests, that an owner with no role but holding them is none of them, and that neither fact shows that nothing keeps the peers apart. The typed regroup row, the Boundary effect's owed regroup, the two precondition cells that name the regroup or keeping the peers as one unit at the point where this entry's own condition fails, and the baseline row, which nominate or describe it, were read and left. The routes, preconditions, near miss and other relations were read and left, and no quotation was added. Revision 2 had no recorded application, so no exposure is carried.

**Agent premise.** Lakos's premise is that physical dependencies cost build
time, the ability to test a unit alone and a developer's understanding, which
grows with everything a unit drags in. Build and test isolation are properties
of the code and do not change with who writes it. An agent may hold both peers
in one context and so feel the cycle's cost less when reading, while still
paying it when a change to one peer forces rebuilding and retesting both; and
an agent threading the owner through callers pays little for the edit. Both
are hypotheses for the trials. Whether the peers' instances form one structure
with a coherent role is semantic.

## Examples

**Invented positive case.** In the workflow editor above, a workflow unit
becomes the owner: it holds the steps and the transitions, indexed by source
and target. At first it serves "add a transition" and "delete a step" by
calling the step and transition units as they are; the canvas, the importer
and the validator move to it one at a time. When none calls the step's or the
transition's operations that name the other, and the editor's owner has
recorded the drop of any of them that the editor's plug-in interface had
published, the workflow takes the links into its own state, removes those
operations, and answers "the outgoing transitions of this step" itself. The
canvas, the importer and the validator having moved is not that decision;
where none was published, the removal needs only the finding. Transitions no longer hold their steps; the workflow keeps
each transition's source and target. The dependency
analysis shows the step and transition units depending on neither each other
nor the workflow; each is built and tested alone, and deleting a step with
three transitions leaves none behind, before and after.

**Invented contrast.** An invented tree widget's node type and its child-list
type refer to each other and form a cycle. Both live in one small module, one
person maintains them, and they are always released and tested together; no
change scenario or check needs one without the other. An owner above them
would add a unit and a level of threading to every caller and free nothing
anyone changes apart. Unlike the near miss, the edges here are ownership; this
tests the independent-value condition. Leave the cycle inside the module.
