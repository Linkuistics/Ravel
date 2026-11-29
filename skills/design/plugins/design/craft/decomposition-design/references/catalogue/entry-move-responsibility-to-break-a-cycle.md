---
id: move-responsibility-to-break-a-cycle
substantive-revision: 8
title: Move a responsibility to its owner to break a dependency cycle
kind: enabling
entanglements: [dependency-tangle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [break a cycle with a new package, extract what both depend on, demotion, escalation]
conditional: [transition, requirement, checkability]
---

# Move a responsibility to its owner to break a dependency cycle

Adapted from row C13 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The cases
below are invented; they are neither executions nor results. Selection comes
first: read the route, its preconditions and the near miss before the
application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules this entry answers to.

## Selection

**Entanglement.** Two or more nominal components depend on each other's
internals, so none can be built, checked, released or understood without the
others. Usually a responsibility sits with the wrong owner: a component holds
something the other needs and also needs something back, both reach into
the same concept that neither clearly owns, or each offers an operation that
relates the two, such as a conversion between them, that belongs to neither.
Wrapping each side in a clean interface leaves the loop in place.

### Route: dependency-tangle

**Choose when:** The obstructing dependency lies on a cycle between candidate
components; the cycle runs through an identifiable responsibility (a concept,
rule, data definition, or an operation that relates the components) whose
owner can be named: the component whose purpose the responsibility serves or
whose decision it encodes, the decision governing where the two differ, or
neither component where it only relates the two. A responsibility that
belongs to one component is not moved into the other, even where the graph
would then be acyclic. And moving that responsibility to its owner or, where
it relates the components and belongs to neither, into one of them; extracting
it into a new unit both depend on; or, where neither component uses it itself,
escalating it into a new unit above both that depends on each, leaves an
acyclic graph in which any new unit makes few assumptions about its users.
Check [the preconditions](#conditions), especially the owner row, and that
any new unit has a coherent role.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; the identify-ownership-first order, the utility-bucket failure and the
escalation and demotion directions come from the sources, and the
coherent-role condition is synthesis from that failure. The owner rule
states in the route the test that Application step 2 applies. Lakos's
rejection of a repartition made only to reach an acyclic graph supports it
(via the catalogue-forces register, CF-50). Letting the decision govern where
purpose and decision differ, and reading the owner from the changes that
alter the responsibility, are synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the predicate requires that the obstructing dependency
lie on a cycle, which is exactly the `dependency-tangle` question's fact. An
acyclic wrong-direction dependency is outside this route and belongs to
[inversion](entry-invert-a-dependency.md).
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent on the technique. Moving the
responsibility to an existing owner separates it from the component that held
it. Extracting it below both, or escalating it above both, creates a new unit
and separates it from both. Either way a
responsibility currently under one owner is separated, so the current-unit
regroup alternative is owed: merge the components on the cycle and compare. A
cycle can still demand joint context after the move (DM C13), so the regroup
is a real candidate, not a formality.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `dependency-tangle`: a dependency analysis shows components that import
  each other, directly or through a chain, and none can be built or checked
  alone.
- `dependency-tangle`: components that were wrapped in clean interfaces still
  change together, because each interface exposes a concept the other defines.
- `dependency-tangle`: each of two components offers an operation that takes
  the other's type, such as a conversion or comparison between them.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The cycle runs through a responsibility that can be named, with its owner | Well-formedness | Trace each edge of the cycle to the concept, rule or definition it uses. The owner is the component whose purpose the responsibility serves or whose decision it encodes (Application, step 2). Where those point at different components the decision governs: a responsibility that the other component uses, as it does where the cycle runs through that use, serves a purpose of both. Name the changes, recorded or foreseen, that alter the responsibility, and the component whose reasons they are. Assigning a change to a component is the designer's judgement, and this entry gives no observation that settles it: the component that asks for a change may only use the responsibility, and a cause outside the components, such as a pay agreement, is no component's until the designer assigns it. Record the grounds for each assignment, so that a reader of the record can dispute it. A responsibility that belongs to one component is not moved into the other, even where the graph would then be acyclic: that puts one component's decision inside a component that then changes for the other's reasons as well as its own (the second near miss). It stays where it is, and the contraindications say what applies instead. A responsibility that relates the components, such as a conversion between them, may belong to neither. Placing it in one of them also breaks the cycle, at the cost of a dependency that component did not otherwise need, which Lakos calls suboptimal; escalating it into a new unit above both avoids that cost, but only where neither component uses the operation itself, since a component cannot call a unit that depends on it. If no owner can be named, the concern is a `missing-decision`; decide ownership first |
| The extracted, escalated or moved responsibility has a coherent role, not only "whatever both need" | Quality | State its role in one sentence without naming the components that use it. A unit whose only description is its users is a shared utility bucket that conceals the coupling (DM C13); regroup instead. For an escalated unit, state its role without listing the components it relates: "converts between length systems", not "whatever mentions both types" |
| The move preserves each component's observable behaviour and the responsibility's state | Preservation | Name any state the responsibility owns and its writers. Moving state across owners needs the transition below; a responsibility whose invariant spans both sides is a `split-invariant` concern. Escalation removes the relating operation from the components' interfaces, so what it preserves is the operation's behaviour at its new location; where the operation is published in a component, its removal from that component drops it and waits for the requirement record (the Authority row, Application step 6) |
| After the move, the graph is acyclic within the scope that matters | Well-formedness | Re-run the dependency analysis, including hidden inputs such as configuration and runtime lookup. A cycle that survives through another edge needs another move |
| The components' owners are known and the move is authorised | Authority | Both owners accept the new placement. A published location of the moved responsibility, including an escalated operation's old form in a component, stays offered, with each guarantee it published that the move would end, until its contract owner has recorded the decision that drops it in the [requirement change](#requirement-change) record, which is complete before the move that ends that guarantee, even where a forwarder stays, whether or not a known consumer remains and whether consumers have moved or none is known. The consumers' moving says when the old location may go, never whether the record is owed. A location that was never published needs only the finding that it was not |

**Contraindications and alternatives.** If the responsibility is only
needed in one direction and the edge merely points the wrong way,
[invert the dependency](entry-invert-a-dependency.md) instead of moving
anything. If the cycle arises from hidden inputs that have not been made
visible, [make each part's inputs explicit](entry-make-inputs-explicit.md)
first. If each component genuinely needs a part of the other's service, and
one of them can be sliced into levels, [slice it into
levels](entry-slice-into-levels.md). If the components always change together,
merge them: the survey reports that Windows tolerated benign dependency
cycles within a layer (DM C15). If the only placements that leave the graph
acyclic move a responsibility that belongs to one component into the other,
this entry does not apply. Lakos labels a repartition made only for an acyclic
graph "Logical/physical incoherence (BAD IDEA)" (via the catalogue-forces
register, CF-50). Leave each such responsibility with its owner, take the
alternatives above under their own conditions, and compare the regroup in
Relations under its own predicate.

**Near miss.** An accounts module and a notifications module import each
other. A designer extracts everything both import into a new "common" module:
the currency formatter, a date helper, the customer record and the
notification template registry. The cycle disappears from the graph, but the
new module has no role except serving its two users, and it changes whenever
either does. The distinguishing fact is the extracted unit's coherence: this
is the shared utility bucket that conceals the coupling. Move the customer
record to the accounts module that owns it, and the templates to
notifications, rather than pooling them.

A second near miss tests the owner row. In an invented staffing system, a
payroll component reads approved hours from a timesheets component, and
timesheets reads payroll's overtime rule, which says when hours count as
overtime, to flag a long day as it is entered. A designer sees that with the
overtime rule in timesheets only one edge would remain, from payroll to
timesheets, and proposes moving it there. A reader could take the route to
hold. The dependency lies on a cycle. The rule is a named responsibility. It
is a definition and holds no state, so no invariant would span the two
components, and flags and pay can be compared on the same inputs at each
step. Its role can be stated without its users. No new unit is made, the graph
afterwards has no cycle, hidden inputs included, and both owners would accept
the placement. The rule also serves a purpose of timesheets, its warning. But
it encodes a pay decision: the changes that alter it are pay agreements, which
also alter the rates and allowances payroll holds, and no change to how hours
are recorded alters it. The distinguishing fact is the owner row: the rule
belongs to payroll, and the proposal moves it into the other component. After
the move timesheets would hold a pay decision beside its own work, and would
change for each pay agreement as well as for how hours are recorded. Leave
the rule with payroll. Nothing on this cycle is misplaced: each component
needs an answer from the other. That is the entanglement of [slicing into
levels](entry-slice-into-levels.md), and whether payroll can be sliced, with
the rule in a lower part that works without timesheets, is for that entry's
conditions to decide. Otherwise the regroup in Relations is the candidate to
compare.

**Forces.** The graph becomes acyclic and a foundational unit can be built and
checked alone, with fewer outward assumptions. Relocation and indirection have
costs, dependency structures keep shifting after the move ("jitter"), a pooled
unit conceals rather than removes coupling, and a cycle can still demand joint
context. (DM C13) Placing a responsibility that relates both components in
one of them adds a dependency to that one (Lakos, via the catalogue-moves
register's CM-50). By our reading, escalation instead adds a unit that its
callers depend on, and through it on both components, and removes the
relating operation from the components' interfaces. An acyclic graph is not
the gain by itself: Lakos rejects one reached by reassigning parts without
regard to what they belong to (via the catalogue-forces register, CF-50).

## Application

1. The designer draws the cycle from a dependency analysis, including hidden
   inputs, and labels each edge with the concept, rule or definition it uses.
2. For each labelled responsibility, the designer names its owner: the
   component whose purpose it serves or whose decision it encodes, the
   decision governing where the two differ, or neither where it only relates
   the components. The designer records the changes that alter it, the
   component whose reasons they are, and the grounds for assigning each
   change to that component, which is a judgement (the owner row).
3. The designer chooses per responsibility: move it to its owner, or, where
   it relates the components and belongs to neither, into one of them,
   accepting the dependency that adds; extract
   (demote) it into a new unit with a coherent role that both depend on; or,
   where it relates the components, neither uses it itself, and placing it in
   one of them would add a dependency the designer wants to avoid, escalate it
   into a new unit with a coherent role above both, which depends on each.
   Where one edge only points the wrong way, invert it instead.
4. Move one responsibility at a time, keeping observable behaviour identical
   after each step (for an escalated operation, at its new location), and
   re-run the dependency analysis. Where the old location is published, a move
   that leaves it unable to give a published guarantee (where the definition
   lives, what it needs in order to be built) waits for step 6's record, even
   though a forwarder stays.
5. Stop when the scoped graph is acyclic. Record which responsibilities moved
   and any edge still requiring joint context.
6. Where the old location of a moved responsibility is published, its owner
   keeps it, as the Transition says, until the requirement record drops it with
   its contract owner's decision. Removing the old definition, or an escalated
   operation's old forms, is that drop, even when the forwarder's owner has
   confirmed that no consumer depends on it, every consumer has moved or none
   is known. Keeping a forwarder keeps the old operation and its results, not a
   published guarantee that the forwarder cannot give; that guarantee is dropped
   by the move that ends it, so the same record is complete before that move,
   not only before the forwarder goes. Where the old location was never published, the record
   states that finding instead. An escalation breaks the cycle only when the old
   operations are removed, so for a published one its stopping state waits for
   the record.

**Transition (conditional field).** When the moved responsibility is
published at its old location, keep a forwarding definition there that
delegates to the new location, so consumers outside the change move at their
own pace. Where the responsibility owns state, the new owner reads it through
the old owner until a separate state move, with its own transition, completes.
A forwarder keeps the cycle whenever the new location depends on the old one,
so the forwarding stopping state is supported only where it does not: after a
demotion, whose new unit sits below both components, or a move to an owner
that does not depend on the old location. There the supported stopping state
is either the forwarding definition beside the new location, with the cycle
broken for internal code and each published guarantee that it cannot give
dropped first through the requirement record, or the new location alone. The end condition says
when the forwarder's owner may remove the forwarder: it has confirmed that no
consumer depends on it, and the requirement record that drops the published
old location is complete with its contract owner's decision. Removing a
published location drops it whoever has moved, so the confirmation never
decides whether a record is owed. Where the new owner still depends on
the old location, as when it reads other data through it, consumers move
first and the old definition is removed, with no forwarding stopping state;
the removal waits for the same record, and the consumers' having moved does
not decide whether one is owed.
An escalated responsibility cannot keep a forwarder in either component: the
forwarder would depend on the escalated unit, which depends on that component,
so the cycle would persist. Its callers move to the escalated unit while the
old operations remain, and the cycle breaks only when the old operations are
removed, which for a published operation waits for the same record; that is
escalation's only supported stopping state.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move stops a
component or unit offering an element of the moved responsibility's published
old location: a definition, operation, constructor, type, or read of state that
it exposed there, including the forwarder the Transition retires and each old
form of an escalated operation that a component stops offering. It is
mandatory even when the forwarder's owner has confirmed that no consumer
depends on it, every known consumer has moved or none is known, since the
promise was published whoever currently uses it. Retaining a forwarder
qualifies each published element separately: it keeps the old operation and
its results, and a published guarantee about the old location that the
forwarder does not give, such as where the definition lives or what it needs
in order to be built, is dropped even while the forwarder stays. Where no such
element was published, record that finding instead and leave the rest empty.
Keep the record with the campaign's requirement record, apart from the
decomposition work, so that dropping a location does not pass for a
simplification.

- **Current promise:** the published old location, with each definition,
  operation, constructor, type or state read it exposes there and what it
  guarantees, including any published statement about where it lives or what
  it depends on.
- **Proposed revision:** the new location as the interface, with the
  forwarder (where kept) and its end, each old element that is removed and each
  published guarantee the forwarder does not give named as dropped.
- **Classification:** whether each dropped element is a required user outcome,
  an external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Calling a published location incidental does not
  bypass its contract owner: any still-published location needs that owner's
  decision. Only an evidenced never-published incidental choice, or an
  authorised revision, lets this branch proceed.
- **Affected consumers:** each known consumer that calls, constructs, imports
  or reads an element of the old location, and whether it can use the new
  location instead; or the finding that none is known, which does not retract
  the promise.
- **Authorising owner:** the party who owns the old location's published
  contract, and the recorded decision. The branch stays a proposal until that
  decision exists.
- **Alternatives that keep the promise:** keep the forwarder beside the new
  location, with each published guarantee about the old location still given,
  which is the first stopping state of the transition where the new
  location does not depend on the old, or leave the cycle as it is. Register
  these as alternatives before the revision is chosen.

## Result

**Contracts.** Each moved responsibility has one owner and one location. A
responsibility moved into an existing component belongs to that component by
step 2, or relates the two components and belongs to neither. An
extracted or escalated unit states its role and interface without naming its
users; an escalated unit depends on the components it relates, and neither
depends on it. The
dependency graph within the scope is acyclic, and each component can be built
and checked with only the units below it. A published old location stays
offered, unchanged for its operation and results, while it exists; removing it,
an escalated operation's old forms included, is a drop on its contract owner's
recorded authorisation.

**Preserved obligations.** Preserve every component's observable behaviour and
the moved responsibility's semantics, including any state it owns, and every
published old location while it exists. A published location removed, or a
published guarantee of it that a forwarder does not give, is not preserved; it
is dropped, as the last row says.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Hold the shared concept, rule or definition | Moved to its named owner, to the component chosen to hold it where it relates the components and belongs to neither, or to the extracted or escalated unit | Each edge of the old cycle traced to the new location; for a move into an existing component, step 2's record that the responsibility belongs to it or to neither |
| Keep the graph acyclic as the code changes | Introduced for the owners of the scope, where a dependency rule is recorded | A dependency check against the recorded rule on each change |
| Serve the moved responsibility to former local users | Moved to the new owner's interface | Behaviour comparison on the same inputs |
| Reach an escalated operation | Moved for each of its callers inside the change, who now depend on the escalated unit and, through it, on both components. The new dependency is on the escalated unit; a caller that reached one component already reached the other through the cycle, so its dependencies on the components are retained, not gained, and any other added dependency is whatever the before-and-after graph shows. A caller outside the change reaches the old operation until the last row's drop | Each caller's dependencies, listed before and after, with the added ones named rather than credited as isolation |
| Coordinate changes that still cross the old cycle | Retained where an edge still needs joint context; named, not removed | Record the edge and the change scenario that crosses it |
| Offer the published old location of a moved responsibility, and each old form of an escalated operation in a component | Where the forwarder or old operation stays beside the new location, unchanged for its operation and results while it exists. Where it is removed, or a published guarantee of it is no longer given, dropped on its contract owner's recorded authorisation with no preservation credit, whether or not a known consumer remains or every consumer has moved. Where the location was never published, nothing is dropped and the record says so | The published interface; the consumer inventory; the requirement record where a location or guarantee was dropped |

**Costs and failure modes.** Relocation and new indirection have costs, and
structures keep shifting after the move (DM C13). A pooled extraction conceals
the coupling. A responsibility that belongs to one component, moved into the
other because the graph is then acyclic, gives its new holder a second reason
to change: the graph improves, and a change to the decision it encodes now
lands in a component with another purpose. Removing a published old location
drops it, even where every consumer has moved or none is known, and a forwarder
does not carry every published guarantee of the location it stands in for.
Moving a responsibility
without its state creates a cross-owner invariant. Escalation changes the components' interfaces, since
the relating operation leaves them, and its callers gain a dependency on the
escalated unit while keeping, through it, their dependencies on both
components. The
survey reports that dependency rules survive in
writing but drift resumes once enforcement lapses (DM-A, walk-away table).

## Check and recovery

Check **preservation** by running each component's external operations on the
same inputs before and after every move, including the moved
responsibility's failure cases. These are proposed checks, not results.

Check **improvement** with a dependency analysis of the scope and one change
scenario that used to cross the cycle: does it now touch fewer components, and
can each component be built and checked alone? Falsifiers include:

- a cycle that reappears through configuration or runtime lookup;
- an extracted unit that changes with every user's change;
- an escalated operation that a component still offers once its removal is
  authorised or, where it was never published, once its callers have moved;
- a published old location, forwarder or escalated operation's old form
  removed, or a published guarantee of it dropped, with no requirement record
  because the forwarder's owner had confirmed that no consumer depended on it,
  every consumer had moved or none was known;
- an escalated unit that grows with every new operation mentioning both
  components;
- a scenario that still needs all the old components.

Uncovered: the owner of a responsibility moved into an existing component.
The Contracts say it belongs to that component, or relates the components and
belongs to neither. Step 2's record, made before the move, is the only check
of that, and it records the designer's judgement (the owner row). No
observation after the move is claimed to show that judgement wrong, and none
of the falsifiers above is claimed to. A change that alters the
responsibility after the move does not supply one, because assigning it to a
component is the same judgement. So this entry claims no check that catches a
responsibility that belongs to one component and was moved into the other on
a mistaken record.

**Verification benefit (conditional field).** The local property is the
behaviour of each component, and of any extracted unit, checked against only
the units below it. An escalated unit is checked against both components, and
properties that relate them, such as a conversion's round trip, remain joint
obligations over both. The contracts of those lower units remain composition
assumptions for the components above. Edges still named as needing joint
context remain joint obligations. No joint-extent counts or savings have been
measured for this invented case.

**Inverse/recovery.** Move the responsibility back behind the same external
interfaces; consumers still on the forwarding definition see the old operation and its results, less any published guarantee that the forwarder cannot give and the record dropped.
Recovery restores the cycle, and a published old location that was removed
returns only by a new decision of its contract owner; if the move was abandoned
because it concealed coupling, the regroup alternative is the next candidate,
not the old structure.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Invert a dependency](entry-invert-a-dependency.md) | One edge only points the wrong way; reversing it breaks the cycle without moving a responsibility |
| `alternative-to` | [Slice one unit into levels](entry-slice-into-levels.md) | Each component needs part of the other's service, and one can be sliced so the loop disappears |
| `alternative-to` | Baseline: leave as is | The cycle is benign within one layer, and its members always change together |
| `alternative-to` regroup | [Merge the components on the cycle into one current owner](entry-merge-units-that-change-together.md) | The cycle still demands joint context after any move, the only extraction available is a utility bucket, or the only placements that leave the graph acyclic move a responsibility that belongs to one component into the other |
| `inverse-of` | Move the responsibility back (named unlinked alternative) | The move did not remove the joint context; structural only |

## Evidence

**Origin.** Adapted from the combined research's C13 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Cycles can be broken by extracting what both depend on into a new package, or by inversion | DM C13 reports Martin 2000 (A): design-principle argument. |
| The same two remedies, in Martin's words | Martin: "Cycles can be broken in two ways. The first involves creating a new package, and the second makes use of the DIP and ISP." ("Granularity" and the 2000 paper, read in full by the register, which says in neither which holds the sentence). Via the catalogue-forces register, CF-50 (A). By our reading it is the statement DM C13 reports in the row above: a further reading of the same source, not a second one. Its second way names interface segregation beside inversion; that principle is the register's CF-41, since admitted as [giving each client group its own interface](entry-give-each-client-group-its-own-interface.md) |
| Dependencies between components must not form cycles, and the members of a cycle are one unit in effect | Martin's Acyclic Dependencies Principle: "The dependencies betwen packages must not form cycles." (the source's spelling). His observations: "They have to build their test suite with CommError, GUI, Comm, ModemControl, Analysis, and Database!", whose subject the register does not give, and of packages on a cycle, that they "must always be released at the same time. They have, in effect, become one large package." ("Granularity" and the 2000 paper; full access). Via the catalogue-forces register, CF-50 (A: the author's assertion, with no data). Supports the Entanglement's claim that none can be built, checked or released without the others, and the first signal. The principle names a criterion, not this move, and gives no alias |
| What a component needs to be compiled, linked or tested is a dependency, and the allowed ones must be acyclic | Lakos: "Allowed (explicitly stated) dependencies among physical aggregates must be acyclic.", and "An aggregate y Depends-On another aggregate x if any file in x is required in order to compile, link, or thoroughly test y." (CppCon 2016 slide 56; vol. I §2.2.24 and §2.3, which the register read in full; it locates neither sentence more closely). Via the catalogue-forces register, CF-50 (A; R for Bloomberg practice as reported). Supports the Contracts' acyclic graph, and the reading of a dependency in the first signal, the Contracts and the improvement check as what a component needs to be built and checked. By our reading a need that arises only in a component's checks is a dependency under those fields as they stand, so no condition is added |
| An acyclic graph reached by reassigning parts without regard to what they belong to is rejected, and what belongs together stays in one unit | Lakos: it would "suffice to mechanically repartition these components" only "If all that were needed was to have two libraries where the envelope of component dependencies across aggregates was acyclic", and he labels the result "Logical/physical incoherence (BAD IDEA)". His guideline: "Architecturally cohesive logical entities should be tightly encapsulated within physical ones." (same locators). Via the catalogue-forces register, CF-50 (A). Supports the route's rule that a responsibility belonging to one component is not moved into the other, the first precondition, the second near miss and the last contraindication. Lakos's units are libraries and the components in them. Reading his logical entity as the decision one component encodes is ours. He gives no test of when an entity is architecturally cohesive, so none is adopted: the rule binds a move into the other component, and an extraction, which his own demotion is, keeps this entry's coherent-role condition. The register describes his case, components repartitioned between two libraries, without reproducing it, so the near miss's case is invented |
| A cycle may be kept inside one unit | The register reports that Lakos lists "Cyclic Dependency" among four reasons to colocate two classes in one component, so that a cycle may live inside a component and never across components. The chapter that explains the four reasons was not read, and the register found no open text saying when to colocate and when to untangle. Via the catalogue-forces register, CF-50 (A; by name). Supports the regroup relation and the baseline as alternatives a source names, and gives neither a condition |
| Identify ownership first, then move shared responsibilities; moving everything into a shared utility bucket merely conceals coupling | DM C13 and the second survey's M11 report Shopify 2020 (R: a field report on an established system, not a controlled study). Both surveys cite the same report, so this row is correlated, not corroborated (DM §6.1). |
| Relocation, indirection and structural "jitter" are the costs; a cycle can still demand joint context | DM C13's cost column, from Martin and the second survey's agent-premise note; no measurement |
| Windows tolerated benign dependency cycles within a layer | DM C15, reporting Kim et al. 2014 (M) |
| The two new-unit directions are catalogued as a pair: demotion below the components, escalation above them | Lakos's Demotion, "Moving common functionality lower in the physical hierarchy.", and Escalation, "Moving mutually dependent functionality higher in the physical hierarchy." (CppCon 2016 slides 107–166 and summary slide 535; vol. I §2.4 sample; summary access). Via the catalogue-moves register, CM-50 (A). In the escalation example, two peer components each have a converting constructor from the other, and a utility component above both takes the conversions; in the demotion example, shared information moves into a component both depend on, and a back-pointer to the owner disappears. Supports the escalation and demotion techniques, the aliases and the relating-responsibility signal; moving to an existing owner comes from DM C13 |
| Placing a responsibility that relates both components in one of them adds a dependency, and escalation is preferred to it | Lakos, vol. I §2.4: "[Suboptimal] Arbitrarily choose one of the components to be at a higher-level and place the free operator there ... (thus introducing additional physical dependency for one of the components)". Via the catalogue-moves register, CM-50 (A). A preference, not a prohibition: the one-peer placement still breaks the cycle. Supports the owner precondition's escalation clause, the one-peer placement the route and Application step 3 name, and the forces sentence it is cited in |
| A known use: methods moved to break circular dependencies introduced a layer | OORP, Learn from the Past's known use: version history showed a maintainer "was moving these methods to break circular dependencies and was in fact introducing a layer." (DetailedModel L632; full access). Via the catalogue-moves register, CM-50 (A: one known use reported without outcome). Supports only that moves of this kind change the level structure and not only its edges |
| A mutual dependency between two contexts can be ended in three ways, which overlap this entry's move to one component, its extraction and its regroup under the entry's own conditions | Context Mapper's AR-9 Suspend Partnership has three modes. It merges the two contexts; or it extracts a new context for their commonalities, with an upstream-downstream relationship to each; or it replaces the partnership with one upstream-downstream relationship, for which "All parts which both contexts depend on are moved to the leading context. Thus, the dependency becomes unidirectional." (AR pages; Kapferer 2020 thesis; code; full access). Via the catalogue-moves register, CM-52 (A). By our mapping, the third mode is this entry's move to one component only where each shared part belongs to the leading context by Application step 2, the decision governing where purpose and decision differ, as in the positive case below. The source chooses the leading context by the upstream-downstream relationship and states no such condition. Moving every shared part to a leader chosen for the team relationship alone, where some part belongs to the other context, is not this entry's move and is not admitted here; treating the leader as every part's owner would broaden the predicate. That a part serves a purpose of the other context does not decide it, since a part both contexts depend on serves a purpose of both. A part that relates the two contexts and belongs to neither is not mapped: placed in one context it makes that context depend on the other, and the source's parts are ones both contexts depend on. The second mode is the extraction (demotion) only where the commonalities form a unit with a coherent role, the entry's own precondition; the first is the regroup relation. Context Mapper's code automates only the relationship change for the third mode (see "What each source preserves") |
| Moving the shared parts to one side can take influence from the other side's owner | The thesis on the third mode: "Note that this option may move responsibilities and reduce the influence of the new downstream team." Via the register, CM-52 (A). Supports the authority precondition that both owners accept the new placement |
| Coordination between teams motivates ending a mutual dependency | AR-9: "this requires a lot of coordination and communication between the teams and in some situations it might be beneficial to suspend such a partnership in order to increase team autonomy." Via the register, CM-52 (A). A second source for the agent premise's statement that team communication motivated the original work. It is not evidence that breaking a cycle pays |
| An extraction has a named inverse | Kapferer 2020 names "Inline Bounded Context to Partnership" as the inverse of Suspend Partnership's second mode, and does not implement it. Via the register, CM-52 and §4 (A). Supports the `inverse-of` row for an extraction |
| **Recorded, not adopted:** dropping an association end that one side no longer needs | Fowler, 1st ed., Change Bidirectional Association to Unidirectional: "You have a two-way association but one class no longer needs features from the other.", and its opposite by name, Change Unidirectional Association to Bidirectional (one-line summaries; 1st ed. ch. 3). Via the register, CM-52 and §4, which infers the pair from the names (A). Our reading: where nothing uses one direction, no responsibility moves, and removing the unused end needs no move from this catalogue; where the direction is used, what it serves is a responsibility this entry moves. No alias, since the name's trigger is that the direction is no longer needed |
| **Recorded, not adopted:** relabelling a relationship between contexts | Context Mapper's AR-10 Change Shared Kernel to Partnership and AR-11 Change Partnership to Shared Kernel invert each other and are "interchangeable without impacts to the structure of the decomposition." Via the register, CM-52 and §5.1. They change a relationship's type and no structure, so they support no claim here |
| **Recorded, not adopted:** escalating a heavy dependency that lies on no cycle | Lakos's Escalating Heavy-Weight Dependencies, in which business objects stop loading themselves and loader components above the business logic depend on the database (CppCon 2016 slide 847; summary access). Via the catalogue-moves register, CM-31. Our reading: it moves a dependency up to lighten the units below, but the route requires a cycle, so it supports no claim here |
| What the first signal, components that a dependency analysis shows to import each other, can be taken to show | Studies of cycles that a detector or a study counted, given as limits on that signal. By the reading of a dependency in the row above from Lakos, what a component needs in order to be built and checked, components on a cycle cannot be built or checked alone, so these studies count what the signal observes. **Prevalence** (the register's reports): one detector found cyclic dependencies in 101 of the 103 open-source projects that it analysed (Arcelli Fontana et al. 2019); package cycles take in three quarters of the files of one project and about two thirds of three others, and over ten thousand cross-module cycles were detected in each of three projects (Mo et al. 2019 and 2015). **Measured effect:** Oyetoyan et al. did not find that classes on a cycle change more often than others; they did find change more probable for classes on or beside a cycle, with class size not controlled. They report that a cycle's harm cannot be told from whether a supertype knows its subtype, or from where the cycle lies among the packages. Mo et al. 2019 rank the package cycle last of their six patterns by effect. Sas et al. 2022 report that most of the cycles in nine industrial systems overlap with a god component, with size not controlled, and claim no cause. The register proposes Oyetoyan et al.'s result as evidence that the cost shows in the units that depend on a cycle. It is consistent with the obligations row in which a caller that reached one component already reached the other through the cycle, and no more. **Judged:** no cycle was shown to a practitioner in either paper of Mo et al. Sas et al. report perceptions: in one study, small cycles seen as less of a problem and perhaps deliberate; in another, of 21 practitioners in three companies, cycles judged harmful by most, with one case in which a cycle kept a subset of packages from becoming a service of its own, since every package on the cycle had to go with it. That case is consistent with the Entanglement's statement that none of the components can be released without the others, and no more. **People:** in one detector's validation, volunteers found only cycles of two classes or components, where the tool reported longer ones. **Agreement:** Azadi et al. say that tools detect a cycle consistently, from their knowledge of the tools and with no run; that is agreement on presence. **Service scale** (the register's reports): two studies found no cycle between services in their samples, and three language models scored no precision and no recall on such cycles against a benchmark's labels. Taken together, the signal by itself shows little of harm: one detector found a cycle in nearly every project that it analysed, and the one study of change found a raised probability for the classes on and beside a cycle, with size not controlled. The route asks for more than the signal does, a dependency that obstructs a boundary between candidate components. The Signals field is unchanged. Via the catalogue-smells register, CS-50 and §4 (A; M for Mo et al., by the record's grading; the other studies as its §4 describes them). The evidence register's disposition for CS-50 has the quotations, the samples and the judges |
| What the smell catalogues say of remedies for a cycle. **Recorded, not adopted:** a cycle that a pattern or the language makes, and a pair used as one concept, as near misses; a gateway as a remedy | The catalogue-smells register's CS-50 files the smell catalogues' dependency cycle as a duplicate of this entry's signals, and proposes near misses. **Remedies.** A detector paper's remedy for a cycle between classes, to move members of one class to another, is consistent with the mechanism, and no more: it names no owner, and the route refuses a move into the other component that is made because the graph is then acyclic. Tighilt et al.'s remedy for a cycle between services, to merge services that depend strongly on each other, is consistent with the regroup relation as an alternative that a source names, and no more: the record does not say what strong dependence is, and it is none of that relation's three conditions. A gateway, which Taibi et al. name as a remedy for a cycle of calls between services, is credited to no field: this entry has no intermediary, and the record does not say what a gateway does to the cycle. At the scale of services the sources name a merge and a gateway, and give no condition for choosing between them; the move is named for classes and for packages. **A cycle inside one unit.** Two sources say that a cycle within a package matters less than one between packages, and that cycles differ in the harm they do. They are recorded in the evidence register and cited for no field here: neither has a case, and they fit as well the fields in which [slicing into levels](entry-slice-into-levels.md) and [giving peers a higher-level owner](entry-give-peers-a-higher-level-owner.md) leave a cycle inside one unit. **What is not adopted.** Mo et al. and Arcelli Fontana et al. 2016 name a visitor with what it visits, and a nested class with its enclosing class, as cycles that a pattern or the language makes. Neither is adopted as a near miss. No clause of the route denies either. Mo et al. say that the pattern entails the cycle, and the route does not ask that the pattern be kept. The ground for keeping a visitor, changes that add operations over a structure that stays the same, is a fact that [placing a responsibility with the data it uses](entry-place-a-responsibility-with-the-data-it-uses.md) reads and this route does not, and the fact that the sources do give, why the cycle exists, is one that no clause reads. For a nested class the record has no case in which the two classes were candidate components. A pair of classes designed and used as one concept is known from course notes alone, and is nearest the fact that the contrast already tests. A cycle between services that a flow needs is recorded in [slicing into levels](entry-slice-into-levels.md). **The fields that already leave a cycle as it is**, in the entry's order: the report, in the fourth contraindication, of benign cycles within a layer; Application step 5, which records any edge that still needs joint context; the Transition, in which the cycle stays until an escalated operation's old forms are removed; the retained obligation to coordinate changes that still cross the old cycle; the Verification benefit's joint obligations for such edges; the baseline relation; the Evidence rows on a cycle kept inside one unit and on benign cycles within a layer; and the contrast. **The fields that decline this move and point to another move or another kind:** the route's rule for a responsibility that belongs to one component; the Boundary effect's regroup; the cells of the owner, coherent-role, preservation and scope preconditions; the five contraindications, the fourth for its merge; the second near miss; the inversion in Application step 3; the regroup in the recovery; and the alternatives in Relations other than the baseline. **The fields that count a cost of the move:** the Authority row, for owners who must accept the placement and a published location that stays offered until a recorded decision drops it; the first near miss, for a pooled unit; the Forces; the Transition's forwarders; the introduced obligations, to keep the graph acyclic and, for an escalated operation, a dependency on the escalated unit; the Costs and failure modes; the falsifiers of the improvement check; and the Evidence rows on relocation and indirection, on a one-peer placement and on influence taken from an owner. Not listed: the uncovered owner in Check and recovery, which limits a check; the inverse, which undoes the move; and the Agent premise, which weighs motives. None of the listed fields names a pattern, a language or a flow as its ground. Via the catalogue-smells register, CS-50 (A; M for Mo et al., Taibi et al. and Tighilt et al., by the record's grading). The evidence register's disposition for CS-50 has the quotations and the tests |
| What the smell catalogues say of a supertype that refers to its subtype. **Recorded, not adopted:** a supertype that names a default subtype, as a near miss | The catalogue-smells register's CS-51 files a supertype that refers to one of its subtypes as a specialisation of [inverting a dependency](entry-invert-a-dependency.md) and of this entry. The two types lie on a cycle, which is what the first signal observes. The design-smell article's definition is cited in the inversion entry and credited to no field here: it does not show that the cycle obstructs a boundary or runs through a responsibility whose owner can be named. **Remedies.** Mo et al. move code from the child to the parent (the register's report). That is consistent with the mechanism, and no more: it names no owner, and by Application step 2 the parent would have to own what moves. A detector paper's remedy, to merge the subtype and the supertype into one type in some cases, is consistent with the regroup relation as an alternative that a source names, and no more: it states no condition. **The near miss.** By the register's account, Arcelli Fontana et al. 2016 favour leaving a supertype that names its default implementation; the record does not reproduce their case. It is not adopted as a near miss. No clause of the route denies the case: the owner row would ask whose decision the choice of the default is, and the record does not say. The source's fact, how often the default is used, is one that no clause reads. The row above lists the fields that already leave a cycle as it is. Via the catalogue-smells register, CS-51 (A; M for Mo et al.). The evidence register's disposition for CS-51 has the quotations and the tests |
| The owner precondition's escalation clause, the no-internal-use condition, the forwarder scope, the escalation transition, obligations and costs, and the escalation case | New synthesis from those sources |
| Rules survive in writing, but drift resumes when enforcement lapses | DM-A's walk-away table, citing Martin's "jitter" and structural linters; argument and report |
| The coherent-role condition, the utility-bucket near miss and the `yes` routing answer | New synthesis from the sources' failure statement |
| The owner rule's wording, the decision governing where purpose and decision differ, the change evidence for it and its standing as the designer's judgement, the second near miss and its case, the last contraindication's alternatives, the regroup row's third condition, the contract clause, the obligation check, the cost, and the statement that the owner of a responsibility moved into an existing component is uncovered after the move | New synthesis from Lakos's rejection and guideline and from Application step 2, which named the owner by purpose or decision before revision 4. No source read gives a test of a placement after the move, for an owned responsibility or for one that belongs to neither, so the entry states none. It adopts no test of how a change is assigned to a component either: that assignment is our synthesis and is left as a judgement |
| The requirement trigger on publication of the moved responsibility's old location, not on the consumer inventory; the Transition's end condition, which says when the owner may remove the forwarder and not whether a record is owed; Application step 6; the Authority row, obligation row, cost, falsifier and recovery that carry the same test | New synthesis from the guide's Conditional fields rule and the classification record `requirement-branch-publication-scoping-k223`; no source read gives a test of when a published location may be dropped, and no quotation is added |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.2, rows C13 and C15, and §6.1's
correlation table; the underlying survey
`docs/research/decomposition-moves-a.md` rows 13 and 15, its dependencies
paragraph quoting Martin 2000, and its walk-away table; and
`docs/research/decomposition-moves-b.md` row M11 and its Shopify paragraph.
Access here is survey-mediated, not a fresh primary-source read. No primary
text is quoted beyond the survey's terms "jitter" and "shared utility bucket",
and no permission to reproduce primary prose, code or figures is inferred from
survey access.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-50,
CM-31's Lakos row, §1 (access and licences), §4 (inverse pairs) and §8.1. Its
access was summary for Lakos's CppCon 2016 slides and the vol. I sample, and
full for OORP from its LaTeX sources. The quotations and locators are the
register's, which it checked against its saved source texts. The slides permit
adaptation with attribution, but nothing here adapts them; the book is
summarise-only, and OORP is CC BY-SA 3.0, so it is briefly quoted and not
adapted. The register finds no named inverse and reads the two as paired
definitions in opposite directions; it leaves the transition, the invariant
and the near miss empty.

The later merge of CM-52 used the register's CM-52, §4 (inverse pairs) and
§5.1 (the relabel rows). Its access was full for Context Mapper's AR pages,
Kapferer's 2020 thesis and the tool's code, and one-line summaries for
Fowler's first edition. Context Mapper's documentation is MIT and adaptable
with attribution, but nothing here adapts it; Fowler is summarise-only. The
register leaves the transition, and any invariant beyond model validity,
empty.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-50,
§1 (access and licences) and §8.1. Its access was full for Martin's postings
and for Lakos's vol. I §2.2.24 and §2.3, and summary for his CppCon 2016
slides. The quotations and locators are the register's, which it checked
against its saved source texts. Martin's postings and Lakos's book are
summarise-only; the slides permit adaptation with attribution; nothing here
adapts their wording. The register leaves evidence of effect empty. It lists
Parnas's two papers, Wirfs-Brock's single-domain guideline, Riel's heuristics
and Moseley & Marks's reference figure as sources of the candidate; the
evidence register's CF-50 row says where each went, and none supports a field
here.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-50
and CS-51, with its §1 (access and licences), §4.2 to §4.6, §4.9 to §4.11 and
§8.3. Nothing is quoted here. The register's access is as the records' Sources
lines give it: full for the papers of Mo et al., Azadi et al., Taibi et al.
and Tighilt et al., and summary or thinner for most of the rest. The studies
are as its §4 gives them, each with its sample and its limits. Taibi et al.'s
author version, the service-based repository and the taxonomy steward's own
wording permit adaptation under their licences, and the other sources are
summarise-only; nothing here adapts any wording. The records' names, such as
Cyclic Dependency, Package Cycle and Cyclic Hierarchy, name a situation and
give no alias. Both records' Kinds lines give `dependency-tangle`, this
entry's route, and no route is added. The register leaves the effect of
breaking a cycle empty.

**What each source preserves.** Martin's principles and the Shopify report, as
the surveys give them, state no refactoring invariant. The register records
none for Lakos's techniques (CM-50's invariant is empty), and OORP's known use
is an observation of history. A Context Mapper refactoring keeps only a valid
model (register §8.1). For Suspend Partnership's third mode, the code only
replaces the relationship. It does not automate the move of the shared parts
that the page describes (register CM-52, the pass's reading of the code), so
the tool guarantees the relabelled model and not the moved responsibilities.
Fowler's first-edition pair is known here only by its summaries. The
catalogue-forces register's CF-50 adds criteria: they judge a structure and
preserve nothing. This entry's preservation preconditions are its own
(catalogue-moves register §8.1).
The catalogue-smells register's records for CS-50 and CS-51 describe a smell,
report studies of it and name remedies, and state no preserved property.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The source-reported field experience remains source evidence
only.

**Admission record.** Revision 1's author and admitter was the commissioned
seed session `seed-dependency-tangle-k143`. Revision 2's author and admitter
was `dependency-shape-merges-k212`, a catalogue-moves admission leaf.
Revision 3's author and admitter was `dependency-shape-merges-k216`,
integrating the review `dependency-shape-merges-k215`. Revision 4's author and
admitter was `forces-dependency-shape-k267`, a catalogue-forces admission
leaf. Revision 5's author and admitter was `forces-dependency-shape-k278`,
integrating the review `forces-dependency-shape-k277`. Revision 6's author and
admitter was `cycle-move-falsifier-k281`, repairing finding F1 of the review
`forces-dependency-shape-k279`. Revision 7's author is
`cycle-move-owner-evidence-k284`, taking up what the review
`cycle-move-falsifier-k282` and its integration left unrepaired. Admitter:
the same session, acting under the repository owner's commission for the
catalogue's admission leaves (`catalogue-breadth-k20`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read against the entry
form; the `yes` answer still follows because the predicate requires a cycle
for each technique, escalation included; the utility-bucket near miss tests a
new unit's coherence (quality), and the second near miss tests the owner row
for a move into the other component (well-formedness), each distinct from the
contrast's condition that the components always change together. The owner
rule binds a responsibility that belongs to one component. One that relates
the two and belongs to neither may still be placed in one of them, as
revisions 2 and 3 allowed, and extraction and escalation keep the
coherent-role condition. For revision 5 each restatement of the owner rule
was read for that scope: the route, the first precondition, Application step
3, the contraindication, the regroup row, the Contracts, the obligation row,
the cost and the falsifier. The route and step 3 now name the one-peer
placement, which before they left to the first precondition. For revision 6
the falsifier for a move into an existing component was read against each of
those restatements and Application step 2, and worked through both near
misses, the three invented cases and the one-peer placement under a record
that holds only the other component's changes. Revision 6 left the owner
rule and every restatement of it as revision 5 had them. For revision 7 that
falsifier is withdrawn, and the owner row and step 2 say that assigning a
change to a component is the designer's judgement. The withdrawal was read
against the schema's Check and recovery row, which asks for the observations
that would falsify the claimed result and for the uncovered cases: the other
falsifiers remain, and the owner of a responsibility moved into an existing
component is stated as uncovered. The result was read against each
restatement of the owner rule: the route, the first precondition,
Application steps 2 and 3, the contraindication, the regroup row, the
Contracts, the obligation row, the cost, both near misses and the three
invented cases. No verdict the entry gives changes. The evidence register
holds the record.

Author and admitter of revision 8:
`publication-scoping-facade-retirement-b-k546`, acting under the repository
owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`), as the repair of
`requirement-branch-publication-scoping-k223`. Independence is again
**self-admitted**: the author and the admitter are one session, so admission
supplies no independent support. The whole entry was read against the entry
form. The route, its `yes` answer, both near misses and the contrast are
unchanged. `requirement` is triggered by the branch that stops a component or
unit offering a published old location, by publication and not by the
consumer inventory, and each published element of that location is qualified
separately, so a retained forwarder does not exempt a published guarantee that
it cannot give.

**Revision record.** Substantive revision 8 repairs the publication scoping
(`requirement-branch-publication-scoping-k223`, its classification record
`docs/catalogue-evidence/requirement-branch-publication-scoping-k223.md`). The
entry declared no `requirement` field, though its Transition removed the
published old location once the forwarder's owner had confirmed that no
consumer depended on it, or after consumers had moved, which drops a published
location on an inventory basis. It now declares the field, scoped to the
branch that stops a component or unit offering a published old location, an
escalated operation's old forms included, and to a published guarantee that a
retained forwarder does not give. A new Application step 6, the Transition's
end condition, the Authority row, the Preservation row's escalation clause, the
Contracts, a new obligation row, the costs, the falsifiers, the recovery and
the cases state the same test: publication of the location triggers the record,
whoever has moved, and the forwarder owner's confirmation says only when the
owner may remove it. A location that was never published needs only the
finding. The route, the routing answer, the preconditions other than the
Authority row and the Preservation row's escalation clause, the contraindications, both near misses and the
contrast are unchanged. Editorial notes below that call revision 7 or its
admission current describe the text before this revision; revision 8's
admission is current, and no exposure carries, since revision 7 had no
recorded application. Revision 7 follows.
Substantive revision 7. Revision 1 named two techniques,
moving a responsibility to its owner and extracting it into a unit both depend
on. Revision 2 merges the catalogue-moves register's CM-50: Lakos's demotion is
that extraction and becomes an alias, and his escalation, into a new unit above
both components, becomes the third technique, available only where neither
component uses the relating operation itself: in the predicate, the owner,
coherence and preservation preconditions, a signal, the Application, the
transition (no forwarder in a component), the contracts, one obligation row,
the costs, the verification benefit and two falsifiers. Revision 2 also
narrows revision 1's forwarding stopping state to moves whose new location
does not depend on the old one, since a forwarder otherwise keeps the cycle.
An in-session adversarial read of the draft found both the internal-use and
the forwarder gaps. The route, routing answer, near miss and contrast are
unchanged. Revision 3 corrects revision 2's obligation row for an escalated
operation, which counted a caller of one component as gaining a dependency on
the other: through the cycle it already depended on both, so the only
dependency escalation adds is on the escalated unit, and any other must be
shown by the before-and-after graph; the costs sentence and the escalation
case say the same. Revision 3 changes nothing else. Revision 4 merges the
catalogue-forces register's CF-50. Revision 3's route asked that the
responsibility's owner can be named and defined the owner only in Application
step 2, as the component whose purpose it serves or whose decision it
encodes, so a reader of the route could take any component that leaves the
graph acyclic for the owner. The route, the first precondition and step 2 now
state the definition, let the decision govern where purpose and decision
point at different components, ask for the changes that alter the
responsibility as its evidence, and forbid moving a responsibility that
belongs to one component into the other. A second near miss, a
contraindication, a third condition on the regroup row, a contract clause, an
obligation check, a cost, a falsifier, a Forces sentence and an Agent premise
sentence go with them. A responsibility that relates the components and
belongs to neither may still be placed in one of them. The techniques, the
routing answer, the coherent-role condition, the first near miss, the
contrast, the transition and the aliases are unchanged. An in-session
adversarial read of the draft found that its owner clause forbade that
one-peer placement, did not deny its own near miss, and recommended a remedy
with the cost of the move it rejected. Revision 5 integrates the review
`forces-dependency-shape-k277`. Revision 4's falsifier for a move into an
existing component fired on one change for the reasons of the component the
responsibility left. Read on one change scenario it rejected a relating
responsibility that belongs to neither component and is placed in one of
them, a placement the first precondition and the Contracts permit (F1). The
falsifier now fires only where every change, recorded or foreseen, is another
component's reason and none is the new holder's, whatever owner step 2
recorded. No failure criterion of its own is added for the one-peer
placement: its cost is the dependency the owner precondition already names.
The route and Application step 3 listed a move to the owner, an extraction
and an escalation, and left that placement to the first precondition; both
now name it, as a move into an existing component, and the obligation row
names its destination. The first precondition said every responsibility on a
cycle is used by the other component, which the escalation case contradicts;
it now speaks of one the other component uses. The CM-52 evidence row still
tested the leading context by purpose or decision with no tie-break, and
rejected the remainder by a part's serving the other context's purpose,
which is true of every part both contexts depend on. It now tests the leader
by step 2 with the decision governing, rejects on belonging, and leaves a
relating part that belongs to neither unmapped (F2). An in-session
adversarial read of the first integration draft found that its falsifier
turned on the owner the designer recorded and had no quantifier, and that
its CM-52 mapping placed a relating part with the leader, which would keep
the cycle. The techniques, the routing answer, the other preconditions, both
near misses, the contrast, the transition and the aliases are unchanged.
Revision 6 repairs finding F1 of the review `forces-dependency-shape-k279`.
Revision 5's falsifier counted every change by the component whose reason it
is. A relating responsibility that belongs to neither component and is placed
in one of them met it wherever the record held only the other component's
changes, though the route, the first precondition and the Contracts permit
that placement. No count of changes by whose reasons they are separates that
placement from another component's decision moved into the wrong component.
The falsifier now counts only a change that revises the responsibility, with
nothing else that a component holds having required it, and is met where at
least one revision is another component's reason and none is the new
holder's. A change that follows a change to something else is counted
neither against a placement nor for it. The falsifier names the cases it
does not cover, counts the changes step 2 recorded before the move, which
revision 5's wording left out, and no longer names its exception by a label
alone. The improvement check's falsifiers are set out as a list. The
distinction between a revision and a change that follows another is
synthesis, and no failure criterion of its own is added for the one-peer
placement. The owner rule and each restatement of it, the techniques, the
routing answer, the preconditions, both near misses, the contrast, the
transition and the aliases are unchanged. Revision 7 withdraws that
falsifier. The review `cycle-move-falsifier-k282` found that revision 6's two
kinds of change do not cover an edit that follows nothing, such as an
optimisation or a corrected fault asked for by the other component, so the
one-peer placement could meet the falsifier again (F1). Its integration,
`cycle-move-falsifier-k283`, recorded three more faults in a term the
falsifier took from the owner rule, the component whose reason a change is.
A component that only uses the responsibility may ask for a change to it. A
cause outside the components is no component's until the designer assigns
it. One revision foreseen for the holder's reasons kept the falsifier from
being met for good. The falsifier counted changes by step 2's own judgement,
so it could not test that judgement. The improvement check keeps its other
falsifiers and states the owner of a responsibility moved into an existing
component as uncovered: step 2's record is its only check, and no
observation after the move is claimed. The first precondition and step 2 now say that assigning a change to
a component is the designer's judgement, and ask for its grounds. An
observation for the owner rule was tried and not adopted: reading a change's
reason from what else the same recorded change alters, and in which
component. It gives one verdict to a conversion placed in one of the types
it converts between and to another component's decision moved into the wrong
component, and for two responsibilities moved together each vouches for the
other. The verdicts the owner rule gives, the techniques, the routing
answer, the other preconditions, both near misses, the contrast, the
transition, the aliases and the remaining falsifiers are unchanged. No
revision had a recorded application, so no exposure is carried; revision 7
is untested. An
editorial change by `seed-merge-moves-k166` to revision 1 linked the
now-admitted merge-units-that-change-together (DM C66) regroup alternative in
Relations. An editorial change by `dependency-shape-direction-and-paths-k214`
to revision 3 merged the catalogue-moves register's CM-52 as evidence, with no
alias and no added route. It mapped Context Mapper's Suspend Partnership onto
the entry's techniques and regroup, added its trade-off, motive and
unimplemented inverse, and recorded without adopting them Fowler's association
pair and Context Mapper's relabels. It also stated in "What each source
preserves" what Context Mapper preserves, and the code discrepancy. No claim
changed. An editorial correction by `dependency-shape-direction-and-paths-k218`,
integrating review `dependency-shape-direction-and-paths-k217` F2, narrowed
that mapping: the third mode overlaps the move to one component only where the
leading context is each shared part's owner by step 2, and the second overlaps
the extraction only where the commonalities have a coherent role. The remainder
of the third mode is recorded as not admitted. No claim changed. An editorial
change by `cycle-move-owner-evidence-k286` to revision 7, integrating review
`cycle-move-owner-evidence-k285` F1, gave the invented positive case the
record that the first precondition and Application step 2 ask for: one
foreseen change for the borrowing limit and one for the loan list, the
component each is assigned to, and the grounds. The case had named none. It
also names the two responsibilities where it said "both". The case's
placements and verdict are as they were. No claim changed. An editorial
change by `forces-client-interfaces-k271` linked the now-admitted entry for
interface segregation (the catalogue-forces register's CF-41) in the evidence
row that quotes Martin's two ways of breaking a cycle. No claim changed.
An editorial change by `smells-cycles-and-direction-k330` to revision 7 merged
the catalogue-smells register's CS-50 and CS-51 as evidence, with no alias,
signal, near miss, contraindication, cost, route or relation. Studies of
cycles that detectors count are recorded beside the first signal, as limits on
what it shows. A cycle that a pattern or the language makes, a pair used as
one concept and a supertype that names a default subtype are recorded as not
adopted as near misses, with three lists of the fields that already leave a
cycle as it is, decline the move or count a cost of it. A sentence in the
Agent premise reports one preprint on language models and cycles between
services. No claim changed.
Consumers identify this text by its enclosing VCS commit or export digest.

**Agent premise.** The second survey records that team communication
motivated the original work, so agents change that cost, but a cycle can still
demand joint context (DM C13). Whether an agent's ability to hold both sides
of a cycle in one context makes breaking it less valuable, or whether the joint
context itself is the cost the agent pays, is a hypothesis for the trials.
Cheap relocation does not make a utility bucket coherent. An agent asked to
make a dependency check pass can find the placement that satisfies it; whether
agents pick a destination for the graph more readily than people do is a
hypothesis for the trials. A passing check does not make a destination an
owner.
One preprint reports that three language models, asked to find cycles of
dependencies between services in labelled systems, scored no precision and no
recall (De Luca et al., via the catalogue-smells register, CS-50 and §8.3; the
labels are a benchmark's, which the register did not read). The first signal
and Application step 1 take the cycle from a dependency analysis. That an
agent should compute a cycle and not read it off the code is the register's
inference, and a hypothesis for the trials.

## Examples

**Invented positive case.** A library-lending system's loans component
imports the members component to check borrowing limits, and members imports
loans to show each member's current loans. The borrowing limit is a lending
rule that members holds only because the membership tier lives there, and the
member's loan list is a lending view. For step 2 the designer records what
alters each, and the grounds. The change foreseen for the limit is a revision
of lending policy, such as how many items a tier may borrow at once. The
designer assigns it to loans, on the grounds that the same policy sets the
loan periods and renewal rules loans already holds. The change foreseen for
the loan list is to what counts as a current loan, such as whether an item
returned and not yet checked in is still listed. Members would be the one to
ask for it, since the list sits in its interface. The designer assigns it to
loans all the same, on the grounds that the same decision says when a loan's
overdue charges stop, which loans holds. Each assignment is a judgement, and
a reader of the record can dispute it. Move the limit and the list to loans,
which reads the tier through members' interface; members no longer imports
loans, so the graph runs one way. Re-run the dependency analysis and compare
borrowing outcomes and loan lists on recorded requests. None of these tests
the assignments: the owner is uncovered after the move (Check and recovery).
Loans still reads the tier through members, so members cannot keep a
forwarder, and removing the limit check and the loan list from members is a
drop wherever either was published beyond this change: it waits for the
requirement record, whether or not a known consumer remains. Where neither was
published, the record states that finding.

**Invented contrast.** A parser and its tokenizer, in one package maintained
by one person, call each other for nested expressions and are always released
together. Breaking the cycle would add an interface and move no decision
anyone changes separately. Unlike the near miss's incoherent extraction, this
tests whether the components ever change apart: they do not. Leave the cycle
inside the package, or record the pair as one unit.

**Invented escalation case.** A units library's metric-length type constructs
from its imperial-length type and the imperial type from the metric one, so
each includes the other. Neither type uses the conversions itself; callers
only convert at the edges. Putting both conversions in the metric type would
break the cycle too, but would give the metric type a dependency on the
imperial type it does not otherwise need. The designer escalates both
conversions into a length-conversion unit above the two types, whose role is
converting between length systems; neither type then includes the other or
the converter, and each caller that converts now depends on the converter and
through it on both types, as it already did through the cycle. Callers
of the old constructors move to the converter before the constructors are
removed, since a forwarding constructor left in either type would include the
converter, and through it the other type. The constructors are public, so
removing them drops them whoever has moved, and the removal waits for the
requirement record.
