---
id: split-by-reason-for-change
substantive-revision: 3
title: Split a responsibility by its reason for change (divergent change)
kind: redraw
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [split a responsibility, divergent change, single responsibility principle, extract class, split module, split component responsibility, split bounded context by owner, extract aggregates by volatility]
conditional: [transition, requirement]
---

# Split a responsibility by its reason for change

Adapted from row C2 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK1.2. The cases below are invented; they are neither
executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.

One unit holds several decisions that change for different reasons, owned by
different people or driven by different parts of the world. The move divides
it so that each part holds the decisions that change for one kind of reason,
and so the parts "can be modified independently" (Bachmann, Bass & Nord 2007,
via DM-A).

## Selection

**Entanglement.** A unit is changed in different ways for different reasons.
A report module changes when the tax rules change and again when the page
layout changes; a connector changes when the remote protocol changes and again
when the retry policy does. Each change must be made with the other decisions
in view, the unit's reviewers must understand both, and unrelated changes
collide in the same place. This is the inverse direction of
[hiding a decision](entry-hide-a-changeable-decision.md): there, one decision
lives in several units; here, several decisions live in one.

### Route: shared-decision

**Choose when:** A named unit is changed for two or more distinct reasons,
shown by its change history or by stated change scenarios; the decisions each
reason varies can be named; the parts that hold them can be modified
independently, meaning a change for one reason does not require a change to
the other part; and an interface between the parts can be stated. Check [the
preconditions](#conditions), especially the independence condition and the
observed-divergence condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. Divergent change and its remedy are Beck & Fowler's, the
independent-modification criterion is the SEI report's and the grouping rule
is Martin's, all via DM C2. The observed-divergence condition is synthesis
from Beck & Fowler's remark that the need is often seen late.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The split is a design-time redraw of which
unit holds each decision; the parts can then run together or apart, and
consult each other at run time or not. No supported implication ties the move
to either answer. The entry is tagged here because the kind's definition names
this case as its boundary: similar code with independent reasons to change is
not one shared decision.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. Decisions currently held by one unit, under
one owner, are divided between parts, so the current-unit regroup alternative
is owed: keep the unit whole and compare. The survey records that the parts
may not have been independent after all (DM C2), which is what the regroup
tests.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `shared-decision`: the change history shows one unit changed in commits
  with unrelated purposes, for example a formula change and a layout change,
  and the two sets of lines rarely change together.
- `shared-decision`: two different people or teams must review or approve
  changes to the same unit, each for a concern the other does not own.
- `shared-decision`: stated change scenarios for the system land on the same
  unit for unrelated reasons, the signature the design-iteration survey lists
  as unrelated change scenarios landing on one component (DI §7.1).

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each reason for change is named, with the decisions it varies | Well-formedness | List the reasons and the lines or elements each one touches. A reason that cannot be tied to decisions is not yet a split line |
| The divergence has been observed or is stated as a requirement, not forecast by spelling | Quality | Cite the commits or change scenarios. The need is often seen only late (Beck & Fowler, via DM C2); a split made before any divergence is a forecast and carries its cost unrecovered |
| A change for one reason does not require a change to the other part | Quality | Replay two past changes, one per reason, against the proposed parts. If each touches both, the parts were not independent (DM C2) |
| Hidden inputs between the parts are made explicit | Well-formedness | A part that reads the other's temporaries or fields must declare them first; see [make inputs explicit](entry-make-inputs-explicit.md) |
| The unit's observable behaviour is preserved | Preservation | Compare its external operations on the same inputs before and after. This holds for the facade and for every published element while it exists; a published element the parts alone do not offer is dropped through the requirement record, not preserved |
| The owners of each resulting part are named | Authority | Each reason's owner accepts its part; an unowned part is a `missing-decision` |
| Where the unit's interface is published, each published operation, response element, read or guarantee that the parts alone will not offer is dropped only by its contract owner's decision | Authority | The published interface and the requirement record. Publication triggers the record, whoever currently uses the element and even when every known consumer has moved or none is known. Where an element was never published, the finding is recorded instead. Unknown or failed: the facade stays and nothing is dropped |

**Contraindications and alternatives.** If one decision is spread across
several units rather than several decisions within one,
[hide it behind one owner](entry-hide-a-changeable-decision.md) instead. If
the proposed parts would change together for most real changes, do not split;
keep the unit, or merge it with the units it changes with (the regroup
relation below). If the parts exchange temporaries or shared fields, [make
their inputs explicit](entry-make-inputs-explicit.md) first.

**Near miss.** A customer-records module is split into a presentation part, a
rules part and a storage part, because those are three kinds of code. The
changes the module actually receives are "add a loyalty field" and "record a
second address", and each touches all three parts. The split follows the kind
of code, not the reason for change. The survey reports exactly this: separate
presentation, domain and data modules often have to change together, because
adding a field updates all three (Fowler 2015, via DM-A). The distinguishing
fact is the independence condition: replaying past changes shows each one
touching every part.

**Forces.** Each part changes for one kind of reason and can be understood and
reviewed with only that reason in view. The price is more units and
interfaces (DM C2), and the survey's warning that dividing an existing program
can increase complexity through overlapped code and interrelationships
(Stevens, Myers & Constantine, via DM-A). The cure for a split that proves
wrong is a merge, with "a small dose of divergent change" accepted (Beck &
Fowler, via DM-A).

## Application

1. The designer lists the reasons the unit has changed or will change, from
   its history and the stated change scenarios, and names the decisions each
   reason varies.
2. For each pair of reasons, the designer replays one past or scenario change
   against a proposed division and checks that it touches one part only.
3. Make hidden inputs between the proposed parts explicit, if any.
4. Extract one part at a time behind an interface stated in the other part's
   terms, keeping the unit's external behaviour identical after each step.
5. Record which reason each part owns, so a later change can be routed to its
   part and a part changing for a second reason is noticed.
6. Where the unit is published, the owner keeps its interface as a facade over
   the parts. It retires the facade, or lets any published operation, response
   element, read or guarantee lapse, only after the requirement record drops
   that element with its contract owner's decision, even when every known
   consumer's owner has moved or none is known. Where the unit was never
   published, the record states that finding instead.

**Transition (conditional field).** When the unit is published, keep its
existing interface as a facade over the new parts until its consumers have
moved to the part they need, or indefinitely if consumers need the combined
interface. The supported stopping states are the facade over the parts, or the
parts alone. The end condition says when the owner may retire the facade: each
consumer's owner has confirmed the move, and the requirement record that drops
the published elements the parts alone do not offer is complete with its
contract owner's decision. Retiring a published facade drops it whoever has
moved, so the confirmation never decides whether a record is owed.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the move stops the
owner offering an element of the unit's published interface: an operation,
response element or read that the parts alone do not offer, which retiring the
facade over them ends, or a guarantee of one that the parts alone no longer
give, such as that its effects on what are now two parts are delivered together
or in one order. It is mandatory even when every known consumer's owner has moved or none
is known, since the promise was published whoever currently uses it. The test
is per element: keeping the facade for some operations exempts none of the
others, and a facade kept with one guarantee revised drops that guarantee, not
the operation. Where none of these elements was published, record that finding
instead and leave the rest empty. Keep the record with the campaign's
requirement record, apart from the decomposition work, so that dropping a
published element does not pass for a simplification.

- **Current promise:** the unit's published interface, with each operation,
  response element and read it exposes and what it guarantees, including what
  consumers may rely on about the operation's effects as a whole.
- **Proposed revision:** the facade, or the parts' interfaces, as the
  interface, with each published operation, response element, read or
  guarantee that the parts alone do not offer named as dropped, the facade
  named as dropped where it is retired, and the point at which the facade ends.
- **Classification:** whether each dropped element is a required user outcome,
  an external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Calling a published element incidental does not
  bypass its contract owner: any still-published element needs that owner's
  decision. Only an evidenced never-published incidental choice, or an
  authorised revision, lets this branch proceed.
- **Affected consumers:** each known consumer that calls the facade, reads a
  response element, or relies on a guarantee that the parts alone do not give,
  and whether it can call the part it needs instead; or the finding that none
  is known, which does not retract the promise.
- **Authorising owner:** the party who owns the unit's published interface, and
  the recorded decision. The branch stays a proposal until that decision
  exists.
- **Alternatives that keep the promise:** keep the facade over the parts, with
  every published operation, element, read and guarantee still delivered, which
  is the first stopping state of the transition, or keep the unit whole.
  Register these as alternatives before the revision is chosen.

## Result

**Contracts.** Each part holds the decisions of one reason for change and
exposes an interface the other parts use. The recorded reason per part is the
routing rule for later changes. Where the unit is published, its facade offers
the old interface while it exists, less any guarantee dropped through the
requirement record.

**Preserved obligations.** Preserve the unit's observable behaviour, and every
published element while the facade exists. A published operation, response
element, read or guarantee that the parts alone do not offer, and the facade
itself once retired, are not preserved; they are dropped, as the last row says.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Hold the decisions of each reason for change | Moved to the part that owns that reason | Each replayed change touches one part |
| Deliver the unit's combined behaviour | Retained, now composed from the parts, by the facade. Where the unit was never published, it may instead be composed by the consumers that call the parts, once each such user has moved | Behaviour comparison on the same inputs |
| Keep the parts' interface stable when one reason changes | Introduced for the parts' owners | A change for one reason leaves the interface unchanged, or is recorded as crossing it |
| Offer the unit's published interface to consumers outside the change | Where the facade stays, with each published element it still delivers. Where it is retired, or a published operation, response element, read or guarantee lapses, dropped on its contract owner's recorded authorisation with no preservation credit, whether or not a known consumer remains. Where the unit was never published, nothing is dropped and the record says so | The published interface; the consumer inventory; the requirement record where an element was dropped |

**Costs and failure modes.** More units and interfaces. A split made before
the divergence was observed pays its cost for a forecast (DM C2). A split
along the kind of code rather than the reason for change leaves every change
crossing every part (Fowler 2015, via DM-A). The parts may prove dependent,
in which case the split adds an interface and removes nothing. Retiring a
published facade drops it, even where every consumer's owner has moved or none
is known.

## Check and recovery

Check **preservation** by running the unit's external operations on the same
inputs before and after each extraction. These are proposed checks, not
results.

Check **improvement** by routing the next real changes: does each touch one
part? Falsifiers include a change that touches every part, a part whose
interface changes with every change to the other, a part that no reason
owns, and a published facade retired, or a published operation, response
element, read or guarantee lapsed, with no requirement record because every
consumer's owner had confirmed the move or none was known.

**Inverse/recovery.** Merging the parts back into one unit behind the same
external interface is the structural undo; the facade, if kept, makes it
invisible to consumers. It is the merge move only where merging's whole
predicate holds for the parts, as the inverse row below states: the parts
still changing together is one of its tests, not the reason they were split.
A published facade that was retired returns only by a new decision of its
owner. The survey's remedy for the inverse smell, shotgun surgery, is the same merge
(DM-A, Beck & Fowler).

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | One decision is held by several units, rather than several decisions by one |
| `requires` | [Make each part's inputs explicit](entry-make-inputs-explicit.md) | The proposed parts exchange temporaries or shared fields |
| `alternative-to` | Baseline: leave as is | The divergence is forecast, not observed, or its changes are rare |
| `alternative-to` regroup | Keep the unit whole, or [merge it with the units it changes with](entry-merge-units-that-change-together.md) | Replayed changes touch every proposed part |
| `inverse-of` | [Merge the parts back into one unit](entry-merge-units-that-change-together.md) | The split added an interface and the parts still change together, which are signals for considering the merge; that entry's whole predicate decides: at least one of its two-sided tests met by a recorded observation or a stated scenario, the reason the split was made no longer holding, no other consumer depending on the parts staying apart, no isolation, trust, scaling or independent-ownership need keeping them apart, and a merged unit that joins no larger coupled cluster |

## Evidence

**Origin.** Adapted from the combined research's C2 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Offloaded peripheral functionality can be maintained separately, while a division adds parts and interfaces | Catalogue-solutions CS-25: Microsoft, [Ambassador](https://learn.microsoft.com/en-us/azure/architecture/patterns/ambassador), Solution's independent-maintenance discussion, and [Sidecar](https://learn.microsoft.com/en-us/azure/architecture/patterns/sidecar), Context/problem and communication considerations (bounded reconsultation of saved primary fetches; A: documentation assertions). Ambassador supplies general-form consistency for the existing independent-modification condition only; Sidecar supplies consistency for the existing price of additional units and interfaces only; no IPC latency cost is added. Different processes, languages or teams establish neither named observed/required change axes nor independent change replay, interface semantics, preserved outcomes or authority. Colocated app-coupled Sidecar, outbound Ambassador and shared inbound Gateway Offloading remain distinct comparisons, not new aliases or deliveries. Retry, identity, lifecycle and migration duties are not adopted. |
| Context boundaries retain integration work and constraints on change | Eric Evans, [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf), Continuous Integration, printed p. 5, and Context Map, p. 29; fresh bounded primary read through catalogue-solutions CS-01 (A: pattern arguments). General-form consistency evidence for the existing split costs only: more boundaries need integration, and relationships can constrain change. No claim that this entry's independent-modification condition holds. Bounded Context and Ubiquitous Language, pp. 2–4, motivate model consistency, not this route's complete conjunction. No model-consistency obligation, context partition rule, alias or check is adopted. The repository's `docs/catalogue-evidence/solutions-model-meanings-k528.md` owns comparisons, unsupported fields and locator mapping |
| Product-specific change reasons can motivate a responsibility split | Cartwright, Horn and Lewis, [Extract Product Lines](https://martinfowler.com/articles/patterns-legacy-displacement/extract-product-lines.html), When to Use It / Understand the outcomes you want to achieve (fresh public primary read; A advice, R insurance report), via catalogue-evolution CE-28. General-form support for existing named reasons and divergence evidence only. Product labels, separate teams or different SLOs do not establish independent modification, explicit inputs, preservation or accepted owners. The full predicate remains; no product-line alias or route. `docs/catalogue-evidence/evolution-product-line-extraction-k524.md` holds comparisons and locator mapping |
| Separately supplied UI parts can be independently changed | Sam Newman's [UI Composition](https://samnewman.io/patterns/architectural/ui-composition/), opening description and implementation-options paragraph, fresh public primary summary read; via catalogue-evolution CE-09 (A). Consistent in general form with the existing independent-modification criterion only, not evidence that a particular split meets it. Named reasons, interfaces, preservation and a complete composition contract are not supplied. Independent deployment alone establishes neither change independence nor this route; UI Composition is not an alias |
| Diverging UI demands can put independently changing experience decisions in one backend | Sam Newman's [Backends For Frontends](https://samnewman.io/patterns/architectural/bff/), The General-Purpose API Backend / Introducing The Backend For Frontend / How Many BFFs?, fresh public primary read; via catalogue-evolution CE-07 (A for the recommendation; R for observed use at REA and SoundCloud). General-form support for the named-reasons precondition and split mechanism only. **Our mapping:** a BFF is a case of this entry when the backend's experience decisions actually change independently. The source permits similar experiences to share a backend; platform or team count alone establishes no complete predicate. Its use reports are not applications of this catalogue entry. Failure presentation, deployment and preservation remain unqualified here |
| Split a responsibility so that its children can be modified independently | DM C2 and DM-A report Bachmann, Bass & Nord 2007 (A); the report says its tactics derive from expert practice and omits their cost |
| Divergent change: one class changed in different ways for different reasons; remedy Extract Class; the need is often discovered late | DM C2 and DM-A report Beck & Fowler 1999 (A) |
| Gather things that change for the same reasons; separate those that change for different reasons | DM C2 and DM-A report Martin 2014 (A) |
| Truly independent edits could go to separate modules; dividing an existing program can increase complexity | DM-A reports Stevens, Myers & Constantine 1974 (A) |
| Separate presentation, domain and data modules often change together | DM-A reports Fowler 2015 (A/R) |
| The inverse smell's remedy is a merge that accepts a small dose of divergent change | DM-A reports Beck & Fowler 1999 (A); synthesis row EK9.2 |
| Co-change coupling explains fault proneness better than syntactic coupling | DM-A reports Cataldo et al. 2009 (M, abstract only); adjacent support for change-based signals, not for this move |
| The split is catalogued at the concept, class, component, endpoint and bounded-context scales, each time with the merge as its stated or paired inverse | The catalogue-moves register (CM-01 and §4) read Jackson's Split, the dual of Merge (NFM 2022 §3.1); the SEI report's Split a Responsibility (§6.1.1), whose merge is to "simply reverse the prior example" (§5.1); OORP's Split Up God Class; Context Mapper's AR-2 to AR-5, reverted by AR-7 "(may need multiple merges to completely revert)"; Stocker & Zimmermann's Extract Operation, which "is reverted by Merge Endpoints"; Bisig's ar/16; and Schwentner's Extract Bounded Context and Extract Specialized Service. It saw only the card of Fowler's Extract Class, "inverse of Inline Class", Cervantes & Kazman's slides for Split Module, and the names of Zimmermann's Split Component and Split Component Responsibility. All A. A catalogue's listing is not evidence that the move pays. Supports the `inverse-of` row; the multiple-merges caveat bears on recovery |
| The sources' before-conditions name reasons for change by client, by change, by owner and by volatility | Fowler, Large Class: "Look at whether clients use a subset of the features of the class. Each subset is a possible separate class." (ch. 3, open excerpt); OORP's detection list: "changes to the system always result in changes to the same class." and "the class has an unrelated set of methods working on separated instance variables." (Redistribute, L704, L712); Context Mapper AR-3: "The aggregates must be assigned to different teams." and AR-4: "The aggregates of the selected bounded context must have different likelihoods for change.". Via the catalogue-moves register, CM-01 (A). Supports the signals and the named-reasons precondition, not the observed-divergence condition: AR-4's likelihood is a forecast, which that condition does not accept (our reading). Jackson's overloading diagnoses ("false convergence", "denied purpose", "emergent purposes" and "piggybacking") drive a split by purpose and are recorded without an alias |
| The independence criterion at its primary, and what the split keeps | The SEI report, read in full: a split pays when "the children of the responsibility can be modified independently."; afterwards "The aggregate of the responsibilities is the initial responsibility", and external couplings go to the children "with a strength no greater than the original strength" (§6.1.1). Jackson: the combined function survives as a synchronisation, "Photocopying is still available as a synchronization of the two, but it is marginally less convenient." (§3.1). Via the catalogue-moves register, CM-01 (A). Supports the independence precondition, cited above through DM-A, and the obligation row for the combined behaviour. By our reading, Jackson's synchronisation is the concept-scale form of the facade |
| A published unit is split in stages behind a facade, and its callers move one at a time | OORP: "Incrementally redistribute the responsibilities of the god class either to its collaborating classes or to new classes that are pulled out the god class. When there is nothing left of the god class but a facade, remove or deprecate the facade." (L693), with its stages from a lightweight god class to a deprecated facade (L731, L747); Schwentner's forwarding sequence (Extract Specialized Service): a new class, the old class forwarding to it, callers migrated one at a time, the old implementation deleted; Stocker & Zimmermann's HTTP redirect or strangler-fig approach during migration (Extract Operation). Via the catalogue-moves register, CM-01 (A). Supports the Transition field's facade stopping state, and says nothing of a published promise: removing the facade drops it, whoever has moved. OORP's redistribution to collaborating classes is also CM-02's move, which the register records apart |
| A split costs effort and locality, and too many units raise maintenance cost | OORP: "Splitting up a god class is a long, slow and tedious process." and "Maintainers will no longer be able to go to a single god class to locate behavior to fix." (L767, L769); Bisig: "Avoid to create too many components. This will increase the complexity of your system and rise your maintenance costs." (ar/16); Jackson: split and merge "trade off simplicity and directness of usage on the one hand with flexibility on the other." (§3.1). Via the catalogue-moves register, CM-01 (A). Supports the Forces and the Costs |
| Splitting stable code that rarely changes is a questionable investment | OORP: "If the god class consists of stable, legacy code that rarely needs to be extended or modified, then refactoring it is a questionable investment of effort." (L784). Its Fix Problems, Not Symptoms splits a working component that blocks change and gives a stable component whose clients struggle a new interface instead (SettingDirection L214–218, via the register's CM-84). Via the catalogue-moves register (A). Supports the observed-divergence precondition and the baseline alternative. OORP's move for the stable case, Present the Right Interface (CM-14), was merged into [purposeful ports](entry-purposeful-ports.md) as evidence only, so no relation row is added |
| Parts that still share state after the split | Stocker & Zimmermann's pitfall: after an extraction, check that concurrent access from the two endpoints "does not cause issues such as lost updates, phantom reads, deadlocks" (Extract Operation). Via the catalogue-moves register, CM-01 (A). **Recorded, not adopted:** the entry states no condition on state the parts still share. By the register's inference such a split can create a `split-invariant` concern, and a precondition for it would be a material change. Where the parts hold the same instances, [split an entity between the contexts that use it](entry-split-an-entity-between-contexts-sharing-its-identity.md) specialises this entry and states the conditions for that case, one issuer of the shared identity and one writing part per shared attribute (CM-21), inheriting this entry's preservation condition whole, so that an observable lag in a copy is an authorised revision there, not preservation; this entry's own conditions are unchanged |
| At the specification scale, components that change together belong in one substate | Stepney, Polack & Toyn's Split a State into Substates: "Components that constrain each other, and components that change together, are candidates for being in the same substate." (§16.4), with their project's specification split into "four fairly independent sub-states" (§14.3). Via the catalogue-moves register §5.3 (A with R), which screens the Z refactorings as instruments; that row's disposition is `moves-unmapped-and-screened`'s. Supports the grouping rule cited from Martin |
| Too large and too small are both costs | Beck: "If elements are too large, each change will be more expensive than it needs to be. If elements are too small, changes will ripple across elements." (2009 essay and "Chunk Size"; full). *The Hard Parts*: "One common mistake many development teams make is focusing too much on granularity disintegrators while ignoring granularity integrators." (ch. 7; full). Via the catalogue-forces register, CF-73 (A). Supports the Forces: the price of more units and interfaces, and a merge as the cure for a split that proves wrong. No source measures the balance point. The conditions the register proposes with it are recorded, not adopted, in its CF-73 disposition |
| The grouping rule, the motive test and the independence criterion at their primaries, and the condition on which a split pays | Martin: "Gather together the things that change for the same reasons. Separate those things that change for different reasons." (2014 post; full), and his test by motive: "If you can think of more than one motive for changing a class, then that class has more than one responsibility." (the record cites his 2002 chapter on the principle, PPP ch. 9, and the 2014 post for the principle as a whole; full). The SEI report: "One common criterion for splitting a responsibility is that the children of the responsibility can be modified independently.", and "for changes that only affect a portion of the initial responsibility, splitting the responsibility reduces the cost." (TR-002; the record cites §5.2, §6.1.1 and §6.2.1 for the report as a whole; full). Via the catalogue-forces register, CF-02 (A). Martin's first sentence is the one DM C2 reports, and the SEI criterion is the one cited above through DM-A and CM-01: further readings of the same sources, not corroboration. The SEI condition supports the independence precondition. It bears on the cost of parts that prove dependent by negation only: the sentence says where a split pays, and the reading that it pays only there is the register's. The motive test supports the named-reasons precondition only. By our reading a motive that can be thought of is a forecast, which the observed-divergence precondition does not accept, as with AR-4 above |
| The rate of change is read from version control, and a rate is not a reason | *The Hard Parts*' code-volatility driver: "Objectively measuring the frequency of code changes in a service (easily done through standard facilities in any source code version-control system)" (ch. 7; full). Via the catalogue-forces register, CF-02 (A). Supports the observed-divergence precondition's source of evidence, the commits. As quoted it measures a rate for a service. It names no reason and does not say which part changed, so the purposes of the commits and the independence replay stay this entry's own. Khononov's caution on the same measure: "we are naturally inclined to infer volatility by examining historical commit frequency. However, this method is prone to inaccuracies." The record quotes it with no locator and no reason, and the register's access to him is summary, the book not read. It is recorded as his; the precondition also accepts stated change scenarios. Service Cutter's CC-4 Structural Volatility classifies data by "How often change requests need to be implemented affecting a nanoentity’s structure." (thesis §4.2; full), and by the register's account it is the criterion Context Mapper's AR-4 names as its reason. Via the register's CF-01 record, whose disposition leaves it to this entry (A). It is a frequency too, entered as a classification, and it names no decision that a reason varies. So it supports no field by itself and adds nothing to what AR-4's own sentence supports above; the record does not say whether the classification is observed or forecast |
| **Recorded, not adopted:** tests of belonging other than co-change, as near misses | The sources disagree on the test (register §4.2, to which CF-02's record points). By purpose: the SAiP slides' "Increase Semantic Coherence: If the responsibilities A and B in a module do not serve the same purpose, they should be placed in different modules." (summary), and *The Hard Parts*' scope driver, "Is the service doing too many unrelated things?" (ch. 7; full; CF-07's record). By co-access: Service Cutter's CC-2 Semantic Proximity, scored per use case, "SCORE_WRITE_ACCESS: 10 SCORE_READ_ACCESS: 3" (the record cites thesis §4.2 for the criterion; full), which by the register's account Context Mapper's AR-2 names as its reason. Beck reports the purpose test and questions it: "What exactly does “functionally related” mean?" (newsletter; summary). Via the register, CF-02 and CF-07 (A). The register proposes the purpose and co-access tests as near misses, and neither is adopted. A reader could take the route to hold on such a test, as the near miss above shows for a split by kind of code, and the route's first clause denies it, since a purpose or an access pattern is neither a change history nor a stated change scenario. But the sources give one-line criteria with no case, so they tell a reader nothing that the near miss above does not, and a second near miss would be a material change. The disagreement is recorded: this entry takes the co-change side. Context Mapper's AR-2, a split by features, gave no alias (the register's CM-01 disposition) |
| **Recorded, not adopted:** a search for notes as evidence of divergence, and a split of the interface alone as a variant | Beck: "you can find coupling by grepping for “make sure” in your code base" (newsletter; summary), which the register proposes as an observation for the observed-divergence precondition. The search finds elements that must change together, which is not divergence; [merging units that change together](entry-merge-units-that-change-together.md) records it. Martin, of responsibilities whose interfaces are separated and whose implementation, by the register's account, is coupled again: "This is not desirable, but it may be necessary." (the record gives no locator; full). The register proposes it as a variant of this entry. By our reading the independence precondition fails where the implementation stays coupled, and a variant that keeps one implementation would change the mechanism. Separate interfaces onto one implementation is the register's CF-41, since admitted as [giving each client group its own interface](entry-give-each-client-group-its-own-interface.md), which cites the sentence and states what chooses between the two entries. Via the register, CF-02 (A) |
| **Recorded, not adopted:** structural cohesion, a name and a role mix as signals, and a leftover-cohesion check | The register proposes three signals and one check (CF-07 and §8.1). It says itself that this entry's predicate asks for change history or scenarios, so that a structural signal is evidence to look for them and not a substitute, and it finds no source that ties structural cohesion to change cost. None is adopted, and no field is credited with these sources. Disjoint method and field clusters: Riel's "Spin off non-related information into another class (i.e. non-communicating behavior)." (heuristic 2.10), where non-communicating behaviour is "methods which operate on a proper subset of the data members of a class" (3.4) (1996 list; summary). By our reading this is the observation OORP's detection item gives above. A structural pattern does not show the route's first clause, a unit changed for distinct reasons, and a new signal would be a material change. A name: Riel's "Be very suspicious of an abstraction whose name contains Driver, Manager, System, or Subsystem." (3.2; 1996 list; summary) tests a unit by its name. A name is spelling, which the observed-divergence precondition does not accept, and [merging units that change together](entry-merge-units-that-change-together.md) refuses Riel's 3.9 on the same ground. *The Hard Parts*' "if a service is too hard to name because it’s doing multiple things, then consider breaking apart the service." (ch. 7; full) judges what the service is for, as its scope driver does, and a purpose is no change evidence (the row above on tests of belonging). The same chapter limits that driver: cohesion "is nevertheless highly subjective when it comes to services". A role mix: Wirfs-Brock asks "Is it perhaps taking on too many behaviors by assuming both a coordinating role as well as performing a useful service?" (the record cites her 1992 article and 2006 notes as a whole; summary). It is a structural observation too, and shows no change for distinct reasons. Her "Common blends: service provider and information holder, interfacer and service provider, structurer and information holder." are recorded as hers; the list does not include the mix she asks about. The check: *The Hard Parts*' "always check to see if strong cohesion can be formed with the “leftover” functionality." (ch. 7; full). By our reading it is consistent with the falsifier for a part that no reason owns, which binds the remainder as it binds every part. It speaks of cohesion where the falsifier speaks of reasons, and it adds no check. The register proposes it for every split entry. It is recorded here only, since the sentence states no case that bears on another entry's conditions. Via the register, CF-07 (A) |
| Each reason for change is named, as a specific change | The SEI report: "Modifiability, as a concept, is not sufficiently specific to aid designers. They must know what specific modifications are expected in order to apply the appropriate tactics that will allow for those modifications.", and "We must be specific about the expected modifications whose cost will be reduced by the use of tactics." (TR-002; the record cites §4 and §6 for the report as a whole; full). Via the catalogue-forces register, CF-90 (A). These are general statements about the report's tactics, of which this entry's split is one, and they state no case of a unit changed for two reasons. They support, in general form, the named-reasons precondition only. By our reading an expected modification that is not stated as a requirement is a forecast, which the observed-divergence precondition does not accept, as with the motive test above. They are a further reading of the report that the rows above cite, not a second source. The register proposes a well-formedness precondition that the change scenario is named. This entry's first precondition already is one, so nothing is added. **Cited in this entry only, a visible trade-off.** The register names [hiding a changeable decision](entry-hide-a-changeable-decision.md) beside this entry, and the sentences would fit that entry's request for change history or stated scenarios as well in general form. They are cited here because this entry's first precondition states the naming as written, with the type the register proposes. Beck's limit on the criterion, "The unpredictability of changes renders it impossible to statically determine the “best” design for a system." (newsletter; summary), is consistent with the observed-divergence precondition's refusal of a forecast, and no more. **Recorded, supporting no field:** the SAiP slides' list of where likely changes come from, "technical, legal, social, business, and customer forces." (summary), which is a prompt for stating scenarios and shows no change; and Richardson's order of work, "The service architecture is designed incrementally, one operation at a time. First, you rank the operations by descending importance." (Assemblage step 3; full), which ranks operations, not changes, and is a step of the calling process. No source says how many scenarios suffice |
| The unit's combined behaviour is retained, composed from the parts, read against a test of a module's division | Parnas, Clements & Weiss ask of a module's division that its submodules admit "convincing arguments that the submodules have no overlapping responsibilities and that they cover all of the responsibilities that the module is intended to cover." (ICSE 1984 edition; the record cites goal (g) and the module guide; full). Via the catalogue-forces register, CF-91 (R: the A-7E redesign). The second half supports the obligation row for the unit's combined behaviour, as the SEI report's sentence on the aggregate of the responsibilities does above. The first half is consistent with the Contracts, in which each part holds the decisions of one reason, and no more: the sentence does not say by what the submodules are divided. Wirfs-Brock's guideline "Don't overlap responsibilities", with the one sentence the record quotes from it, "It isn't necessary to build in overlapping responsibilities unless your system explicitly demands redundancy." (2006 notes; summary), is consistent with the Contracts in the same way and no more. Its exception, redundancy that the system demands, has no case and is recorded as hers; this entry states no such exception. **Recorded, not adopted:** the test as a check, which the register proposes for every split entry. This entry checks by comparing behaviour and by replaying changes. An argument that the parts cover and do not overlap would be a further check, which is a material change. It is recorded in this entry only, a visible trade-off, as the leftover-cohesion check above is: the register does not say which split entries it means. The same record's report of working without a module guide is cited in [hiding a changeable decision](entry-hide-a-changeable-decision.md), which already gave it through DM-A. The form of CF-91 that the register calls new, an owner invented for a responsibility that no domain concept can hold without harm to cohesion or coupling, is not an entry and is cited for nothing here (the evidence register's CF-91 disposition) |
| A split along technical layers (the near miss, the Costs' sentence on a split along the kind of code, and the row above on presentation, domain and data modules): what the microservice anti-pattern catalogues say of it at the scale of services, where they disagree with this entry, and what was reported of it | Taibi, Lenarduzzi & Pahl's Wrong Cuts: "Microservices should be split based on business capabilities, not on technical layers (presentation, business, data layers)." (author version, Table 1.4; full access). Our reading, clause by clause. The second clause names the three kinds of code that the near miss's parts are. It is consistent with the near miss and with the Costs' sentence, and no more: it is a rule with no case, and names no change that crossed the layers, which is the fact the near miss turns on. **A disagreement in part, which stands.** The rule refuses every cut by layer, where this entry refuses one whose replayed changes touch every part: the independence precondition replays changes against the proposed parts, whatever the parts are called. The Entanglement's report module, which changes with the tax rules and again with the page layout, would be cut between a rules part and a presentation part. The route admits that cut where the two kinds of change stay apart, and the rule would refuse it. This entry keeps its test by replayed changes. The rule is one table cell and gives no case of a cut by layer that paid or failed, so it narrows no claim here. The first clause prescribes a cut by business capability. The paper does not define one, by the register's account, and by our reading a capability is a test of belonging by purpose, which the row above on tests of belonging records as not adopted. Tighilt et al.'s Wrong Cut prescribes the same cut, in the register's paraphrase, and states a cost of it: new "functionality that spans multiple business capabilities requires coordination and efficient communication tools between teams." (§4.1.1; full access). As far as it says that some functionality spans the parts of the cut it recommends, it is consistent with the Costs' sentence that the parts may prove dependent and with the falsifier for a change that touches every part, and no more. No field here counts the coordination between teams that it names: the second signal has two teams that review one unit before a split, and the obligation row has the parts' owners. [Grouping services behind a domain gateway](entry-group-services-behind-a-domain-gateway.md) has a change that reaches several teams in its route and first signal, for one capability spread over several services, where this sentence has functionality that spans several capabilities. It is recorded as its authors', and no cost is added. This entry already keeps a unit whole, or counts a cost of dividing it, in these fields: the route's clauses and the preconditions for named reasons, observed divergence, independence and preserved behaviour, whose failure leaves the unit as it is; an owner who does not accept a part; the boundary effect's owed regroup, the contraindication for parts that would change together and the regroup and inverse relations, as far as each keeps or restores the unit; the near miss and the contrast; the Forces' price of more units and interfaces and their warning that dividing a program can increase complexity; the four sentences of the Costs; the obligation to keep the parts' interface stable; the falsifiers; the recovery; and the baseline relation. The nearest of them is the Costs' sentence on parts that prove dependent. **What was reported of the anti-pattern.** 15 of Taibi et al.'s 27 interviewees reported it, at a median perceived harm of 8 of 10, which the register gives as sharing the study's highest: "Wrong Cuts, Cyclic Dependencies, Hardcoded Endpoints, and Shared Persistency are still considered the most harmful issues." That is a count of interviewees and of the harm that they perceived. The authors say that the rating "is only based on the perception of the practitioners and needs to be empirically validated." It measures no cut, and the register found no study of any microservice smell that asks owners whether detected instances were intended, or that follows services with one (its §6). **A layered design in which another smell was judged harmless.** Three developers of one industrial system judged 2 of 3 instances of scattered functionality harmless, in a sample that the authors picked. The authors, not the developers, say that such smells point out defects in an organisation by feature, an "organization which is desirable in some cases, but not when the actual design is layered." (Arcelli Fontana et al. 2020; via the register's CS-01 record, whose disposition handed it here, and quoted also in [merging units that change together](entry-merge-units-that-change-together.md)). The organisation is of packages, not of services, and the judgement is that the smell is no problem, not that the layering was intended. For the near miss it shows nothing either way: it does not say whether that system's changes crossed its layers. **Cited in this entry only, a visible trade-off.** The third contraindication of [merging units that change together](entry-merge-units-that-change-together.md) holds the same case for units that are already split, and Taibi et al.'s rule fits it as well in general form. The rule is cited here because it is worded as a rule for a split and names the three layers of this entry's near miss. Where no quotation is given, a figure is the register's report. Via the catalogue-smells register, CS-13 (M for the two studies by that register's grading: 27 interviews, and 27 papers with 67 open-source systems and no count per entry). No near miss, contraindication, cost or signal is added |
| **Recorded, not adopted:** the symptoms of a wrong cut, and a detector's or a language model's report of one, as signals | Tighilt et al. give four symptoms of a Wrong Cut: "(1) high microservice coupling; (2) process calls; (3) front-end/ORM microservices; or, (4) deployment dependencies." (§4.1.1; full access). None is added as a signal. As quoted each is two or three words with no case, and the record defines none of them. By our reading each describes services as they stand after a cut, where this entry's signals describe a unit not yet split, and none shows a unit changed for distinct reasons, which the route's first clause asks. By our reading the fourth is nearer the signals for units that release or deploy together, which three of the entries that route `over-split` carry; it is cited in none. Taibi et al. give no way to recognise the anti-pattern (the register's report). **What detectors found**, as limits on recognising the structure and not as support for a signal. *A detector's reports*, which the register files with judged instances in its §4.3 and under agreement in its §4.6. Walker, Das & Cerny, whose static detector covers it: "Wrong cuts depend on the business logic and, therefore, nearly impossible to automatically detect without extrapolating a deep understanding of the business domain." On a benchmark that they judged well cut, their detector reported two; the count by hand was the detector's authors' own. *Precision against a benchmark's labels.* Of three language models against a labelled benchmark, one "attains 100% precision but only 20% recall, whereas Gemini reaches 100% recall at the cost of a much lower precision (42%)" (De Luca et al. 2026, a preprint). The register gives the oracle as the benchmark's labels, and says of the detector studies that they check presence (its §6). No oracle here judged harm, so no precision is cited for a signal, and no signal is added. Via CS-13 (M for Tighilt et al. by that register's grading; it gives the detector studies no letter). The record's class-scale sources, a class that is an operation and a tree-shaped dependency graph, support no field here; the evidence register's disposition for CS-13 gives each with its reason |
| **Recorded, not adopted:** a hub as a signal, and a utility or infrastructure unit as a near miss | The design-smell authors' Hub-like Modularization: "This smell arises when an abstraction has dependencies (both incoming and outgoing) with a large number of other abstractions." (the book's 5.4, from a summary). The register proposes the hub as a signal. It is not added. A count of dependencies is a structural observation, and shows no unit changed for distinct reasons, which the route's first clause asks. The row above on structural cohesion refuses a structural signal on that ground, and a new signal would be a material change. The detectors that flag hubs use rules that differ in kind and in threshold. Azadi, Arcelli Fontana & Taibi, who survey the tools, and Bakhtin et al., who ran several methods on 25 open-source systems (a preprint), each report that the results differ. **What was made of flagged hubs** (the register's reports; three judgements that are not one kind). Of 209 services that one or more methods flagged, two of the preprint's authors judged 114 not to be hubs, and 51 to be infrastructural hubs, such as eureka, consul or a configuration server, which their function requires to connect to every other service. The one package-level hub that three developers of an industrial system were shown was a package of utility classes, which they judged no problem (Arcelli Fontana et al. 2020; one instance, in a sample that the authors picked). Sas, Avgeriou & Uyumaz 2022 write that hubs can be intentional design choices, as some of their interviewees said, and that this could be a double-edged sword. The register's record holds no measured effect of dividing a hub. **The near miss.** The register proposes the utility or registry unit as a near miss. It is not adopted. No clause of the route denies a unit for the number or the kind of its dependents: where such a unit is changed for distinct reasons and its parts can be modified independently, the route admits it, and where it is not, the first clause fails as it does for any unit. The fact that the sources give, that the unit's function requires its dependents, is one that no clause reads. A second near miss would be a material change. The row above on a split along technical layers lists the fields in which this entry keeps a unit whole. The nearest of them are the route's first clause and the baseline relation: a unit that many depend on and that is not changed for distinct reasons is left as it is, on the ground that it shows no divergence, and not on the ground that its dependents are intended. **A cost.** Azadi et al. warn that a god component that is split badly becomes a hub, through the dependencies that the split creates (in the register's CS-04 record). The warning is consistent with the Forces' sentence that dividing an existing program can increase complexity through overlapped code and interrelationships, and no more: it is asserted with no case. **A remedy that names this entry's alias.** The detector paper of one of the design-smell authors: "The smell can be refactored either by splitting the hub class using “extract class” or in some cases by applying “chain of responsibility” pattern". Extract Class is an alias of this entry. The sentence names it for a unit with many dependencies and states no reason for change, so it shows no clause of the route, and is consistent with the mechanism on the refactoring's name alone. Chain of responsibility is a solution pattern, which the register hands to `catalogue-solutions` (its §8.2). Via the catalogue-smells register, CS-55 (A for the catalogues; M for the studies, by that register's grading). No signal, near miss, contraindication or cost is added. The same record's history-based pattern, a much-used file that changes often with its users, is in the Evidence of [giving each client group its own interface](entry-give-each-client-group-its-own-interface.md), where the register proposes it, and the evidence register's disposition for CS-55 has the quotations and the tests for a near miss |
| The price is more units and interfaces (the Forces and the Costs, and the row above on a split's effort and on too many units): where one smell catalogue says that a unit too small to pay for itself comes from | Jerzyk & Madeyski say of their Lazy Element that it can come from aggressive refactoring in which a class's functionality was truncated (the catalogue's entry; full access). Via the catalogue-smells register, CS-40 (A), which proposes the statement as a force for every split entry. It is consistent, in general form, with the price that the Forces and the Costs name, and no more. It is one line with no case, it names no reason for change and no part, and it shows none of the failures that the Costs state: a forecast, a cut along the kind of code, or parts that prove dependent. So no force and no failure mode is added. This entry's check has a falsifier for a part that no reason owns, and the row above on structural cohesion records *The Hard Parts*' check of the leftover functionality beside it; a part too small to pay for itself is neither. **Recorded in this entry only, a visible trade-off.** The register does not say which split entries it means. Many entries have a Boundary effect that separates, and the statement gives no fact that picks one of them. It is recorded here as the catalogue-forces register's balance of too large and too small was (the row above from CF-73), in the entry whose inverse is the merge. The proposal also names a statement of Tighilt et al. The register's record for CS-40 does not hold it; its record for CS-04 has, in the register's paraphrase, their warning that a split of services must not produce nano services, which is that candidate's slice's to place. The evidence register's disposition for CS-40 has the quotation |
| **Recorded, not adopted:** a force for every split at the scale of services | Nygard says that the more a system moves towards many smaller services, integrates with outside providers and is built interface-first, the worse it gets (summary access, by the register's source table). The catalogue-smells register's CS-44 says that he says it of the first of his anti-patterns, which the sentence does not name, and proposes the remark as a force for every split at the scale of services (R, by the register's grading). It is recorded in this entry only, as the row above from CS-40 was and for its reason: the register does not say which entries it means, and this entry is catalogued at the scale of bounded contexts, among others, and has the merge as its inverse. It is one sentence with no case. It does not say what gets worse, and it names none of the costs that the Forces and the Costs here state: more units and interfaces, a forecast, a cut along the kind of code, and parts that prove dependent. So no force and no failure mode is added, and no field is credited. The evidence register's disposition for CS-44 has the quotation |
| Divergent change in the second edition of Fowler's book and in another smell catalogue (the Entanglement, the route's first clause, the third signal and the named-reasons precondition), and the remedy that he gives by case | Fowler, with Beck, in the second edition's chapter on smells: "Divergent change occurs when one module is often changed in different ways for different reasons." (*Refactoring* 2nd ed., ch. 3; the publisher's excerpt, read in full by the catalogue-smells register; A). It is what the Entanglement's opening sentence says, less the word often. It is a further reading of the authors whom the row above cites for the first edition through the survey, at its source, and no second source. He has a maintainer recognise the smell by saying which functions change for each cause, three for a new database and four for a new financial instrument. That is consistent with the third signal, with the scenario arm of the route's first clause and with the named-reasons precondition, whose evidence is a list of the reasons and of the elements that each touches, and no more. The sentence does not say whether the two scenarios are stated requirements, changes that occurred or the maintainer's expectation, and by the rows above on the motive test and AR-4 the observed-divergence precondition does not accept the last. **Recorded, not adopted:** the recitation as the form that the first signal takes, which the register proposes; the sentence names no history. The *Interface Refactoring Catalog* describes an endpoint that mixes domain concepts, and infers that it will change for more than one reason (its smell index; full access). That is consistent with the route's first clause, and no more: it shows no change, and by our reading a concept is a test of belonging by purpose (the row above on tests of belonging). Its recognition of a smell by frequent modification in the version history is a rate, and names no reason (the row above on the rate of change). The design-smell authors' definition of a smell by the number of an abstraction's responsibilities is credited to no field; the row below on size has the like. **The remedy, by case.** Fowler conditions it on how the two aspects relate. Where one follows the other he names Split Phase, with a data structure between the two. [Splitting into phases](entry-split-into-phases.md) holds that rule, in its route's sequence clause, its sequence precondition and its first contraindication, and its Relations send the other case here. Where the calls go back and forth he creates modules and divides the processing between them by Move Function. That sentence is consistent with this entry's mechanism, and no more. It is said of the smell, a module changed for different reasons, which the route's first clause asks to be shown, and it states no independence of the parts and no interface between them. This entry has no field that asks whether the reasons form a sequence, and by our reading its positive case is one; a note in the evidence register gives the point to the maintainer. Via the catalogue-smells register, CS-03 (A). No alias, signal, precondition, contraindication or relation is added |
| The first signal, a change history that shows unrelated purposes: what one study found of detecting divergent change from the history and from structure | Palomba et al. 2013 identified 14 instances of the smell by hand, and compared a detector that mines the change history with one that reads structure. By the register's report the history detector found 79% of the instances and the structural rule 7%, and the two shared none of their correct instances (five systems by the record; the register's §4.2 gives the study eight projects, and an oracle built by master's students). The record files it under agreement. The record does not give the detector's rule. By the register's §5.1 it mines association rules from the history, which by our reading shows which elements change together and not what a commit was for; the signal asks for both. So the detector's rule is not the signal, and no limit on the signal is drawn from the study. The oracle is a judgement that the smell is present, and no precision is cited (the register's §4.5). As far as it goes, the finding is consistent with this entry's reading of the history in place of structure, and no more. The record holds no measured effect of the smell alone: the effect studies pool it with the smells of size, which the row below on size gives. Via the catalogue-smells register, CS-03 (M for the study, by that register's grading). The signal is left as written |
| **Recorded, not adopted:** a cohesion metric as a signal, the early days of a program as a reason to hold the observed-divergence condition unknown, and forced coupling as a contraindication | The catalogue-smells register's CS-03 gives the first as recognition and proposes the other two. *A metric.* The design-smell detector flags a type by a cohesion metric above a threshold (Sharma et al. 2020, as the register reports it). It is a structural observation, and the row above on structural cohesion refuses one as a signal, since it does not show a unit changed for distinct reasons. By the register's report Multifaceted Abstraction was 0.3% of the design smells that the co-author's detector found in 1,988 repositories (Sharma et al. 2017); the record files the figure as frequency under a metric rule and does not give that detector's rule. Riel's non-communicating behaviour and *The Hard Parts*' naming test, which the record also gives, are in that row already. The record adds the chapter's own limit on the test, that single purpose is left to individual opinion, which is consistent with the refusal there. *The early days.* Fowler says that where the lines between contexts fall is seldom clear while a program is young, and that they keep moving as it grows. The register proposes it as a reason that the observed-divergence precondition may be unknown, and not failed. The sentence is consistent with that precondition's cell, in which the need is often seen only late, with the contrast and with the baseline relation, and no more: it does not say what to do while the lines are unclear. The [guide](guide.md) already keeps an unknown condition apart from a failed one, and lets only a quality-only unknown make a move a bounded probe. Here the divergence is also asked by the route's first clause and by the named-reasons precondition, so by the guide's rule an unknown divergence is not quality-only, and the split would not apply while it is unknown. This entry's contrast takes a new module, with no second requirement and no change that touched one part alone, as a failure of the condition, and that is not changed. *Forced coupling.* The row above on a split of the interface alone quotes Martin's sentence that keeping responsibilities coupled is not desirable and may be necessary. The record adds his next one, that reasons of the hardware or of the operating system often force a coupling that one would rather not have. It names a kind of ground. By our reading it is consistent with a failure of the independence precondition where the implementation stays coupled, as that row reads the first sentence, and no more. The alternative that the register has him give, separate interfaces onto one implementation, is [giving each client group its own interface](entry-give-each-client-group-its-own-interface.md), which cites the first sentence and states what chooses between the two entries. A contraindication would be an added field, which is a material change, on a sentence with no case, and none is added. Via the catalogue-smells register, CS-03 (A; M for the detector's figures, by that register's grading) |
| **Recorded, not adopted:** a unit's size, its share of a system's behaviour, its control of other units, the number of its developers and its name as signals; a large unit that is intended as a near miss | The catalogue-smells register's CS-04 collects the smells that are found by size or concentration: the large class and the god class, The Blob, the god component and the megaservice. It proposes that the split entries say that size alone is not their signal, and that they take the intended large unit as a near miss. **Size is no signal here.** No signal of this entry reads a unit's size, and none is added. The register asks this of the split entries without saying which; it is recorded in this entry only, a visible trade-off, as the rows above from CS-40 and CS-44 were. A count of lines, methods, classes or concerns is a structural observation, and shows no unit changed for distinct reasons, which the route's first clause asks; the rows above on structural cohesion and on a hub refuse a structural signal on that ground. The catalogues' definitions of these smells, by a share of the responsibilities, a number of concerns, a degree of control or a division that could go further, are credited to no field. The entry that specialises this one, [splitting an entity between the contexts that use it](entry-split-an-entity-between-contexts-sharing-its-identity.md), does carry its source's before-condition, an entity that has become too big, as a signal, and says there that the size alone does not meet the predicate. The detectors' thresholds differ by tool, by the register's account no two sources share a size at which a unit should be split, and Fowler declines to give one. Taibi et al.'s recognition of a megaservice by its several developers or teams is in the evidence register's disposition for CS-04, and is cited for no signal here. Riel's test by a name, OORP's by change and Fowler's by the clients' uses are in the rows above. **What was found of units flagged for their size**, by the kind under which the record files each, as findings on a rule that no signal here states. *Judged, under judgements that are not one kind.* Vaucher et al. 2009 followed detected god classes through the releases of two systems, and write that some are created by design, where a problem is not easily decomposed or efficiency is required. In one system 66% kept a constant profile, most of those played a part in a design pattern, and developers corrected 12% (the authors' judgement, with one primary developer asked). Arcelli Fontana et al. 2016 name instances that are imposed or inadvertent, among them a visitor with many operations, a class that implements a large toolkit interface, generated parsers and model classes and a faithful port, in a meta-synthesis with no rates. Three developers of one industrial system judged two of four god components to be no problem, in a sample that the authors picked (Arcelli Fontana et al. 2020). Sas et al. 2021 write, of 21 practitioners in three companies, that the god component is perceived as among the most important smells and that its size often happens by design, and, of two architects, that they saw no technical value in splitting one. *Agreement.* Two detectors' agreement on god classes ran from 0.23 to 0.62 (kappa) on one system (Arcelli Fontana, Braione & Zanoni 2012). Against an expert list of 12 in two small systems, tools reported 98, 33 and 20 (Paiva et al. 2017). Sharma & Spinellis note three definitions of the term. *Measured effect, which the studies leave open.* Sjøberg et al. 2013 found no smell of twelve associated with more effort once file size and the number of changes were counted, the god class among them (the effort of six hired developers on 298 files in four systems). Abbes et al. 2011 found that one anti-pattern did not significantly lower developers' performance in comprehension, and that two together did. Against them, Khomh et al. 2012 found classes in any of 13 anti-patterns more change- and fault-prone over 54 releases of four systems, not for every anti-pattern or system, and report that size alone does not explain it. Palomba et al. 2018 found a class's change-proneness higher while it had a smell, in a sentence in which the record does not name the smell (395 releases of 30 projects; the study says that a smell is not the direct cause of fault-proneness). *What tracked severity.* In the industrial study the developers' perception of a god component's severity followed its lack of cohesion and not the number of its classes. No precision is cited: the register's §4.5 asks that none be cited for a signal unless its oracle judged harm, and the record names no such oracle. No study measures a split. Sjøberg et al. infer that refactoring classes with the smells that they studied is unlikely to reduce effort, which is an inference from effort on files in which smells were detected. The classes are not shown to be units changed for distinct reasons, so it is adjacent evidence against splitting a class because it is flagged, and bears on no claim here. **The near miss.** Not adopted, on the three tests for a proposed near miss that the evidence register's catalogue-forces block states; the evidence register's disposition for CS-04 walks through them. The register's case is a large or central unit of which two reasons for change are not shown. The route's first clause denies it as it denies any such unit, and no source supplies a fact that a clause reads: the register's fact is how the unit came by its size, and the sources' is the cause of the size, a pattern, a framework, a generator or a port. The classes that the sources name are denied by no clause: such a unit can be changed for distinct reasons, and no clause reads why it is large. For a stable unit that rarely changes OORP supplies the fact, and this entry reads it in the baseline relation and not in the route (the row above on stable code). The row above on a split along technical layers lists the fields in which this entry keeps a unit whole or counts a cost of dividing it. The nearest of them are the route's first clause, the observed-divergence precondition and the baseline relation: a large unit of which two reasons are not shown is left as it is on the ground that it shows no divergence, and not on the ground that its size is intended. Notes in the evidence register give the maintainer the classes that the route does not deny, and the stable unit. Nygard's remark that a system some would call a monolith may be well factored and simply have a lot of responsibility, which the register gives as his near miss for a hub-shaped system, is the same case: it gives no observation by which to tell such a unit from one to divide, so it is recorded here and not adopted as a near miss. It is consistent with the route's first clause, which asks for distinct reasons and not for size, and no more (the catalogue-smells register's unmapped CS-U2; R, by that register's grading). Via the catalogue-smells register, CS-04 (A for the catalogues; M and X for the studies, by that register's grading). Every finding here is the register's report, and the evidence register's disposition for CS-04 has the quotations. No signal, near miss, contraindication or cost is added |
| A split's costs and limits (the Forces, the Costs and the baseline relation, and the rows above on a split's effort, on stable code, on a hub and on too large and too small): what the smell catalogues and the studies of god classes add | OORP, in the passage that the row above on a split's effort quotes, says also that the number of classes will increase. That states, for classes, the first half of the Forces' price, more units and interfaces (full access; R by the catalogue-smells register's grading and A by the catalogue-moves register's). Its condition for leaving a stable god class is quoted in the row above on stable code. For a god class whose clients change, it says that the clients should be shielded from it. The register maps that to [giving each client group its own interface](entry-give-each-client-group-its-own-interface.md) or to [purposeful ports](entry-purposeful-ports.md) by case, which is its inference. The sentence names no group of clients and no external mechanism, so it shows no clause of either route; it is consistent with the baseline alternative as that row has it, and no more. Vaucher et al. say that correcting a god class may move the problem to another class, and Azadi et al. that a god component split badly becomes a hub (the row above on a hub). Each is consistent with the Forces' warning that dividing an existing program can increase complexity, and no more: the first speaks of a problem that moves and the second of dependencies that a split creates, where the warning speaks of overlapped code and interrelationships. Sjøberg et al. say that reducing the functionality in one file gives more files or larger other files, which is consistent with the Forces' price of more units, and no more, since it allows larger files in their place. Azadi et al. also say of a god component that its dependency structure can be healthy, since a change in it promotes none in other classes. The harms that the Entanglement names are inside the unit, and this entry claims no change that spreads to other units, so the sentence contradicts nothing here and is recorded as theirs. Tighilt et al. warn, in the register's paraphrase, that a split of services must not produce nano services and that a merge must not produce a mega one. That is the balance of the row above from the catalogue-forces register's CF-73, at the scale of services. **Recorded, not adopted:** the hub as a failure mode and stable code as a contraindication, both of which the register proposes. The row above on a hub grades Azadi et al.'s sentence against the Forces, and this entry reads the stable case in its baseline relation; either would be an added field, which is a material change. **Recorded as its authors' own:** an efficiency requirement as a reason to keep a unit whole (Vaucher et al., one clause with no case). No field of this entry names a bound of time or memory that a split would break. Via the catalogue-smells register, CS-04 (A for the catalogues; R for OORP; M for the studies, by that register's grading). No contraindication, cost, failure mode or relation is added |
| The observed-divergence and independence conditions, the layer-split near miss and the `either` routing answer | New synthesis from the sources' failure statements |
| Retiring a published facade, or letting a published operation, element, read or guarantee lapse, drops it whoever has moved | New synthesis from the guide's Conditional fields rule that an application which can stop a provider delivering a published outcome records it as dropped, whatever the consumer inventory shows. No source states this for a split; the sources' facade removal (above) names no promise. Authored accounting, not a source claim or a result |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

All mechanism sources are advocacy-level (A): one survey's corpus (DM-A), and
the move catalogues read by the catalogue-moves register. No source measures
whether splitting by reason for change pays off.

**What each source preserves.** The catalogues disagree on what a split keeps,
and say so. Fowler's refactorings keep observable behaviour. Zimmermann's
architectural refactorings keep "scope and functionality", and Stocker &
Zimmermann's later account says an architectural refactoring preserves only
"intended semantics", which "allows more radical changes", while an API
refactoring keeps the "feature set and semantics" but "can affect the API
behavior as observed by clients". The SEI report states that the children
together are the initial responsibility. Context Mapper guarantees only a
model that "compiles without errors", and says "Whether an application of such
an AR improves the architecture or not depends on the knowledge of the user."
Jackson's Split states what the split concepts permit, not what they preserve.
This entry's preservation precondition is its own. It rests on the code-scale
sources, and a tool that applies AR-2 to AR-5 does not discharge it
(catalogue-moves register §8.1; our reading). The catalogue-forces sources
cited here (CF-02, CF-07, CF-73 and CF-90, with Service Cutter's CC-4 from
CF-01's record) are criteria and heuristics: they judge where a boundary
should fall and preserve nothing. Parnas, Clements & Weiss's test from CF-91
asks that a module's submodules cover its intended responsibilities, as the
SEI report says that the children together are the initial responsibility. It
is a test of a design's parts, and this entry's preservation precondition,
the unit's observable behaviour, remains its own. Wirfs-Brock's guideline
from the same record is a rule and preserves nothing. The catalogue-smells
register's record for CS-13 describes an anti-pattern, its symptoms and what
was reported of it, and states no preserved property. Its remedies are rules
for where a cut should fall, and preserve nothing. Its record for CS-55
describes a hub and what was made of flagged instances, and states no
preserved property.
Its record for CS-40 describes a smell and names one cause of it, and states
no preserved property.
Its records for CS-03 and CS-04 describe smells, how each is recognised and
what studies found of them, and state no preserved property. The remedies
that Fowler gives by case in the first are refactorings of his, whose
invariant is given above.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.1 row C2; the underlying survey
`docs/research/decomposition-moves-a.md` row 2 of its move table, its
change-based coupling paragraph (Beck, Beck & Fowler, Martin, Cataldo), its
splitting and regrouping paragraphs (Parnas 1979, Stevens, Myers & Constantine,
Beck & Fowler, Fowler 2015) and its move list citing Bachmann, Bass & Nord
2007; and `docs/research/design-iteration.md` §7.1. Access is
survey-mediated, not a fresh primary-source read. No primary text is quoted
beyond short phrases the surveys quote.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-01,
CM-84's OORP routing, §1 (access and licences), §4 (inverse pairs), §5.3 (the
Z catalogue) and §8.1. Its access was full for Jackson's paper, the SEI
report, OORP, Context Mapper, Bisig, Stocker & Zimmermann and Schwentner;
summary for Cervantes & Kazman's slides, Fowler (a card and the chapter 3
excerpt) and Feathers (contents, index and the 2002 paper); and names only for
Zimmermann's table. The quotations are the register's, which it checked
against its saved source texts. OORP is CC BY-SA, Stocker & Zimmermann's
catalogue is CC BY-ND and the books are summarise-only, so nothing here adapts
their wording. The names that gave no alias are listed in the register's CM-01
disposition, each with its reason: Jackson's Split, Context Mapper's AR-2 and
AR-5, Bisig's ar/16, Zimmermann's Split Component, OORP's Split Up God Class,
Stocker & Zimmermann's Extract Operation, Schwentner's extracts, and Feathers's
reading of responsibilities before Extract Class. TRIZ's segmentation analogy
(§5.3) supports no claim.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-73
and §1. Access was full for Beck's essay and *The Hard Parts* chapter 7. The
quotations are the register's, and both are summarise-only, so nothing here
adapts their wording. No alias.

A second catalogue-forces merge used the split side of CF-02, CF-07 and
Service Cutter's CC-4 from CF-01's record, with the register's §1, §4.2, §5.2
and §8.1. Access was full for Martin's postings, the SEI report, *The Hard
Parts* chapter 7 and Service Cutter's thesis, and summary for the SAiP slides,
Beck's newsletter, Riel's list, Wirfs-Brock's article and notes and Khononov.
Only CF-02's sources support a field; CF-07's and CC-4 are recorded and
support none.
The quotations are the register's, which it checked against its saved source
texts. Service Cutter's criteria data, Context Mapper's pages and the SAiP
slides permit adaptation under their terms, and the rest are summarise-only;
nothing here adapts any source's wording. No alias was added: the Single
Responsibility Principle already was one, and the other names (code
volatility, Semantic Proximity, Structural Volatility) are criteria. The
sources that the records list without a quotation, and the
proposals not adopted, are in the register's dispositions for CF-02 and CF-07.

A third catalogue-forces merge used the register's CF-90 and the division
test of its CF-91, with §1 (access and licences), §5.1 and §5.3. Access was
full for the SEI report, Parnas, Clements & Weiss's ICSE 1984 edition and
Richardson's Assemblage page, and summary for Beck's newsletter, the SAiP
slides and Wirfs-Brock's notes. The quotations are the register's, which it
checked against its saved source texts. For these two candidates every source
is summarise-only (register §1's table by candidate), and nothing here adapts
any source's wording. No alias. CF-90's record lists Parnas's list of
decisions likely to change and Parnas, Clements & Weiss's likelihood estimates
without a quotation, so neither supports a field through it;
`hide-a-changeable-decision` quotes both through CF-01 and CF-03. The
register leaves empty how many scenarios suffice, and it stays empty.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-13,
the sentence of Arcelli Fontana et al. 2020 in its CS-01 record that the
disposition of that candidate handed here, and the register's §1, §4.3, §4.5,
§4.6, §5.1, §5.3, §6 and §9. Its access was full for Taibi et al.'s author version
and for Tighilt et al.'s author copy, and open for the studies. The
quotations are the register's, which it checked against its saved source
texts; its check matched table cells of both papers, and one passage of a
two-column preprint, with gaps, and it prints them as its passes rejoined
them (its §2.1). A figure given without a
quotation is the register's report. Taibi et al.'s author version is CC BY-SA
4.0 and Walker et al.'s article is CC BY, and each is briefly quoted. The
other sources are summarise-only, and each is briefly quoted or paraphrased. Nothing adapts any source's wording. Wrong
Cuts names a situation, not this entry's mechanism, so it gives no alias.
The register files CS-13 under `shared-decision`, this entry's route, with
`step-coordination` for a cut that follows the order of execution. That
strand is Ousterhout's temporal decomposition, which [splitting into
phases](entry-split-into-phases.md) holds through the catalogue-forces
register's CF-20. No route is added. What was not adopted, and the record's
other sources, are listed in the evidence register's disposition for CS-13.

A second catalogue-smells merge used the hub of the register's CS-55 and
Azadi et al.'s sentence in its CS-04 record, with its §1, §4.2, §4.3, §8.2
and §9. Its access was full for Azadi et al.'s
paper, open for the studies, of which Bakhtin et al.'s is a preprint, and
summary for the design-smell authors' book, no chapter of which was read.
The quotations are the register's, which it checked against its saved source
texts. Every source used is summarise-only; each is briefly quoted, and
nothing adapts any source's wording. Hub-like Modularization and Hub-Like
Dependency name a situation, so neither gives an alias. The register files
CS-55 under `dependency-tangle` and, second, under `shared-decision`, this
entry's route. No route is added. The record's other sources, and what was
not adopted, are listed in the evidence register's disposition for CS-55.

A third catalogue-smells merge used one sentence of the register's CS-40, with
its §1. Access was full for Jerzyk & Madeyski's entry, whose text is MIT; it
is paraphrased here and not adapted, and the quotation is in the evidence
register's disposition for CS-40. Lazy Element names a situation and gives no
alias. The record's Kinds line gives `over-split`, which is not this entry's
route, and no route is added. The record's other sentences are cited in
[merging units that change
together](entry-merge-units-that-change-together.md).

A fourth catalogue-smells merge used one sentence of the register's CS-44,
with its §1. Access to Nygard's book was by summaries. The sentence is
paraphrased here, and the quotation is in the evidence register's
disposition for CS-44. It supports no field. The record's names name a
situation and gave no alias, and its Kinds line gives `over-split`, which is
not this entry's route; no route is added.

A fifth catalogue-smells merge used the register's CS-03 and CS-04, with its
§1, §4.1 to §4.7, §4.9, §4.12, §5.1, §5.3, §6, §8.1 and §9. Its access was
full for the publisher's excerpt of Fowler's chapter 3, which the
catalogue-moves merge above gives as a summary, each label being its
register's; full for OORP, the *Interface Refactoring Catalog*'s smell index,
Martin's chapter, *The Hard Parts* chapter 7, Azadi et al.'s paper and Taibi
et al.'s and Tighilt et al.'s author copies; summaries for the design-smell
book, of which no chapter was read; and open for the studies. The quotations
are the register's, which it checked against its saved source texts. A
finding given without a quotation is the register's report. Fowler's chapter
is summarise-only: one sentence is quoted and the rest is paraphrased. The
other sources are paraphrased in the new rows. OORP is CC BY-SA 3.0, Taibi et
al.'s author version is CC BY-SA 4.0, the *Interface Refactoring Catalog* is
CC BY-ND and the rest are summarise-only. Nothing adapts any source's
wording. Divergent change was an alias already. Multifaceted Abstraction,
Large Class, The Blob, the god class, God Component and Megaservice name a
situation, so none gives an alias. The register files both candidates under
`shared-decision`, this entry's route. No route is added. What was not
adopted, the quotations and the records' other sources are listed in the
evidence register's dispositions for CS-03 and CS-04.

A sixth catalogue-smells merge used one sentence of the register's CS-U2,
with its §1 and §5.3. Access to Nygard's book was by summaries. The sentence
is paraphrased here, and the quotation is in the evidence register's
disposition for CS-U2. It supports no field. CS-U2 is unmapped, since its
driver has no vocabulary key, so it gave no alias, route or relation.

The catalogue-evolution merge used `docs/research/catalogue-evolution-a.md`
CE-07, §1 and §5.2, with a fresh full read of Newman's public BFF article.
The scope and whole-predicate comparisons are in the repository's
`docs/catalogue-evidence/evolution-experience-and-parity-k507.md`. The article
is summarise-only here; no prose, code or diagram is reproduced. BFF names a
broader architecture than this entry's independently changing responsibility
split, so it supplies no alias or route. The register's requirement-coupling
label does not establish a required guarantee forcing the coupling.

CE-09 adds only consistency evidence for the independent-modification
criterion, from a fresh read of Newman's public UI Composition summary, via
`docs/research/catalogue-evolution-a.md` CE-09, §1 and §5.2. The book treatment
was not read. The bounded disposition, unsupported composition fields and
editorial locator mapping are in the repository's
`docs/catalogue-evidence/evolution-ui-composition-k508.md`. The summary is
summarise-only; no quotation, code or diagram is reproduced.

CE-28 adds the scoped product-change evidence in the table, using
`docs/research/catalogue-evolution-a.md` CE-28, §1 and §5.2 and a fresh read
of the public Extract Product Lines article. The repository's
`docs/catalogue-evidence/evolution-product-line-extraction-k524.md` records
access, unsupported fields and mapping. Summaries only; no source wording,
code or figure is adapted. A complete product migration does not establish
the independent-modification or preservation conditions.

A catalogue-solutions editorial merge used
`docs/research/catalogue-solutions-a.md` CS-01, §1–2 and §4.1, and a fresh
bounded read of Eric Evans's *DDD Reference* (2015), printed pp. 2–5 and 29.
Its CC BY 4.0 licence is stated on the cover; this merge uses fresh summaries,
with no quotation, diagram or adapted prose. The full 2004 book remains unread.
The evidence contribution concerns existing split costs only. Context Map's
discovery guidance and the model/language consistency rules are recorded,
not adopted as application steps, conditions, checks or obligations. The
linked k528 record carries the whole-predicate comparisons and remaining gaps.

Catalogue-solutions CS-25's editorial addition reconsulted saved primary Azure
Ambassador and Sidecar Context/problem, Solution, considerations and When-to-use
sections. Independent maintenance and existing split/interface costs receive
general-form consistency credit only. No blanket adaptation grant is inferred;
fresh summaries only. The external record
`docs/catalogue-evidence/solutions-routing-and-connectivity-k536.md` retains
the distinct Gateway Offloading comparison, source limits and locator mapping.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none.

**Admission record.** Author: the commissioned seed session
`seed-hidden-decisions-k145`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `either` answer follows because the redraw implies
nothing about runtime consultation; the layer-split near miss tests the
independence condition, distinct from the contrast's observed-divergence
condition. The evidence register holds the record. Revision 3's author and admitter is the maintenance session `merge-inverse-rows-k576`, a child of `merge-inverse-whole-predicate-k242`, under the commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf; it remains self-admitted.

**Revision record.** Substantive revision 1, the first admitted text. Substantive revision 2, by `publication-scoping-facade-retirement-b-k546`, is material: the entry gains a `requirement` field scoped to the branch that retires the facade over a published unit or lets a published operation, element, read or guarantee lapse, keyed on publication and not on the consumer inventory. The Transition's end condition, a new authority precondition, Application step 6, the preservation precondition, the obligation rows, costs, falsifiers, recovery and positive case agree; the previous Transition ended the facade on each consumer's owner confirming the move, and its end condition now says only when the facade may be retired. Route, question revision, aliases and relations are unchanged. Substantive revision 3, by `merge-inverse-rows-k576` under `merge-inverse-whole-predicate-k242` (classification record `docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material: the inverse row, which said the merge applies where the split added an interface and the parts still change together, now takes those as signals and requires that entry's whole predicate, and the Inverse/recovery paragraph names the merge back as the structural undo and as merging's move only where that predicate holds for the parts. The typed regroup row, the contraindication, the Forces, the routes, preconditions, near miss and other relations were read and left, and no quotation was added. Revision 2 had no recorded application, so no exposure is carried. Consumers identify this text by its enclosing VCS commit or export digest. An editorial change by `seed-merge-moves-k166` linked the now-admitted merge-units-that-change-together (DM C66) regroup and inverse alternative in Relations; no claim changed. An editorial change by `responsibility-placement-merges-k226` merged the catalogue-moves register's CM-01: five aliases for established names, the catalogues' own evidence and what each source preserves. No claim changed. An editorial change by `identity-split-entity-k244` named the now-admitted split-an-entity-between-contexts-sharing-its-identity (CM-21), which specialises this entry, in the evidence row for state the parts still share. No claim changed. An editorial change by `identity-split-entity-k247` states in that row that the specialisation inherits this entry's preservation condition whole. No claim changed. An editorial change by `forces-over-split-k263` merged the catalogue-forces register's CF-73 as evidence for the Forces, with no alias, and stated that the criterion preserves nothing. No claim changed. An editorial change by `forces-placement-and-cohesion-k269` merged the split side of the catalogue-forces register's CF-02 as evidence for the independence and named-reasons preconditions and for where the observed-divergence precondition's evidence is found, with no alias. Its CF-07 and Service Cutter's CC-4 from its CF-01 record are recorded and support no field. Tests of belonging by purpose or co-access as near misses, a search for notes, a split of the interface alone as a variant, structural clusters, a name and a role mix as signals, and a leftover-cohesion check are recorded as not adopted. No claim changed. An editorial change by `forces-client-interfaces-k271` linked the now-admitted entry for interface segregation (the catalogue-forces register's CF-41) in the evidence row that records a split of the interface alone as not adopted. No claim changed. An editorial change by `forces-ownership-k273` merged the catalogue-forces register's CF-90 as evidence, in general form, for the named-reasons precondition, and Parnas, Clements & Weiss's test of a module's division from its CF-91 as evidence for the obligation row on the unit's combined behaviour, with no alias, route or relation. That test as a check is recorded as not adopted. No claim changed. An editorial change by `smells-variation-and-layers-k323` merged the catalogue-smells register's CS-13 as evidence, with no alias, signal, contraindication, near miss, cost, route or relation. Taibi et al.'s rule against a cut by technical layer is consistent with the near miss and with the Costs, and no more; where it refuses a cut by layer that the route admits, the disagreement is recorded and narrows no claim. Tighilt et al.'s cost of a cut by capability is consistent with the Costs and a falsifier, and no more. What was reported of the anti-pattern is recorded, with the judgement of another smell by the developers of one layered system. The symptoms of a wrong cut, and a detector's or a language model's report of one, are recorded as not adopted as signals. No claim changed. An editorial change by `smells-dependency-surface-k324` recorded the hub of the catalogue-smells register's CS-55 as not adopted as a signal, and a utility or infrastructure unit as not adopted as a near miss, with what was made of flagged instances; Azadi et al.'s warning that a god component split badly becomes a hub is consistent with the Forces, and a remedy that names Extract Class for a hub with the mechanism on the refactoring's name alone, and no more. No alias, signal, near miss, contraindication, cost, route or relation was added. No claim changed. An editorial change by `smells-over-split-k325` recorded one sentence of the catalogue-smells register's CS-40: Jerzyk & Madeyski's account of where a unit too small to pay for itself comes from is consistent, in general form, with the price that the Forces and the Costs name, and no more. No force, failure mode, alias, signal, near miss, contraindication, route or relation was added. No claim changed. An editorial change by `smells-deployment-split-k326` recorded one sentence of the catalogue-smells register's CS-44, a remark of Nygard's that the register proposes as a force for every split at the scale of services, as not adopted and with no field credited. No force, failure mode, alias, signal, near miss, contraindication, route or relation was added. No claim changed. An editorial change by `smells-reasons-and-size-k327` merged the catalogue-smells register's CS-03 and CS-04 as evidence, with no alias, signal, precondition, contraindication, near miss, cost, route or relation. Fowler's second-edition statement of divergent change is a further reading of the authors behind the Entanglement's opening sentence, and his remedy for calls that go back and forth is consistent with the mechanism, and no more; [splitting into phases](entry-split-into-phases.md) holds the sequence case. One study's comparison of a history detector with a structural one is recorded beside the first signal, with no limit drawn. A maintainer's recitation as the form of a signal, a cohesion metric as a signal, the early days of a program as a reason to hold the observed-divergence condition unknown and forced coupling as a contraindication are recorded as not adopted. A unit's size, its share of a system's behaviour, its control of other units, the number of its developers and its name are recorded as not adopted as signals, with what was found of units flagged for their size, and a large unit that is intended as not adopted as a near miss. What the smell catalogues and the studies of god classes say of a split's costs is read against the Forces, the Costs and the baseline relation: one sentence of OORP's states the price of more units, and the rest is consistent with those fields, and no more. The hub as a failure mode and stable code as a contraindication are recorded as not adopted. No claim changed. An editorial change by `smells-unmapped-and-screened-k336` recorded one sentence of the catalogue-smells register's unmapped CS-U2, Nygard's remark that a system with a lot of responsibility may be well factored, in the row that refuses an intended large unit as a near miss: it is consistent with the route's first clause, and no more, and is not adopted as a near miss. No alias, signal, near miss, contraindication, cost, route or relation was added. No claim changed.

An editorial change by `evolution-experience-and-parity-k507` merged CE-07
as general-form evidence for named experience reasons and the existing split
mechanism. The BFF's complete contract, team/platform partition rule and
requirement-coupling route are not adopted. No semantic field, alias, relation
or substantive revision changed; admission and untested exposure remain.

An editorial change by `evolution-ui-composition-k508` merged CE-09 as
general-form consistency evidence for independent modification only. The UI
composition contract remains unsupported. No predicate, semantic field,
alias, route, relation or substantive revision changed; admission and
untested exposure remain.

An editorial change by `evolution-product-line-extraction-k524` adds CE-28
as general-form evidence for existing named reasons and divergence only.
No selection, preservation, check, alias, route, relation or substantive
revision changes; the seed admission and untested exposure remain.

An editorial change by `solutions-model-meanings-k528` merges CS-01 from the
solutions register as consistency evidence for existing split costs only.
The full context-boundary move and model-consistency duties are not adopted.
No mechanism, selection field, obligation, check, alias, route or relation
changes; substantive revision 1, seed admission and untested exposure remain.
The k528 record maps the previous source locator to this editorial text.

An editorial change by `solutions-routing-and-connectivity-k536` adds CS-25
as independent-maintenance and existing split/interface-cost consistency only.
Substantive revision 1, original admission and untested exposure remain. No
selection, mechanism, necessary answer, preservation, obligation, check, alias,
relation or example changes; the external delivery record maps locators.

**Agent premise.** The human-era premise behind waiting for observed
divergence is that a speculative split costs human effort to make and to
undo. If an agent makes and reverses splits cheaply, the premise weakens; the
cost of a wrong split to every later reader's context does not obviously
change. Whether agents benefit more from parts with one reason each, as the
charter's central claim suggests, is a hypothesis for the trials.

## Examples

**Invented positive case.** A payroll export module computes deductions and
also formats the bank file. Its history shows deduction changes each tax year
and file-format changes whenever the bank updates its specification, never in
the same commit. Split it into a deduction calculator and a bank-file writer
that takes the calculated amounts. Replaying last year's tax change and the
bank's last format change each touch one part. If the module's interface is
published, a facade keeps the old interface over the two parts, and it is
retired only after the requirement record drops it with its owner's decision,
even when every known consumer's owner has moved to the part it needs or none
is known.

**Invented contrast.** A new booking service's notification module sends
confirmation emails. A designer proposes splitting it into a message composer
and a channel sender, because text messages might be added one day. The
proposed parts could be modified independently, and unlike the near miss the
line follows two reasons someone could name. The observed-divergence
condition fails instead: no second channel is required, and no change has
touched one part without the other. Keep the module whole, and split when the
second channel arrives.
