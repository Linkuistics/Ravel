---
id: hold-an-identity-and-resolve-it-explicitly
substantive-revision: 1
title: Hold an identity and resolve it explicitly (reference by identity, not navigation)
kind: enabling
entanglements: [split-invariant]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [reference by identity, replace object navigation with identity]
conditional: [transition]
---

# Hold an identity and resolve it explicitly

Adapted from row C33 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK2.7. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

One unit holds a reference to another unit's mutable state and navigates
through it: an operation that should keep the first unit's rule also changes,
or loads, the peer's state. Ownership spreads along the references. The move
replaces the reference with the peer's identity. The unit's operations touch
only its own state; a coordinator outside it resolves the identity and asks
the peer's owner to act.

## Selection

**Entanglement.** A course-enrolment unit holds a reference to each student
object, and its `enrol` operation both adds the student to the course and
increments the student's credit count through the reference. The student
unit's rule, "credits never exceed the term maximum", is now threatened by the
enrolment unit's code, which does not check it, and loading a course loads
every student.

### Route: split-invariant

**Choose when:** One unit's operations change or load another unit's state by
navigating a reference it holds; no invariant needs both units' state in one
operation; a coordinator outside the invariant owner can resolve the identity
and ask the peer's owner to act; and the unit has no other way to reach the
peer's state. Check [the preconditions](#conditions), especially the
no-spanning-invariant condition and the resolution condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. Holding an identity, resolving it outside the invariant owner, and the
limit that identities alone do not prevent hidden lookup are DM C33's (Vernon
2011, part II, via DM-B M9). The no-spanning-invariant condition is synthesis,
from the entry's place beside one consistency unit per invariant.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every invariant-threatening operation within the required
resource bounds. Here each unit already can serialise its own invariant's
operations; navigation lets another unit's operation reach in. The move stops
that, so each owner is again the only party that performs those operations.
Where one invariant needs both units' state, the move is unavailable: the
state belongs in one unit, or the coordination stays.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. The navigating operation owned both its own
update and its change to the peer; afterwards, the coordinator owns the
sequence and the peer's owner owns the peer's change. The current-unit regroup
is owed: merge the two units into one consistency unit, which the typed
regroup relation names.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `split-invariant`: an operation of one unit changes a field of another
  unit's object that it reached through a reference.
- `split-invariant`: loading one unit's state loads a graph of other units'
  objects, and a change to that graph is saved with it.
- `split-invariant`: a rule of the peer unit is broken, and the write that
  broke it is in a unit that navigated to the peer.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The unit's operations change or load the peer's state through a reference | Well-formedness | Trace each navigation from the unit into the peer, and what it changes or loads |
| No invariant needs both units' state to hold at the end of one operation | Preservation | Ask whether any rule relates the two units' state. If one does, the state belongs in [one consistency unit](entry-one-consistency-unit-per-invariant.md), or the coordination stays |
| No published operation promises to update both units in one step | Preservation | A published atomic update of both is that spanning invariant, stated as a promise; the move would split it into two steps. Treat it as the previous condition failing |
| A coordinator outside the invariant owner can resolve the identity and ask the peer's owner to act | Well-formedness | Name the coordinator and the peer operation it calls |
| The unit cannot reach the peer's state another way, such as a global lookup or registry | Quality | Identities alone do not prevent hidden global lookup (DM C33). List the lookup services the unit can reach, and remove or forbid them inside its operations |
| The extra queries and orchestration cost what the workload allows | Quality | Count the resolutions per operation. DM C33 names more queries and orchestration as its cost |

**Contraindications and alternatives.** If a rule relates the two units'
state, holding an identity splits an invariant that needs one owner; group the
state in [one consistency unit](entry-one-consistency-unit-per-invariant.md)
instead. If the unit can still look the peer up from inside its operations,
the identity changes the syntax and not the ownership; remove that access
first. If the reference is only read, to a value that does not change, the
move adds queries and protects nothing; leave it.

**Near miss.** An invented warehouse design keeps a `Shipment` with a
reference to each `Parcel`, and `ship()` marks every parcel shipped through the
references. A designer proposes holding parcel identities and letting a
coordinator mark each parcel. It looks like navigation spreading ownership.
But the business rule is "a shipment is shipped exactly when all its parcels
are", which must hold at the end of each operation. The distinguishing fact is
the no-spanning-invariant condition: the rule needs both units' state. The
parcels' shipped state belongs with the shipment, as one consistency unit.

**Forces.** Each unit's operations change only its own state; an identity
names a peer without granting mutation or loading; and loading one unit no
longer loads its peers (DM C33). The costs are more queries, a coordinator's
orchestration, and a hidden lookup that silently restores the navigation
(DM C33).

## Application

1. List each navigation from the unit into the peer, with what it changes or
   loads.
2. Confirm that no rule relates the two units' state, and that no published
   operation updates both in one step.
3. Replace each reference with the peer's identity.
4. Move each change to the peer into a coordinator that resolves the identity
   and calls the peer's owner.
5. Remove the unit's access to any lookup that could resolve the identity
   inside its own operations.
6. Record the coordinator, the order of its calls, and what happens when the
   second call fails.

**Transition (conditional field).** Where consumers outside the change
navigate from the unit to the peer, keep the navigating accessor as a wrapper
that resolves the identity through the peer's owner, so readers keep working;
their writes become the peer's own operations. Stored references migrate to
stored identities, with a conversion in both directions until every reader has
moved. Operations that changed both units move to the coordinator one at a
time. No branch drops a published promise: a published atomic update of both
units fails a preservation precondition instead.

## Result

**Contracts.** The unit holds the peer's identity and never its state. Its
operations change only its own state. A coordinator outside it resolves the
identity and calls the peer's owner, and states what happens if one of its
calls fails.

**Preserved obligations.** Preserve each operation's observable result and
both units' invariants.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Keep the peer's rule against the unit's writes | Moved from the navigating unit to the peer's owner | No operation of the unit writes the peer's state |
| Sequence the change to both units | Moved from the navigating operation to the coordinator | The coordinator's failure handling for each call, stated |
| Load the peer when needed | Moved from implicit navigation to explicit resolution by the coordinator | Loading the unit no longer loads the peer |
| Prevent hidden resolution inside the unit | Introduced for the unit's design | Review of the lookup services the unit can reach |

**Costs and failure modes.** More queries; orchestration in the coordinator;
a partial failure between two calls that one operation did not have. The move
fails when a rule spans both units, and when a hidden lookup restores the
navigation.

## Check and recovery

Check **preservation** by replaying each operation that navigated, including a
failure between the coordinator's calls, before and after. These are proposed
checks, not results.

Check **improvement** with one recorded change to the peer's rule: does it now
touch only the peer's owner? Falsifiers include a unit that still writes the
peer, a lookup inside the unit's operations, and a new rule that relates both
units' state.

**Inverse/recovery.** Restore the reference, move the peer's changes back into
the navigating operation, and convert stored identities back to references.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `enables` | [One consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) | Units drawn around their invariants refer to each other by identity; navigation across them keeps the invariant split |
| `alternative-to` regroup | [One consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) | A rule relates the two units' state: merge them into one unit instead |
| `alternative-to` | [Make ownership exclusive](entry-make-ownership-exclusive.md) | Several units hold and write the same state, and none is its decided owner |
| `alternative-to` | Baseline: leave as is | The reference is only read, to state that does not change |

## Evidence

**Origin.** Adapted from DM's C33 transformation, the synthesis's row EK2.7.
The routing predicate, preconditions, near miss, cases and field structure are
our synthesis. They are not quotations or claims that the cited authors
endorsed this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Replace object navigation with identity, resolved outside the invariant owner; an identity names a peer without granting mutation or loading; more queries and orchestration | Vernon 2011, part II, as the catalogue-coordination register's CC-02 record quotes it, for all but the cost (A, practitioner argument): "Prefer references to external aggregates only by their globally unique identity, not by holding a direct object reference"; "Use a repository or domain service to look up dependent objects ahead of invoking the aggregate behavior."; "If you don't hold any reference, you can't modify another aggregate."; and "Aggregates with inferred object references are thus automatically smaller because references are never eagerly loaded." DM C33 and DM-B M9 are the earlier report, and DM marks the Vernon strand as shared between its two surveys: correlated, not corroborated. More queries and orchestration stay DM C33's; the register holds no quotation of them. The cost Vernon names is another: "Limiting a model to using reference only by identity could make it more difficult to serve clients that assemble and render user interface views.", consistent with the orchestration cost, and no more |
| Identities alone do not prevent hidden global lookup | DM C33's cost column and DM-B M9 (the survey's stated limit) |
| No lookup service is injected into the unit | *Implementing Domain-Driven Design*, chapter 10, as the register's CC-02 record quotes it: "Dependency injection of a Repository or Domain Service into an Aggregate should generally be viewed as harmful." (A). Consistent with the fifth precondition and Application step 5, and no more: it forbids an injected lookup service, where the entry forbids any lookup inside the unit's operations. The same chapter allows a service passed to a command: "passing a Domain Service into an Aggregate command method can be the best way to go. The Aggregate can then double-dispatch to the Domain Service to resolve references." **Recorded, not adopted** as an Application variant, which the register proposes: it would widen the fifth precondition, and "can be the best way to go" is a preference with no case. The entry's restriction is stronger than the source's, and rests on DM C33's limit, not on this chapter |
| A request that names several units still changes one | Vernon, as the register's CC-02 record quotes it: "referencing multiple aggregates in one request does not give license to cause modification on two or more of them." (A). Consistent with the obligation row that moves the sequencing of both units' changes to the coordinator, with its failure handling for each call, and no more: Vernon makes the second change in a transaction of its own, where the entry leaves the coordinator's policy to be stated. A rule of one unit per transaction is recorded, not adopted, in [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) |
| Outside units hold references to a root, at a strength the sources disagree on | Evans 2015 allows "external objects to hold references to the root" without saying whether the reference is an object or an identity (*Domain-Driven Design Reference*, p. 16, as the register's CC-02 record quotes it; A). Vernon narrows it to an identity (the first row). The register records the two as one rule at two strengths. This entry follows Vernon's: a held object reference to another unit's root is the navigation it replaces, so Evans's rule is consistent with the move, and no more |
| Direct references may be kept for query performance | Vernon, as the register's CC-02 record quotes it: "There may be times when it's best to hold direct object references to other aggregates. This could be used to ease repository query performance issues." (A). Evidence for the sixth precondition, under which the extra queries must cost what the workload allows; where they do not, the move does not apply. **Recorded, not adopted:** the register's contraindication that sends such a case to CQRS or to a lazily loaded reference kept to reads. For view assembly Vernon says only that "it may be worth considering the use of CQRS", and the chapter adds theta joins; a suggestion to consider, with no case, adds no alternative, and the lazily loaded reference is the register's inference. By our reading the nearest entry is [separating reads from mutation ownership](entry-separate-reads-from-mutation-ownership.md), whose route redraws owners drawn to serve a read shape and serves the readers separately |
| **Recorded, not adopted:** placement at scale, as a force | Helland 2007: "It falls on the scale-aware part of the application to correlate the entity-key to the location of the entity."; and Vernon's units, whose "persistent state can be moved around to reach large scale." (the register's CC-02 record; A, and Helland's premises are assumed from experience). The register proposes Helland as the rule's source at scale. Placement and scale are a driver with no vocabulary key (the register's CC-U1), and the Forces count loading, not placement; credited to no field |
| A concept parameterised over a referenced type relies only on the item's identity | DM-A §2.2, citing Jackson 2022 (A). One line in the survey; the entry cites it for the identity contract only and claims no dependency route |
| The mechanism is catalogued at the physical scale, where a lower object names a peer that a higher-level object resolves | Lakos's Opaque Pointers, "Having an object use another in name only.", and Dumb Data, "Using data that indicates a dependency on a peer object, but only in the context of a separate, higher-level object." (CppCon 2016 slides 167–218 and summary slide 535; summary access). Via the catalogue-moves register, CM-51 (A). Our reading: dumb data's higher-level object is this entry's coordinator. Lakos drives both by compile- and link-time dependency between peers, not by a peer's invariant, so neither name is an alias, and no `dependency-tangle` route is added |
| Navigation moves to callers, which gain the resolving context | Lakos's example only: client functions change from `double firstEdgeWeight(const Node *node)` to `double firstEdgeWeight(const Graph& g, const Node *node)` (slides 213–217). Via the catalogue-moves register, CM-51 (A). Supports the orchestration cost and the resolution precondition |
| The no-spanning-invariant and no-atomic-promise preconditions | New synthesis, from the entry's relation to `one-consistency-unit-per-invariant` (DM C30). The catalogue-coordination register's CC-02 note calls the route's predicate Vernon's rule. No quotation it holds states the condition, which follows from Vernon's rules taken together (boundaries drawn around true invariants, then identities between them), so the provenance stays synthesis |
| The routing answer, boundary effect, near miss and transition | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The support is practitioner argument from one author, read by both surveys,
and one line on concept design; the surveys record no measured case and no
failed application. The catalogue-coordination register read the author
directly, with Evans's reference and Helland 2007, and found no measured cost
of the added lookups (its CC-02 record).

**Mining provenance.** Exact material used: the repository surveys
`docs/research/decomposition-moves.md` §8.5 row C33;
`docs/research/decomposition-moves-b.md` row M9; and
`docs/research/decomposition-moves-a.md` §2.2's dependency list citing Jackson
2022. Access is survey-mediated, with no fresh read of Vernon or Jackson. No
text is quoted from that material.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-51 and
§1 (access and licences). Its access was summary, from Lakos's CppCon 2016
slides, which permit adaptation with attribution; the quotations and the code
fragments are the register's, which it checked against its saved source
texts, and nothing is adapted. The register leaves the inverse, the transition
and the invariant empty. Lakos's Manager Class, a higher-level owner for peers
that coordinate each other, is CM-23's and is not evidence here.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-02, with the register's §1, §5.2, §5.3 and §6. That register read Vernon's
2011 essays and Helland's 2007 paper in full, the entries of Evans's
*Domain-Driven Design Reference* that it mined in full, and chapter 10 of
*Implementing Domain-Driven Design* from the publisher's sample pages. The
essays allow no derivatives and the book is summarise-only; Evans's reference
(CC BY 4.0) and Helland's paper (CC BY 2.5) permit adapted wording with
attribution, but nothing here adapts it. Wherever an evidence row above names
the register, its quotations are the register's checked quotations of those
primaries. Each other quotation is still the survey's, and its row says so.
The register files CC-02 under `split-invariant`, this entry's route, with
`dependency-tangle` as a secondary kind; no route is added, because the driver
the record names is a peer's invariant, not a dependency between units. The
record's proposals that were not adopted, and the reasons, are in the evidence
register's disposition for CC-02.

**What each source preserves.** Vernon's argument, as the surveys give it,
states no refactoring invariant, and the register records none for Lakos's
techniques. Neither does the catalogue-coordination register's CC-02 record
for Vernon, Evans or Helland. This entry's preservation preconditions are its own
(catalogue-moves register §8.1).

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-ownership-and-aliasing-k149`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted** — author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; `split-invariant`
answers `yes` because the move returns each invariant's operations to its
owner; the shipment near miss tests the no-spanning-invariant (preservation)
condition. The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `dependency-shape-merges-k212` merged the catalogue-moves register's
CM-51 as evidence, with no alias and no added route, and stated what each
source preserves. No claim changed. An editorial change by
`coordination-consistency-units-k363` merged the catalogue-coordination
register's CC-02 as an evidence upgrade. The mechanism row now cites Vernon
through the register's checked quotations, and the cost of more queries stays
the surveys'. Rows were added for the injected lookup service, a request that
names several units, Evans's weaker reference rule and the query-performance
exception, as evidence for fields the entry states, and the synthesis row
records the register's reading of the predicate. Double dispatch as a step, CQRS
or a lazily loaded reference as an alternative, and placement at scale as a
force are recorded as not adopted. The provenance now says what that register
read. No alias, signal, precondition, contraindication, cost, obligation row,
route or relation was added. No claim changed.

**Agent premise.** DM-B's human-era premise is that people struggle to track
object graphs; its agent-era version is that agents might reason locally if
the resolution obligations are supplied. That is a hypothesis for the trials,
not documented evidence.

## Examples

**Invented positive case.** An invented library-loans unit holds references to
member objects, and `lend()` increments the member's loan count through the
reference; the member unit's rule is "at most five loans". Hold the member's
identity instead. A loans coordinator calls `member.take_loan()`, which checks
the rule, and then records the loan; if the member refuses, no loan is
recorded. Replay a sixth loan before and after.

**Invented contrast.** An invented order unit holds a reference to the
currency it is priced in, a value that never changes after it is defined. A
designer proposes holding the currency's code and resolving it on each use. The
order never writes the currency, and loading it costs nothing. Unlike the near
miss, which fails the no-spanning-invariant (preservation) condition, this case
fails the first well-formedness condition: no operation changes or loads peer
state through the reference, so the move adds queries and protects nothing.
