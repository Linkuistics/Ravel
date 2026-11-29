---
id: restrict-dependencies-to-declared-paths
substantive-revision: 3
title: Restrict dependencies to declared paths (restrict communication paths)
kind: redraw
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [restrict communication paths, restrict dependencies]
conditional: [transition, checkability]
---

# Restrict dependencies to declared paths

Adapted from candidate CM-59 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository). The register
read Bachmann, Bass & Nord's *Modifiability Tactics* (SEI) in full. It read
Bass, Clements & Kazman's tactic list in *Software Architecture in Practice*
(SAIP) through the authors' slides, and Zimmermann's architectural
refactorings by name only. All three are summarise-only, so this entry
summarises them and quotes only the register. The enforcement and agent
evidence comes from the decomposition-moves survey (DM-A:
`docs/research/decomposition-moves-a.md`). The cases below are invented. They
are not executions or results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules that this entry answers
to.

A scope's units have a stated or intended arrangement: levels, or groups with
the units each may use. A lower unit owns its interface under a stated
contract. At least one unit above it, the bypassing unit, uses that interface
directly, although another unit it already uses, its neighbour, also uses the
lower unit and could serve it. The dependency points in the permitted
direction and closes no cycle. What it gets wrong is its shape, the units it
passes through: every change to the lower unit's interface reaches the
bypassing unit as well as the neighbour. The move writes down which units each
unit may use. It routes each use outside that declaration through the
neighbour, which serves the need in its own terms. It then checks the
declaration on every change.

SEI names the tactic Restrict Communication Paths: "remove a dependency caused
by communication needs and then funnel this communication through an
intermediary." It defines the tactic as "A special case of using an
intermediary" (§6.3.4, via the register, CM-59). SAIP's Restrict Dependencies
"restricts the modules which a given module interacts with or depends on."
(3rd-ed. slides, via the register). Requiring that the intermediary be an
existing unit with a role of its own is this entry's narrowing, not SEI's.

The move removes no published outcome. Each unit's published interface keeps
its consumers, and the declaration does not govern consumers outside the
change.

## Selection

**Entanglement.** An invented ticket-booking system has four levels: web
handlers, a booking service, a persistence gateway and a database driver.
Every handler uses the booking service. The service reads seat maps from the
gateway to compute holds and prices. Three handlers also import the gateway
directly, to draw a seating plan with sold seats marked. When the gateway's
seat-map query changed for a new venue schema, the booking service and all
three handlers changed. Four units know the gateway's seat-map interface, and
the service, which already stands between the handlers and the gateway,
cannot shield them.

### Route: shared-decision

**Choose when:** Within a named scope whose units have a stated or intended
arrangement, at least one named unit (the bypassing unit) uses a lower unit's
published interface directly, and not by obtaining the lower unit from another
unit's accessor. Another unit in the scope (the neighbour) that the bypassing
unit already uses, or is meant to use, itself uses the lower unit. The
dependency points in the permitted direction and lies on no cycle. The lower
unit already owns its interface under a stated contract, and the move leaves
that interface as it is: it changes which units use it, not what it exposes.
The neighbour has a role of its own and can serve the bypassing unit's need in
its own terms, without exposing the lower unit's types. At least one recorded
or named change to the lower unit's interface reaches the bypassing unit. The
bypassing unit can reach the need through the neighbour within its latency
and availability bounds. And the units each unit may use can be written as a
rule that a dependency check tests. Check [the preconditions](#conditions),
especially the no-cycle, own-terms and own-role conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The mechanism, the reduction of communication paths and the inverse's
coupling cost come from SEI, via the catalogue-moves register (CM-59). The
restriction of each module's dependencies comes from SAIP. The rest is our
synthesis:

- the narrowing to an existing neighbour;
- the no-navigation, no-cycle, owned-and-unchanged-interface, own-terms and
  own-role conditions;
- the change-scenario and bounds conditions.

The checked rule applies DM-A's walk-away finding that written dependency
rules drift once nothing enforces them.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The affected parties are the bypassing
units the move will reroute. The unit they consult is the neighbour, which
holds on their behalf the knowledge of how to use the lower unit's interface.
Calling the neighbour's operation for the need is that consultation, so the
move needs `yes`. `no` arises where the hop through the neighbour breaks a
bypassing unit's bound. That unit keeps its direct use as a recorded
exception, and is listed as still knowing the lower interface. The answer does
not tell this move from its inverse, relaxing the paths, where the relaxation
is chosen because the neighbour would only forward. The own-role condition in
the predicate tells them apart.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates reaching the lower unit from each bypassing
unit. Before, the bypassing unit both uses the lower unit's interface and does
its own work. Afterwards, the neighbour uses the lower unit's interface for
it, and the bypassing unit asks the neighbour. A responsibility under one
owner is separated across two, so the current-unit regroup alternative is
owed. The groupings searched are these:

- **Nominated regroup:** join the bypassing unit and its neighbour into one
  unit. The knowledge of the lower interface then sits with one owner, and no
  use crosses a level.
- **Recorded, not nominated:** joining the neighbour and the lower unit into
  one unit. It leaves the bypassing unit still knowing the lower interface,
  so it does not discharge the shared knowledge.
- **Recorded, not nominated:** joining the bypassing unit and the lower unit.
  It gives the lower unit the upper unit's concerns and leaves the
  neighbour's use unchanged.
- **Unsearched:** groupings beyond these three units.

See [Relations](#relations).

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: a change to a lower unit's interface changes units two or
  more levels above it, as well as the unit directly above it.
- `shared-decision`: a dependency analysis shows edges that skip a level of a
  layering that the design documents or the team describe.
- `shared-decision`: the units permitted to use a lower unit are written
  nowhere, or are written but not checked, and new direct uses keep appearing.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The bypassing unit uses the lower unit's interface directly, not by obtaining the lower unit from the neighbour's accessor | Well-formedness | Trace how the bypassing unit reaches the lower unit. A unit that asks the neighbour for the lower unit and then calls it navigates; that is [hiding a delegate behind its server](entry-hide-a-delegate-behind-its-server.md) |
| The dependency lies on no cycle | Well-formedness | Trace the scoped dependency path, including hidden inputs such as configuration, runtime lookup and reflection, and show no path back from the lower unit to the bypassing unit. A cycle goes to `dependency-tangle`'s `yes` stream first |
| The lower unit owns its interface under a stated contract, and the move leaves it unchanged | Well-formedness | Point to the contract, as text or tests. Where several units instead encode copies of one decision and no unit holds it, gather it first: [hide a changeable decision](entry-hide-a-changeable-decision.md). An owned interface does not exclude hiding: where it exposes a changeable decision that the bypassing units encode, see the contraindications |
| The neighbour has a role of its own and serves the need in its own terms | Well-formedness | Write the operation the neighbour offers and its result type, stated in the neighbour's vocabulary: a seating plan, not the gateway's seat-map row. An operation that returns or accepts the lower unit's own types keeps the bypassing unit dependent on the lower unit through the neighbour, and the declaration is then nominal. Restate the need first, or the move does not apply |
| The neighbour is not reduced to forwarding | Quality | Count the neighbour's operations that only forward to the lower unit, before and after. Where the new operations would copy the lower unit's interface one for one, they add no abstraction, and this is the inverse's case: relax the path, or join the bypassing unit and the neighbour (the regroup) |
| A change to the lower unit's interface reaches the bypassing unit | Quality | Name a recorded or foreseen change and the units it touches before and after. A lower interface that has not changed, with one bypassing user, gains little from the rule. An unsupported prediction makes this a probe candidate |
| The bypassing unit can reach the need through the neighbour within its latency and availability bounds | Well-formedness | State the bound and the cost of the hop, and whether the neighbour is available whenever the lower unit is. In one process the hop is usually a call; across processes it is another exchange. This is the route's `yes` answer. Where a unit's bound fails, it keeps its direct use as a recorded exception. Alternatively, [fuse the path's implementation](entry-collapse-layers-in-the-implementation.md) while keeping the declaration |
| Rerouting preserves each bypassing unit's observable behaviour, including failures | Preservation | Compare each bypassing unit's results and failures through the neighbour with those through the direct use, on the same inputs. A neighbour that caches, filters or translates failures changes what the unit observes |
| The declaration can be checked, and the forms of use it cannot see are named | Well-formedness | Name the check (a build rule, a structural test or a linter) and the forms of use it sees. One first-hand record found that packages with zero violations "may actually crash with name errors when its code is executed" (Shopify, via DM-A §4.5). The survey states no mechanism. By our reading, runtime lookup, reflection and loading by name are forms a static check can miss. Name each such form, or record it as an unchecked path |
| The declaration's owner is named, and the scope's owners accept it | Authority | Name who owns the rule, who may add an exception and who owns each unit. The declaration governs units inside the change only. Where consumers outside the change use the lower unit directly, its published interface keeps them. Declaring that they may not is a change to that interface's promise, and belongs to [deprecation with enforcement](entry-deprecate-with-enforcement.md), not to this move |

**Contraindications and alternatives.**

- If the bypass lies on a cycle, break the cycle first, with
  [inversion](entry-invert-a-dependency.md) or the other moves in
  `dependency-tangle`'s `yes` stream.
- If the bypassing unit obtains the lower unit from the neighbour's accessor
  and then calls it, [hide the delegate behind its
  server](entry-hide-a-delegate-behind-its-server.md).
- If several units encode copies of one decision and no unit holds it,
  [hide the changeable decision](entry-hide-a-changeable-decision.md) behind
  one owner. That move creates the owner this one takes as given.
- If the lower unit's interface itself exposes a changeable decision, such as
  a record layout, that the bypassing units encode, and the interface can be
  restated in domain terms for its consumers, [hide the
  decision](entry-hide-a-changeable-decision.md) instead of, or as well as,
  restricting the paths. Hiding removes the knowledge from every user,
  including the neighbour and consumers outside the change; this move leaves
  it with them. Keep this move alone where the lower interface is to stay as
  published, as when its representation is its contract.
- If the neighbour could serve the need only by forwarding the lower unit's
  operations, or only in the lower unit's types, relax the path, or compare
  joining the bypassing unit and the neighbour (the typed regroup in
  Relations). Joining is merging's move only where merging's whole predicate
  holds for the two: at least one of its two-sided tests met by a recorded
  observation or a stated scenario, the reason the units were separated no
  longer holding, with no isolation, trust, scaling or independent-ownership
  need keeping them apart, no other consumer depending on them staying apart,
  and a merged unit that joins no larger coupled cluster. A neighbour that
  forwards some of its operations does not meet merging's forwarding test,
  which asks that every operation of one unit only forward to the other's.
- If the hop breaks a bypassing unit's bound on a hot path, keep that use as a
  recorded exception, or keep the declaration and [fuse that path's
  implementation](entry-collapse-layers-in-the-implementation.md).
- If the parties' interaction needs shared mutable state that neither should
  own, such as work pending between parts that run at different rates,
  [insert an intermediary](entry-insert-an-intermediary.md) that owns it.
- If the lower unit's interface has not changed and nothing foreseen will
  change it, leave the dependency.

**Near miss.** An invented reporting tool has a view level, a report service
and a store. The view uses the report service for every report. It also
imports the store directly to read a cached total, while the store imports the
view to push a refresh notice when the cache changes. A designer proposes
declaring view, then service, then store, and routing the view's read through
the service. It looks like the entanglement: a use that skips a level, with a
neighbour that could serve it. But the store's refresh notice makes the store
and the view a cycle, and routing the read leaves that cycle in place. The
distinguishing fact is the no-cycle condition. Invert the notice onto an
abstraction the store owns, as [inversion](entry-invert-a-dependency.md)
describes, and then consider restricting the remaining downward use.

**Forces.**

- **What the move buys.** A change to a lower unit's interface stops reaching
  the rerouted units. It still reaches the neighbour, any recorded exception,
  consumers outside the change and any use the check cannot see. SEI's
  layered illustration states the ideal: "The possible communication paths
  are reduced to the number of layers minus one." (§8.3, via the register,
  CM-59).
- **What the rule buys.** The permitted uses become a written rule that a
  check can test, and a reader can predict what a unit may use without
  reading it.
- **What it costs, by our reading.** SEI's report excludes costs by design
  (register, CM-59), so these are ours:
  - a hop on every rerouted path;
  - operations on the neighbour to maintain, with a risk that it becomes a
    middle man;
  - a declaration that needs an owner and a check;
  - uses the check cannot see.
- **Why the check matters.** Written dependency rules drift once nothing
  checks them: "it is the nature of packages to shift and jitter" (DM-A §8).

## Application

1. The designer draws the scope's dependency graph, including hidden inputs,
   and states the arrangement: levels, or groups and the units each may use.
2. For each use that skips a neighbour, the designer:
   - confirms that the use is direct, not navigation, and lies on no cycle;
   - names what the bypassing unit needs from the lower unit, in the
     neighbour's vocabulary.
3. The designer writes the declaration: for each unit, the units it may use.
   It names its owner and the check that tests it, and lists the forms of use
   the check cannot see.
4. The check is introduced with the existing bypasses recorded as named
   exceptions. From then on it fails on any use outside the declaration and
   the exceptions.
5. One bypass at a time:
   - the neighbour gains an operation that serves the need in its own terms;
   - the bypassing unit moves to it;
   - results are compared before and after;
   - the exception is removed.
6. The designer stops when the exceptions are gone, or hold only uses kept
   deliberately, each with its reason and owner. They record the declaration, its owner
   and the uses the check cannot see.

**Transition (conditional field).** Existing bypassing units inside the
change move to the neighbour, while the direct use remains available to them.

- **The ratchet.** The check is introduced before the first move, with each
  existing bypass recorded as a named exception. It fails on any use outside
  the declaration and the exceptions. The list then grows only when the
  declaration's owner records an exception deliberately, with a reason, as
  when a reroute is undone. This is the existing-system path's ratchet against
  new uses, as in
  [deprecation with enforcement](entry-deprecate-with-enforcement.md).
- **Supported stopping states:**
  - the baseline;
  - the checked declaration with named exceptions;
  - the checked declaration with no exceptions, or only deliberate ones, each
    with its reason and owner.

  Each is a working design, since each exception is a use that already
  existed or was restored.
- **Retirement.** Removing an exception is the retirement condition for that
  bypass.
- **Outside consumers.** The lower unit's published interface is unchanged
  throughout. Consumers outside the change keep it, and the declaration does
  not govern them.

## Result

**Contracts.**

- A written declaration names, for each unit in the scope, the units it may
  use, with an owner and a check.
- Each rerouted bypassing unit uses its neighbour. The neighbour's operation
  serves the need in the neighbour's own terms and exposes none of the lower
  unit's types.
- Within the scope, the lower unit's users are the units the declaration
  permits and the recorded exceptions. The declaration does not govern
  consumers outside the scope, or uses the check cannot see.

**Preserved obligations.** Preserve each bypassing unit's observable behaviour,
including failures, and every published interface.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Use the lower unit's interface for a bypassing unit's need | Moved from each rerouted bypassing unit to its neighbour. Retained by each remaining exception | The dependency check: no rerouted unit names the lower unit |
| Adapt to a change in the lower unit's interface | Moved from each rerouted unit to the neighbour. Retained by the neighbour for its own use, by each remaining exception, by consumers outside the change and by any use the check cannot see | A change scenario on the lower unit's interface, listing every unit it touches before and after |
| Depend on the lower unit's behaviour | Retained by each rerouted unit, now through the neighbour. Its results still follow from what the lower unit does | Each rerouted unit's results compared before and after, including the lower unit's failures |
| Use the neighbour, and adapt to a change in its new operation | Introduced for each rerouted unit. Its edge to the neighbour usually existed, since the predicate requires a neighbour it already uses, so what is added is a dependency on the new operation. Where the unit did not use the neighbour before, the edge is added too. Count both from the before-and-after graph | Each rerouted unit's dependencies listed before and after, with the added ones named |
| Serve each rerouted need in the neighbour's own terms | Introduced for the neighbour | Review of each new operation's signature: none of the lower unit's types |
| Keep the declared uses as the code changes | Introduced for the declaration's owner, and discharged by the check on each change | The check on every change; each added exception has a recorded reason |
| Account for the uses the check cannot see | Retained by the scope's owners; named, not removed | The recorded list of forms the check misses, reviewed when the check changes |
| Pay the hop's cost on each rerouted path | Introduced for each rerouted path | The hop measured against the bypassing unit's bound |
| The lower unit's published interface for consumers outside the change | Unchanged | The consumer inventory |

**Verification benefit (conditional field).** The local property is each
unit's behaviour, checked against the contracts of the units the declaration
permits it, and against nothing else.

- **What a change to the lower interface needs rechecked.** The rerouted
  units need not be rechecked against the new lower interface, provided the
  neighbour's operations do not change. The neighbour, the remaining
  exceptions and consumers outside the change still need rechecking.
- **What stays joint.** A rerouted unit's behaviour still depends on the lower
  unit's behaviour through the neighbour. Properties that relate its results
  to the lower unit's state therefore remain joint over the path.
- **What is outside the benefit.** Uses the check cannot see.
- **What is not claimed.** No joint-extent counts or savings have been
  measured for this invented case.

**Costs and failure modes.**

- Each rerouted path pays a hop.
- The neighbour gains operations, and can become a middle man that only
  forwards.
- An operation that returns the lower unit's types makes the declaration
  nominal.
- A declaration without a check drifts.
- A check that misses some forms of use certifies boundaries weaker than
  declared.
- Exceptions recorded at the ratchet as bypasses to reroute, which never
  shrink, leave the move unfinished while it looks done. An exception kept
  deliberately, with its reason and owner, is a supported stopping state, not
  this failure.

## Check and recovery

Check **preservation** by comparing each bypassing unit's results and failures
on the same inputs before and after its reroute. These are proposed checks,
not results.

Check **improvement** with the dependency check, with the exceptions and
their reasons over time, and with one change scenario on the lower unit's
interface. The question is whether the scenario now leaves the rerouted units
untouched, and which units it still touches. Falsifiers include:

- a neighbour operation whose signature carries the lower unit's types;
- neighbour operations that copy the lower unit's interface one for one;
- an exception, added or kept, without a recorded reason and owner;
- the move reported finished while exceptions recorded at the ratchet as
  bypasses to reroute remain, with no reason given for keeping them;
- a rerouted unit with no recorded violation that still reaches the lower
  unit at run time;
- a change scenario that still touches a rerouted unit.

A deliberate exception with its reason and owner falsifies nothing by itself.
The change scenario judges the rerouted units, and lists each such exception
among the units it still touches, as a retained burden.

**Inverse/recovery.** Rerouting one unit is undone by restoring its direct use
and recording it as an exception. The neighbour's operation can stay. The
inverse is relaxing the paths as a whole, to let a level use the levels below
its neighbour. SEI: the relaxed layered system "is achieved by removing the
Restrict Communication Paths tactic (i.e., removing an intermediary)", and
"Removal of this tactic increases the coupling between layer N and layers N-2
and below." (§8.4, via the register, CM-59). If the move was abandoned
because the neighbour only forwarded, the regroup alternative is the next
candidate, not the old graph.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The lower unit's interface does not change, and one unit bypasses it |
| `alternative-to` regroup | [Join the bypassing unit and its neighbour into one unit](entry-merge-units-that-change-together.md) | The bypassing unit and the neighbour change together for one reason, or the neighbour's operations for the bypassing unit only forward to the lower unit's, which nominate the join for comparison; where that entry's whole predicate holds for them, one owner can hold the knowledge of the lower interface, and these facts do not settle its reason, consumer or cluster conditions, nor does a share of forwarding operations meet its forwarding test |
| `alternative-to` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | Several units encode copies of one decision and no unit holds it, so create the owner first; or the lower interface exposes a changeable decision that the bypassing units encode and it can be restated in domain terms for its consumers, so hiding removes the knowledge from every user, which this move does not |
| `alternative-to` | [Hide a delegate behind its server](entry-hide-a-delegate-behind-its-server.md) | The bypassing unit obtains the lower unit from the neighbour's accessor and then calls it |
| `alternative-to` | [Collapse layers in the implementation](entry-collapse-layers-in-the-implementation.md) | The hop's cost is measured and material on a hot path, and the declaration should stay: fuse that path's implementation instead of relaxing the paths |
| `alternative-to` | [Insert an intermediary](entry-insert-an-intermediary.md) | The parties' interaction needs shared mutable state that neither should own. This is SEI's general tactic; by our reading, this move is its case with an existing unit as the intermediary |
| `inverse-of` | Relax the declared paths (relaxed layering; named unlinked alternative) | The hop breaks a bound, or the neighbour would only forward. SEI states that the removal increases the coupling of a level to the levels below its neighbour |

## Evidence

**Origin.** Adapted from SEI's Restrict Communication Paths and SAIP's
Restrict Dependencies, via the catalogue-moves register's CM-59. The routing
predicate, preconditions, near miss, cases, application steps, transition,
obligations, costs and field structure are our synthesis. They are not
quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced, and no source's wording is
adapted.

| Claim | Support and limits |
|---|---|
| A dependency caused by communication needs can be removed by funnelling the communication through an intermediary, and this is a special case of using an intermediary | SEI, Restrict Communication Paths: "remove a dependency caused by communication needs and then funnel this communication through an intermediary." Defined as "A special case of using an intermediary" (Bachmann, Bass & Nord 2007, §6.3.4; full access). Via the catalogue-moves register, CM-59 (A: an argument from a cost model, with no claim of completeness). Supports the mechanism. The narrowing to an existing unit with a role of its own is ours |
| A tactic can restrict the modules a module depends on | SAIP, Restrict Dependencies: the tactic "restricts the modules which a given module interacts with or depends on." (3rd-ed. slides; summary access). Via the register, CM-59 (A). Supports the declaration of permitted uses beyond strict layers |
| Restricting paths in layers reduces the communication paths | SEI's Layers illustration: "The possible communication paths are reduced to the number of layers minus one." (§8.3). Via the register, CM-59 (A). The ideal for a strict layering; supports the forces sentence it is cited in |
| Relaxing the layering removes the tactic and increases coupling | SEI: the relaxed layered system "is achieved by removing the Restrict Communication Paths tactic (i.e., removing an intermediary)", and "Removal of this tactic increases the coupling between layer N and layers N-2 and below." (§8.4). Via the register, CM-59 and §4 (A). Supports the `inverse-of` row and the recovery |
| Each unit's definition states what it may depend on directly, and a dependency outside it is an error | Lakos's "Dependency by Decree": "The definition of every physical aggregate must comprise the speciﬁcation of (1) the entities it aggregates, and (2) the external entities that it is allowed to depend on directly.", and "As new functionality is added, unexpected physical dependencies can be detected and flagged as implementation errors." (vol. I §2.2.14–2.2.15; CppCon 2016 slides 78–82; full access). Via the catalogue-forces register, CF-52 (A; R for Bloomberg practice as reported). Supports the Contracts' declaration of the units each unit may use, the check that fails on a use outside it, and the third signal. **Recorded, not adopted:** his timing. Lakos holds that extracting the actual dependencies with tools "misses the point: The purpose of stating allowed dependencies is to be anticipatory, not reactive." It is the source's advice on when to declare and supports no field: this entry's transition declares over an existing graph and records its bypasses as exceptions, where Lakos has an unexpected dependency flagged as an error. **No alias:** the name denotes the declaration, which Lakos makes before code exists. This entry's mechanism also reroutes a bypass, and a design with no bypass does not meet its route; there a declared rule with a check changes no party, interface or promise, and is an instrument over the design. **Recorded, not adopted:** his rule that the declared dependencies be acyclic, "Allowed (explicitly stated) dependencies among physical aggregates must be acyclic." (via the register, CF-50). This entry asks that the bypass lie on no cycle and sends a cycle to `dependency-tangle` first; a condition on the whole declaration would be a new precondition, which the register does not propose |
| **Recorded, not adopted:** restricting who may use an interface that reveals a secret | Parnas, Clements & Weiss: "We found that it was not always possible to confine information to a single module in a real system."; and "To reduce the cost of software changes, the use of modules that provide such information is restricted. Restricted interfaces are indicated by" a mark, (R), in their module guide (§"Restricted and Hidden Modules"; full access). Via the catalogue-forces register, CF-52 (R: the A-7E redesign, which its authors call tentative). The register reads it as restricting every use of a revealing interface, with no neighbour to route through. Its case therefore fails this entry's route, and it supports no field here, though it resembles the contraindication that keeps this move alone where the lower interface is to stay as published. It is not taken as a variant: the route, the own-terms, own-role and forwarding conditions and the `yes` answer rest on the neighbour that serves each rerouted need, so a variant without one would change the mechanism and the predicate. It is not written as an entry of its own: as quoted, the source says that such use is restricted and marked, and the register records nothing on which units may use a restricted interface, how the restriction is kept, or what a unit denied the use does instead |
| **Recorded, not adopted:** Zimmermann's layer refactorings | Split Layer, also known as Move Components to New Layer, and Add Layer ⇄ Join Adjacent Layers, also known as Collapse Layers (Zimmermann 2015 table; OOP 2014 slides; name access). CM-59 pairs Add Layer with Join Adjacent Layers. The register's §4, which infers pairs from the table's layout, pairs Split Layer with Join Adjacent Layers; the two locations disagree. By the names alone, neither supports a claim here. "Collapse Layers" is also an alias of `collapse-layers-in-the-implementation`. That alias comes from the decomposition-moves survey's C71, which uses it for fusing one path's implementation while keeping the layers. The two names collide, and neither is added here |
| What the smell catalogues say of a use that goes against a stated layering. **Recorded, not adopted:** two names as terms for the signals, and drift alone as a near miss | The catalogue-smells register's CS-54 files a dependency against the declared layering as a specialisation of this entry. **A layer that skips the one beneath it.** The taxonomy's entry for it restates a book that the register did not read. It names what the second signal observes, an edge that skips a level, and is consistent with that signal, and no more: the signal has a dependency analysis and a layering that the documents or the team describe. **A layer that uses a higher one.** The taxonomy's entry for it, from the same book, is consistent with the check that fails on any use outside the declaration (Application step 4), and no more. The route does not take such a use as a bypass to reroute, since it asks that the dependency point in the permitted direction. Where the use closes a cycle it is the near miss here. The evidence register's note for the maintainer has the case in which it closes none. **The names.** Neither entry's name gives an alias or is written into a signal: each names a situation, and a use of a higher layer is in no signal of this entry. **Conformance checking.** Azadi et al. list any difference from an intended architecture as a smell, found by a check against a model that the user must write by hand. That is consistent with Application step 3 and the Contracts, in which the designer writes the declaration and a check tests it, and no more. **Drift alone.** Garcia et al. hold that a difference between the built and the intended architecture is not, alone, a smell. That is consistent with the fields that leave a use which does not conform to the arrangement, and no more. Those are the route's change clause, the quality precondition for it, the last contraindication, the baseline relation and the contrast, where no change reaches the bypassing unit; and the bounds precondition, the sixth contraindication, Application step 6, the Transition's stopping states and the Contracts, each of which keeps a use as a recorded exception. The source names none of those grounds. The register proposes a near miss from it, a dependency that the documents forbid and that no recorded change has reached. It is not adopted: the contrast already tests that clause, and the fact is the register's addition, since the source does not say what must be added to a difference. **A barrier.** Richardson warns that, where nothing enforces a service's ownership of its data, developers will be tempted to reach the data directly. That is consistent with the third signal and with the Forces' reason for a check, and no more: it predicts and reports no use, and it does not show a lower unit whose interface is published under a stated contract. The record has no finding on uses that go against a stated layering. Via the catalogue-smells register, CS-54, §4.8 and §4.12 (A; R for Garcia et al., by the register's §1). The evidence register's disposition for CS-54 has the quotations and the tests |
| **Recorded, not adopted:** two connectors of different kinds between one pair of components, as a signal at the scale of components | The catalogue-smells register's CS-25 files that structure as a specialisation of [inserting an intermediary](entry-insert-an-intermediary.md) and of this entry, and proposes it here as a signal. Garcia, Popescu, Edwards & Medvidovic name the smell, and give as its harm a procedure call that can go round the order in which an event connector delivers events (QoSA 2009, §5.4; full access; R, by the register: one observed case, in the authors' own system); a later paper by two of them states the structure as a predicate over an architecture recovered from the code. **Read against the route.** With the component that calls as the bypassing unit, the component called as the lower unit and the event connector as the neighbour, the record shows a direct use, and a neighbour that the bypassing unit already uses and that itself reaches the lower unit. That mapping is our reading. The record shows no other clause: it names no stated or intended arrangement, no contract of the lower unit, no change to the lower unit's interface that reaches the caller and no bound, and its harm is to an order of delivery and not to a change. By the Distinctions here a neighbour owns no state between the parties; a connector that keeps events in an order holds such state, by our reading, so the unit is the other entry's, and the contraindication for an interaction that needs shared state sends the case there. **The signal** is not adopted. The first signal has a change to a lower unit's interface that reaches units two or more levels above it, and the record names no change; the second has edges that skip a level of a layering that the documents or the team describe, and the third has permitted uses that are unwritten or unchecked and direct uses that keep appearing; the record has one call, added during the implementation, and no layering and no declaration. A signal on the predicate would widen the signals to a structure of which the record shows two clauses, and the authors say that the structure may be acceptable in some cases. The signals name no scale, so the scale of components adds nothing that they exclude. No field is credited. The same authors hold that a difference between the built and the intended architecture is not a smell by that alone, which the row above on a stated layering records. Via the catalogue-smells register, CS-25. The evidence register's disposition for CS-25 has the quotations |
| Written dependency rules drift once nothing enforces them | DM-A §8, the walk-away row for dependency and levelization rules enforced by tools: "Drift resumes", with the quotations "it is the nature of packages to shift and jitter" and "Codex replicates patterns that already exist". Argument and first-hand report. Supports the checked declaration, its owner and the forces |
| A dependency check can certify boundaries weaker than declared | DM-A §4.5, Shopify's record of tool-enforced boundaries, 2017–2024 (R): packages with zero violations "may actually crash with name errors when its code is executed". One first-hand record. It states no mechanism; naming runtime lookup, reflection and loading by name as forms a check can miss is our reading. Supports the visible-forms precondition and its falsifier |
| The no-navigation, no-cycle, owned-and-unchanged-interface, own-terms, own-role, change-scenario and bounds conditions; the ratchet transition; the obligations and costs | New synthesis. The ratchet copies the existing-system path's ratchet against new uses, as `deprecate-with-enforcement` carries it. The forwarding condition applies Fowler's middle-man trigger, as `hide-a-delegate-behind-its-server` records it. The dependency count applies review `dependency-shape-merges-k215`'s lesson to count from the before-and-after graph |
| The routing answer, boundary effect and near miss | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Distinctions.**

- **[Hide a changeable decision](entry-hide-a-changeable-decision.md)**
  gives one owner an interface that does not name the decision, so that no
  client knows it. Its predicate does not require that no unit holds the
  decision already. This move leaves the lower unit's interface as it is and
  limits which units may use it; the neighbour holds, for the units that
  bypassed it, the knowledge of how to use it, and the neighbour, the
  exceptions and consumers outside the change keep that knowledge. The two
  overlap where the lower interface exposes a changeable decision that the
  bypassing units encode: the neighbour's own-terms operation then hides it
  from them, which is hiding applied to those units. What this entry adds is
  the scope-wide declaration, its check and ratchet, and the use of an
  existing neighbour with a role of its own. The contraindication gives the
  choice: whether the lower interface can be restated for all its consumers.
- **[Hide a delegate behind its
  server](entry-hide-a-delegate-behind-its-server.md)** serves clients that
  obtain the delegate from the server's accessor. Here the bypassing unit
  uses the lower unit directly, and the move declares and checks a rule over
  a whole scope.
- **[Insert an intermediary](entry-insert-an-intermediary.md)** routes
  `implicit-composition`. Its intermediary owns shared mutable state, and its
  near miss says an intermediary without such state adds only indirection.
  Here the neighbour is an existing unit with an abstraction of its own, and
  owns no state between the parties. SEI calls this tactic a special case of
  the intermediary; the catalogue keeps them apart because their routes and
  preconditions differ.
- **[Slice one unit into levels](entry-slice-into-levels.md)** creates levels
  out of a loop of mutual use, and keeps them with its own dependency check.
  This move takes the arrangement as given and restricts which units each
  unit may use.
- **[Collapse layers in the
  implementation](entry-collapse-layers-in-the-implementation.md)** keeps the
  specification's layers and fuses one path's code for a measured cost.
  Relaxing the paths, the inverse here, changes the declared uses themselves.
  That is why that entry is an alternative and not the inverse.

**Kinds considered.** The register proposed `dependency-tangle` alone. This
entry does not route it.

- **Why not.** The bypassing use points in the permitted direction and lies on
  no cycle. That key's vocabulary distinguishes it from "An ordinary
  dependency already discharged by a contract", which is what a use of the
  lower unit's published interface is.
- **What the concern is.** Several parties know one changeable interface, the
  `shared-decision` vocabulary, as at `hide-a-delegate-behind-its-server`,
  whose register candidate also proposed `dependency-tangle`.
- **The shape distinction stays.** The register's finding that the move
  changes a dependency's shape rather than its direction stays in the
  predicate, as the no-cycle and permitted-direction conditions.
- **A reader who disagrees.** A reader who classifies the instance as
  `dependency-tangle` keeps that rationale and reaches this entry by key.

**What each source preserves.** SEI's tactics are stated against a cost model
of modification and state no preservation invariant. SAIP's list, as the
register read it, states none. Zimmermann's architectural refactorings
preserve only "intended semantics" (register §8.1, citing Stocker & Zimmermann
2021, after Stal). Lakos's rule and Parnas, Clements & Weiss's restriction say
what may be used and state no preservation invariant. This entry's
preservation precondition is its own (catalogue-moves register §8.1).
The catalogue-smells register's record for CS-54 describes smells and their
detection, and states no preserved property. Its record for CS-25 describes a smell and
one case of its removal, and states no preserved property.

**Mining provenance.** Exact material used:

- **From the catalogue-moves register,
  `docs/research/catalogue-moves-a.md`:**
  - CM-59;
  - CM-62, for SEI's intermediary and its reverse transformation;
  - CM-03, for Fowler's middle-man trigger as the hide entry records it;
  - §1 (access and licences), §4 (inverse pairs) and §8.1;
  - §5.3, TRIZ's nested doll, which the register maps to CM-59 by analogy
    and which supports no claim here.
- **From `docs/research/decomposition-moves-a.md`:** §4.5 (Shopify), §5.6
  and §5.7 (OpenAI) and §8 (the walk-away table).

Access was full for SEI and summary for SAIP, through the register.
Zimmermann's names were read through the register only, and the enforcement
reports through the survey. The quotations are the register's and the
survey's, which they checked against their saved source texts. SEI, SAIP and
Zimmermann are summarise-only, and nothing here adapts their wording. The
register leaves the transition, the costs and the near miss empty.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-52,
one Lakos sentence of CF-50 and §1 (access and licences). Its access was full
for Lakos's vol. I §2.2.14–2.2.15 and for Parnas, Clements & Weiss's ICSE
1984 paper. The quotations are the register's, which it checked against its
saved source texts. Lakos's book and the paper are summarise-only; his CppCon
2016 slides permit adaptation with attribution; nothing here adapts their
wording. The register files CF-52 under `dependency-tangle`, with
`shared-decision`, this entry's route, as a secondary kind (see Kinds
considered). It leaves evidence of effect empty.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-54,
with its §1, §4.8, §4.12, §5.1 and §8.1. Nothing is quoted here. The
register's access was full for Azadi et al. and for Garcia et al., and thin
for the taxonomy's layer entries, which restate Lippert & Roock 2006, a book
that it did not read. Its §8.1 asks that those restatements be checked against
the book before they are adopted, and none is adopted. The taxonomy steward's
own wording is MIT, and the other sources are summarise-only; nothing here
adapts any wording. The record's names, such as Strict Layers Violated and
Architecture Violation, name a situation and give no alias. Its Kinds line
gives `dependency-tangle` and notes that the catalogue files this entry under
`shared-decision` (see Kinds considered); no route is added. It leaves
evidence for the move empty.

A later catalogue-smells merge used the same register's CS-25, with its §1,
§4.12 and §9. Nothing is quoted in the row that it added. The register's
access was full for Garcia et al.'s QoSA paper and for the 2013 paper that
states the predicate. Both are summarise-only, and the service-based
repository's own wording, which register §1 lists as adaptable for this
candidate, is not used. Extraneous Adjacent Connector names a situation and
gives no alias. The record's Kinds line gives `step-coordination` and
`implicit-composition`, neither of which this entry routes; no route is added.
It leaves any second case empty.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. The sources' illustrations and the survey's reports
remain source evidence only.

**Admission record.**

- **Author:** revision 1, the commissioned admission session
  `dependency-shape-direction-and-paths-k214`; revision 2, the integration
  session `dependency-shape-direction-and-paths-k218`, integrating review
  `dependency-shape-direction-and-paths-k217` (F1, F3).
- **Admitter:** the revision 2 author, acting under the repository owner's
  commission for the catalogue's admission leaves (`catalogue-breadth-k20`).
  Revision 3's author and admitter is the maintenance session
  `merge-imperative-a-k578`, a child of `merge-inverse-whole-predicate-k242`,
  under the commission for the catalogue's maintenance leaves
  (`catalogue-breadth-k20`), with no review leaf.
- Independence: **self-admitted**. The review k217 read revision 1; one
  session authored and admitted revision 2, so admission supplies no
  independent support.
- **Rationale:** the full entry was read against the entry form, and each of
  these holds:
  - **Route.** `shared-decision` answers `yes`, because the move reroutes the
    bypassing units to consult the neighbour within their bounds. A unit
    whose bound fails stays a recorded exception.
  - **Counter-move.** The Boundary effect separates reaching the lower unit
    from the bypassing unit, and the typed regroup alternative is present.
  - **Conditional fields.** `transition` is triggered by existing bypassing
    units. `checkability` is triggered by the claim that rerouted units need
    no recheck against a changed lower interface, and the field names what
    stays joint and who still needs rechecking. No branch drops a published
    promise, because the declaration does not govern consumers outside the
    change, so `requirement` is not triggered.
  - **Near miss and contrast.** The reporting-tool near miss tests the
    no-cycle condition (well-formedness). That is a different fact from the
    contrast, which tests the change-scenario condition (quality).
  - **Identity against hiding (revision 2).** The predicate no longer claims
    that an owned interface excludes `hide-a-changeable-decision`, whose
    predicate does not require an absent owner. The two moves differ in what
    they change, and where both apply the contraindication decides.
  - **Stopping states and falsifiers (revision 2).** A deliberate exception,
    with its reason and owner, is a supported stopping state that no
    falsifier rejects; the falsifiers target unowned or unreasoned exceptions
    and ratchet exceptions left unrerouted in a move reported finished.
- **Review:** the leaf's one in-session reviewer read revision 1's draft, and
  its findings were fixed before self-admission. The review k217 re-read
  revision 1 and found F1 and F3, fixed in revision 2, and F2, on the CM-52
  merge into another entry.
- **Record:** the evidence register holds the record.

**Revision record.** Substantive revision 3, by `merge-imperative-a-k578` under
`merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material:
the contraindication said to join the bypassing unit and the neighbour where the
neighbour could serve the need only by forwarding, and the typed regroup row
credited the join to the neighbour's operations being already mostly
forwarders, a share that merging's forwarding test refuses. The contraindication
now compares the join, lists that entry's whole predicate and says that a
neighbour that forwards some of its operations does not meet the forwarding
test; the row names the facts that nominate the join, hands the choice to that
predicate and says that a share of forwarders does not meet the test. The
precondition cell for forwarding, the Boundary effect, the Inverse/recovery
paragraph, routes, near miss and other relations were read and left, and no
quotation was added. Revision 2 had no recorded application, so no exposure is
carried. Substantive revision 1 was the first admitted text.
Revision 2 integrates review `dependency-shape-direction-and-paths-k217`:

- **F1.** The predicate, the owned-interface precondition, a new
  contraindication, the `alternative-to` row for hiding and its distinction
  no longer claim that an owned interface excludes
  `hide-a-changeable-decision`. They state that this move leaves the lower
  interface unchanged and changes who uses it, and when hiding applies
  instead or as well.
- **F3.** The improvement falsifiers and the costs no longer reject a
  deliberate exception kept with its reason and owner, which the Application
  and the transition support; step 6 names the owner too.

The route, routing answer, mechanism, preservation, near miss and contrast are
unchanged. Revision 1 had no recorded application, so no exposure is carried;
revision 2 is untested. An editorial change by `forces-dependency-shape-k267`
merged the catalogue-forces register's CF-52 as evidence: Lakos's decree for
the declaration, its check and the third signal, with no alias or route.
Parnas, Clements & Weiss's restricted interfaces, whose form has no
neighbour, Lakos's timing and his rule that the declaration be acyclic are
recorded as not adopted. No claim changed. An editorial change by `smells-cycles-and-direction-k330` merged the
catalogue-smells register's CS-54 as evidence, with no alias, signal, near
miss, contraindication, route or relation. A taxonomy's entry for a skipped
layer is consistent with the second signal, and its entry for a use of a
higher layer with the check of the declaration, and no more; the route does
not take the second as a bypass. Conformance checking, drift alone and a
caution on a barrier are each consistent with fields that the entry already
has, and no more. Two names as terms for the signals and drift alone as a near
miss are recorded as not adopted. No claim changed. An editorial change by `smells-intermediary-failure-modes-k333` recorded the proposal that the catalogue-smells register's CS-25 makes for this entry, two connectors of different kinds between one pair of components as a signal, as not adopted, with no field credited. On a stated mapping the record shows two clauses of the route, and by the Distinctions, on our reading, a connector that keeps events in order is the intermediary entry's unit. No alias, signal, route or relation was added. No claim changed.
Consumers
identify this text by its enclosing VCS commit or export digest.

**Agent premise.** SEI's argument is a cost model of how far a modification
ripples through the modules people must change. An agent may edit every
bypassing unit in one pass, which lowers the cost of a ripple, while each
touched unit still needs checking. The first-hand report runs the other way.
One agent team divides each business domain into layers "with strictly
validated dependency directions", enforced "mechanically via custom linters
and structural tests" (OpenAI, via DM-A §5.6; R, one team). The same team
calls strict layering, with coding agents, "an early prerequisite: the
constraints are what allows speed without decay or architectural drift"
(DM-A §5.7). Separately, it reports that agents replicate existing patterns
(DM-A §5.6). Whether a checked declaration repays its hops and its owner more
for agents than for people is a hypothesis for the trials. Whether a
neighbour's operation is in its own terms is semantic, and no check decides
it.

## Examples

**Invented positive case.** In the ticket-booking system above:

- **The declaration.** The designer writes the declaration: handlers may use
  the booking service, the service may use the gateway, and the gateway may
  use the driver.
- **The ratchet.** A structural test is added to the build, with the three
  handlers' gateway imports recorded as exceptions.
- **The new operation.** The booking service gains "seating plan for a
  show". It returns the service's own seating-plan type, with the same layout
  and sold seats the handlers drew from the gateway's seat map.
- **Rerouting.** The handlers move to it one at a time. Each is compared on
  recorded requests for the same plan, and each is timed against the page's
  latency bound; in one process the hop is a call. Each exception is removed
  as its handler moves.
- **The result.** The next venue schema change touches the gateway and the
  booking service, and none of the handlers. The declaration records that
  report templates, loaded by name at run time, are a form the test cannot
  see.

**Invented contrast.** An invented command-line archiver has a command level,
an archive service and a file-format library. Every command uses the service,
which uses the library. One command also reads the library's version string
directly, to print it. The library's interface has not changed in years, and
no change to it is foreseen. The failing condition is the change-scenario
condition (quality). Unlike the near miss, the direct use lies on no cycle.
Leave the dependency, or record it as a deliberate exception.
