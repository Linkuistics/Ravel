---
id: consolidate-deployment-keep-the-logical-boundary
substantive-revision: 3
title: Consolidate deployment, keep the logical boundary (pack co-released services into one deployable)
kind: inverse
entanglements: [over-split]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [distributed monolith remedy, pack services into one process, consolidate deployables, modular monolith consolidation, co-locate services, merge deployables and keep modules, merge deployment units, collapse tiers, consolidate nodes]
conditional: [transition, requirement]
---

# Consolidate deployment, keep the logical boundary

Adapted from row C69 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK9.5, with the merge criteria of the design-iteration
survey (DI: `docs/research/design-iteration.md` §13.2). The cases below are
invented; they are neither executions nor results. Selection comes first: read
the route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to.

Several units are written and specified as separate parts, and each is also
deployed, versioned and operated as a separate service, process or pipeline
stage. The record shows that the deployment boundary gives nothing the code
boundary does not: the units are always released at one version, run by one
team and scaled together, or they pass large data to each other across the
boundary at a cost that dominates their own work. The logical boundary is a
different matter. Each unit still has its own interface and its own hidden
decisions, and those are worth keeping. The move packs the units into one
deployable, one process where possible, keeps every module and its interface,
and lets the calls between them become in-process. The survey states the
distinction as one between "logical boundaries (how code is written)" and
"physical boundaries (how code is deployed)", which microservices "conflate"
(Ghemawat et al. 2023, via DM-A §4.2). It differs from [merging units that
change together](entry-merge-units-that-change-together.md), which removes the
logical boundary too. The fact this entry tests is therefore not co-change but
a recorded isolation, trust and scaling profile: whether anything the
deployment boundary supplies is still wanted.

Packing the units keeps every module's contract. The deployed form is another
matter. Each unit's deployed endpoint, its separate version and release, and
any isolation or degradation mode the deployment boundary gave may have been
published to consumers outside the change. Retiring an endpoint alias, or no
longer delivering one of those promises, stops the provider delivering a
published outcome whether or not a known consumer still uses it: publication
and the current consumer inventory are different facts. That branch earns no
preservation credit, and proceeds only once its [requirement
change](#requirement-change) record is complete. Packing the units while the
aliases stay keeps the published endpoints.

The evidence is three reported reversals by the organisations that made them:
Istio, shared between the two underlying surveys; Prime Video, read from an
archived copy; and Segment, whose quotations DM grades low as unlocated and
whose post DI read directly. It is reported practice; no source measures the
move against a control.

## Selection

**Entanglement.** An invented photo-book tool has an import service, a layout
service and a print-preparation service, each with its own deployment. Every
release is one train of three deployments at the same version, because the
services' message formats change together. One team runs all three, and their
load rises and falls together. Layout hands full-resolution pages to print
preparation through a shared object store, and the store round trip takes
longer than either service's own work. Each service keeps its own
configuration, alerts and copy of the shared imaging library, and the three
copies drift apart between trains. The three interfaces are worth keeping:
each hides a real decision. The three deployments are not.

### Route: over-split

**Choose when:** Two or more named units are built as separate modules with
stated interfaces and are also deployed as separate units, and the record shows
that the deployment boundary costs more than it gives: the units always
release, version and run together, or data moves between them across the
boundary at a cost that dominates their work. A recorded isolation, trust and
scaling profile shows that no unit needs its own failure domain, credentials or
scale. The logical interfaces stay. Check [the preconditions](#conditions),
especially the logical-interface and isolation-record conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move, its trigger and its failure statement are DM C69's; the
observation that logical and operational units are different quantities is DM
§4.6. Requiring an isolation, trust and scaling record as this entry's route
condition is synthesis, from the row's failure column ("unsuitable where
isolation, trust or independent scaling is required") and DM-A row 61's failure
case, parts that need different isolation or resource profiles.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `over-split` question asks whether the current units
share one changeable decision or invariant. The move applies in both cases.
When they do share one, as with control-plane components that "have always been
released at the same version, at the same time" (Box 2020, via DM-A §4.3), the
units share a version-lock invariant that packaging discharges by construction:
the `yes` branch. When they share none, as with pipeline stages whose only
shared fact is that data is shipped between them, the deployment boundary hides
nothing and the logical boundary stays for its own reasons: the `no` branch. No
supported implication ties the move to one answer, and a reader who cannot
settle the question needs both branches.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The units are already separate and stay separate as
modules. Only the deployment boundary is removed, so nothing now under one
owner is separated from it, and the current-unit regroup counter-move is not
owed. The regroup that also removes the logical boundary is [merging the units
that change together](entry-merge-units-that-change-together.md), whose own
preconditions then apply.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `over-split`: a unit is never released without the others at the same
  version, and the units' pipelines, on-call rota and owning team are one.
- `over-split`: units pass large intermediate data to each other through a
  queue, a store or the network, and that transfer, not the units' own work,
  sets the scaling limit or the cost.
- `over-split`: each unit repeats operational work, such as configuration,
  alerting and upgrading its own copy of a shared library, whose total grows
  with the number of units, and the copies drift apart.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each unit is a module with a stated interface that survives packaging, and how the interface stays enforced afterwards is named | Well-formedness | List each interface and the mechanism that keeps it a boundary in one process: a build-level module boundary, a dependency rule, contract tests. If the only boundary is the network hop, or the units share a store neither owns, there is no logical interface to keep, and the question is [merging units](entry-merge-units-that-change-together.md) or [giving the shared decision one owner](entry-hide-a-changeable-decision.md) first |
| The co-lifecycle is observed: the units release at one version and time, are run by one team and scale alike, or the boundary carries data at a cost that dominates their work | Well-formedness | Cite the release history, the deployment pipelines, the on-call roster and the load records, or the measured transfer cost. A new design has no history: use stated scenarios or return the question (DI §13.2) |
| Failure and trust record: no unit has to survive another's crash, exhaustion or faulty deployment, and none holds credentials, takes untrusted input or sits in a compliance scope that another must not reach | Quality | Cite each unit's failure domain, credentials, input trust and compliance scope. A unit with a recorded need stays outside the consolidation, as Istio's data plane and external certificate authority did (DM §9's case table; DM-B's Istiod paragraph). Where there is no record and the need is only imagined, the absence is a finding, not a licence |
| Scaling record: no unit needs a different instance count, hardware or scaling curve from the others | Quality | Cite the load profile of each unit over a period that includes its peaks. Units that must be scaled apart would be scaled together, at the cost of the larger of the demands |
| The units' dependencies and configuration can be reconciled to one version each | Well-formedness | List each shared dependency and the versions the units pin. Where two units need incompatible versions, resolve that first or leave the pair out; the packaged unit has one version of each |
| The units' published behaviour, including any promised degradation mode, latency or resource bound, is preserved | Preservation | List the promises that rely on the separation, such as a promise that search stays up when recommendations fail. Run the external operations on the same inputs, and inject the failures the promises name, before and after. A published promise that relies on the separation either holds after the move or is dropped first through the [requirement change record](#requirement-change), on its owner's decision; a promise that is neither fails this precondition |
| One owner runs the consolidated deployable, each unit's owner accepts the change, and a published endpoint or deployment-level promise that the packing retires may be dropped | Authority | Name the owner and record the acceptance. Where the units belong to different teams, the change is an ownership change, not only a packaging change. Name, from each endpoint's own published statement and not from the consumer search, every deployed endpoint, separate version or release promise, and isolation or degradation mode that is published. Where the packing retires an alias or stops delivering one of them, its contract owner decides and the [requirement change record](#requirement-change) is completed first, even when every known consumer's owner has moved or confirmed or none is known. A consumer owner's confirmation is evidence about that consumer, not the owner's decision to drop the endpoint |

**Contraindications and alternatives.** If a unit needs isolation, trust or
independent scaling, keep it separate and consolidate only the rest; if every
unit does, leave the design as it is. If the units also change together, that
is one of the two-sided tests of [merging them](entry-merge-units-that-change-together.md),
which removes the logical boundary as well, and that entry's whole predicate
decides: at least one of its tests met by a recorded observation or a stated
scenario, the reason the boundary exists no longer holding, with no isolation,
trust, scaling or independent-ownership need keeping the units apart, no other
consumer depending on them staying apart, and a merged unit that joins no
larger coupled cluster. Changing together does not show that the logical
boundary hides nothing; where that predicate is not shown to hold, consolidate
the deployment and keep the boundary. If the units release together because a
shared decision leaks across their interface, [hide the changeable
decision](entry-hide-a-changeable-decision.md); once it has one owner the units
may release apart. If the units must stay deployed apart and the cost is many
fine calls across the boundary, [coarsen the interface](entry-coarsen-a-chatty-interface.md)
instead. If the fault is an orchestration coordinator's per-step cost, the
consolidation is the regroup that [orchestrate the flow](entry-orchestrate-the-flow.md)
names, and this entry's preconditions apply to it. If the boundary is unproven
either way, leave it: DM's own grade for this move is moderate, because
publication bias favours reversals that worked (DI §13.2).

**Near miss.** An invented report renderer and a document store always release
together, are run by one team and are called only by each other. Packing them
into one process looks like this move. But the renderer executes
customer-supplied templates and, by design, holds no store credentials: a crash
or template escape in it must not reach the store's data. The distinguishing
fact is the failure and trust record. The renderer has a recorded need for its
own failure domain and credentials, so it stays out, and the store may be
consolidated with whatever else shares its profile.

**Forces.** One release replaces a train, a hop becomes a call, and there is
one version of each dependency and one set of configuration and alerts to
keep. The price is what the sources name: a larger failure domain, lost fault
isolation, and dependency upgrades that now affect every module (DM C69; DM-A
row 61). Reversing is not free: Istio's consolidation left independent
replacement of a component as "an expert's option", not an ordinary one
(ES §7.4). The reversals are reported by organisations after the fact, so
their reasons transfer better than their frequency (DI §13.2).

## Application

1. Record the co-lifecycle evidence and, for each unit, the failure, trust and
   scaling record. Take any unit with a need out of the set.
2. State each internal contract and how it stays enforced in the packaged
   form. Keep the interface's types and error behaviour, and treat the
   transport as a binding behind it, so that any unit can be served remotely
   again.
3. Reconcile shared dependencies and configuration to one version and one set
   each, unit by unit.
4. Pack the units as modules of one deployable. Replace each network hop with
   an in-process call through the same interface, one boundary at a time,
   keeping the external behaviour identical after each. Retire the queues and
   stores that existed only to pass data between the packed units, once none
   of them was published to a party outside the change; a published one stays,
   or is dropped through the requirement record first.
5. Move releases, monitoring, alerts and on-call to the one deployable, and
   run the promised failure injections against it.
6. Record why the deployment boundary existed and which reason no longer holds;
   the first cut often imported an assumption from another context, such as a
   team line (DI §13.2). Record the observation that would reopen the split:
   a measured scaling difference, a trust need or a team boundary.
7. Retire an old endpoint alias, or stop delivering another published
   deployment-level promise, only after the requirement record drops it with
   its contract owner's decision, even when every known consumer's owner has
   moved or confirmed or none is known. Where no endpoint or promise was
   published, the record states that finding instead.

**Transition (conditional field).** Outside consumers and pipelines still use
each unit's deployed endpoint. Keep each old endpoint as an alias to the
consolidated deployable, and keep the separate deployables runnable for
rollback until the consolidated one has run one full release and the failure
injections. Where a unit keeps its own store, leave it in place and move state
as a later, separate step. The supported stopping states are the separate
deployment, the consolidated deployable with aliases, and the consolidated
deployable alone. An alias is the middle man the merge entry removes. Its end
condition says when the contract owner may retire it: its consumer's owner has
moved or confirmed, and the requirement record that drops the published
endpoint is complete with the owner's decision. Retiring a published endpoint
drops it whoever has moved, so the consumer inventory never decides whether a
record is owed. The consolidated deployable alone is a supported stopping state
only once that record is complete for every endpoint retired.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the packing retires
an endpoint alias, or stops delivering another deployment-level promise that
was published to consumers outside the change: a unit's deployed endpoint, its
separate version or release, an isolation or degradation mode that the
deployment boundary gave, or a queue, topic or store that parties outside the
change read or write. It is mandatory even when every known consumer's
owner has moved or confirmed or none is known, since the promise was published
whoever currently uses it. Where none of these was published, so that the
aliases were never offered or stay offered, record that finding instead and
leave the rest empty. Keep the record with the campaign's requirement record,
apart from the decomposition work, so that dropping an endpoint does not pass
for a simplification.

- **Current promise:** each unit's published deployed endpoint, its separate
  version and release, any promised isolation or degradation mode, and any
  published queue, topic or store, with what each guarantees to consumers.
- **Proposed revision:** the consolidated deployable's endpoints, with each
  alias retired and each deployment-level promise no longer delivered named as
  dropped.
- **Classification:** whether each dropped element is a required user outcome,
  an external compatibility constraint, an incidental choice or a proposed
  revision, and the evidence. Calling an element incidental does not bypass its
  contract owner: any still-published promise needs that owner's decision. Only
  an evidenced never-published incidental choice, or an authorised revision,
  lets this branch proceed.
- **Affected consumers:** each known consumer of a retired endpoint or dropped
  promise, and whether it can use the consolidated deployable's endpoint
  instead; or the finding that none is known, which does not retract the
  promise.
- **Authorising owner:** the party who owns the published endpoints and
  promises, and the recorded decision. The branch stays a proposal until that
  decision exists.
- **Alternatives that keep the promise:** keep the aliases and the promised
  isolation or degradation mode, which is the middle stopping state of the
  transition, consolidate only the units whose published promises survive, or
  leave the design as it is. Register these as alternatives before the revision
  is chosen.

## Result

**Contracts.** One owner runs one deployable holding the packed modules, each
with its interface unchanged. What crossed a deployment boundary as a network
call is an in-process call through that interface, and releases of the packed
units are one release.

**Preserved obligations.** Preserve every consumer's observable behaviour and
every module's contract, and every published endpoint while it stays offered.
An endpoint alias retired, or a published deployment-level promise no longer
delivered, is dropped, as the table says, not preserved.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Provide each unit's operations to its consumers | Retained, now provided by the consolidated deployable or, while it stays, its alias | The external operations on the same inputs, including error paths |
| Offer each unit's published deployed endpoint | Retained while its alias stays. Where the alias is retired, dropped on the contract owner's recorded authorisation with no preservation credit, whether or not a known consumer's owner has moved or none is known | The published endpoint statements; the consumer inventory; the requirement record where one was dropped |
| Keep each module's contract and hidden decisions | Retained, now enforced by the build and the tests, not by a network | No module reads another's internals; the dependency rule and contract tests pass |
| Keep the units' versions consistent | Moved to the one release: discharged by construction | One version of each shared dependency |
| Isolation of failure, trust or scale that the deployment boundary gave | Dropped for the packed units, if it gave any; the precondition requires none. Where one was published, dropped only on the owner's recorded authorisation, with no preservation credit | Reject the consolidation if the record names a need; the requirement record where a published promise was dropped |
| Independent rollout of each unit | Dropped for the packed units. Where a separate version or release was published, dropped on the owner's recorded authorisation, with no preservation credit | One release; a roll-back returns all of them; the requirement record where one was dropped |
| Data passing between the units | Removed as a network transfer. A queue, topic or store that was published to a party outside the change stays, or is dropped on the owner's recorded authorisation with no preservation credit | The intermediate stores carry no traffic from the packed units; the published interfaces; the requirement record where one was dropped |

**Costs and failure modes.** The failure domain is larger, so a crash, a leak
or a faulty release in one module affects all. A dependency upgrade affects
every module (DM-A row 61). In-process calls make it easy to bypass an
interface, so the logical boundary erodes unless something enforces it, which
is this entry's own condition and not a source claim. Units that need
different isolation or resource profiles, the failure case DM-A row 61 names,
are damaged by the packing. Retiring an endpoint alias drops a published
endpoint, even where no consumer is known to use it. The evidence is reported practice, and the surveys
carry no cost figure they rely on beyond the reported scaling limit; DM §5.8
sets the Prime Video headline aside.

## Check and recovery

Check **preservation** by running each unit's external operations on the same
inputs before and after each boundary is packed, including error paths, and by
running the failure injections that the promised degradation modes name. These
are proposed checks, not results.

Check **improvement** with the next real or stated releases and load periods:
does each release now touch one deployment, and is the hop cost or the per-unit
overhead that motivated the move gone? Falsifiers include a module that now
has to be scaled or restarted apart, an outage in one module that takes down
another where the record promised otherwise, releases that still need separate
coordination, a module boundary crossed by direct access, and an endpoint alias retired, or a
published promise no longer delivered, with no requirement record because every
known consumer's owner had moved or none was known. A consolidation
that needs a second release train has not gained.

**Inverse/recovery.** Bind an interface to a transport again and deploy that
module apart. Recovery is easy while the interfaces are enforced and the
aliases remain; once the aliases are retired, a dropped endpoint returns only by
a new decision of its owner, and once consumers have moved and state has been
merged, forward repair replaces reversal, and a module whose interface was
bypassed must have that repaired first.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Merge units that change together](entry-merge-units-that-change-together.md) | The units change and release together, which are signals for comparing the merge, which removes the logical boundary too; that entry's whole predicate decides whether both boundaries can go, and where it is not shown to hold this move keeps the logical boundary |
| `alternative-to` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | The units release together only because a shared decision leaks across their interface |
| `alternative-to` | [Coarsen a chatty interface](entry-coarsen-a-chatty-interface.md) | The units must stay deployed apart, and the cost is many fine calls across the boundary |
| `alternative-to` | [Orchestrate the flow](entry-orchestrate-the-flow.md) | The steps need a coordinator and the participants must stay in separate failure domains |
| `alternative-to` | [Put distribution in the interface](entry-put-distribution-in-the-interface.md) | The parties must stay in independent failure domains, so the remote call needs keys and an unknown outcome |
| `alternative-to` | Baseline: leave as is | A unit has a recorded isolation, trust or scaling need, or the co-lifecycle is forecast rather than observed |
| `inverse-of` | Distribute along an existing logical boundary (unlinked) | A recorded isolation, trust or independent-scaling need appears for a module; this entry's recovery binds its interface to a transport again |

## Evidence

**Origin.** Adapted from the combined research's C69 transformation. The
routing predicate, the isolation, trust and scaling conditions, the
logical-interface condition, preconditions, near miss, cases, transition,
requirement branch and field structure are our synthesis. They are not quotations or claims that the cited
authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| Istio's control-plane components were separately deployable but "have always been released at the same version, at the same time"; consolidating them into one binary was a packaging change, the logical APIs stayed, and the data plane and external certificate authority stayed separate | DM C69, DM-A §2.4 and §4.3 and DM-B's Istiod paragraph report Box 2020 (R, the maintainers on their own system). Both underlying surveys read it, so DM counts it as one source (DM §6.1: correlated) |
| Istio's own test for when a split pays: "Microservices are a great pattern when they map services to disparate teams that deliver them, or when the value of independent rollout and the value of independent scale are greater than the cost of orchestration" | DM-A §2.3 reports Box 2020 (R). The test is Istio's, not a general result |
| A monitoring service built as separately scaled stages passing data through object storage hit "a hard scaling limit at around 5% of the expected load"; the same components in one process passing data in memory removed it | DM-A §2.4 reports Kolny 2023 (R) from an archived copy. DM §5.8 records that B did not recover an inspectable primary original and excluded the headline: an access difference, not a contradiction. One first-hand vendor report |
| Segment merged over 140 per-destination services into one service, one repository and one version per dependency, and the post states that crash isolation between destinations was given up | DI §5.1 read the post directly (Noonan 2018, Twilio host) and quotes both statements. DM §5.8 grades the other survey's Segment quotations Low because they carried no locator, and the post's queueing material (Centrifuge) was unread. Reported as a trade-off case; it is **not** counted as corroboration of the benefit |
| Four organisations reversed microservice decompositions, and the review that found them says "it is still too early to claim it as a trend" | DM-A §4.5 reports Su, Li & Taibi 2023 (A). It bounds the frequency, not the mechanism |
| Several reversals changed deployment and kept the logical decomposition (Prime Video, Istio's "logical separation") | DI §13.2 (A's tabulation, B's cases included). Publication bias applies: the reasons transfer better than the frequency |
| Microservices "conflate logical boundaries (how code is written) with physical boundaries (how code is deployed)", and in the failure study the paper cites "two-thirds of failures were caused by the interactions between multiple versions of a system" | DM-A §4.2 reports Ghemawat et al. 2023 (A, citing a failure study). A's alone. The failure figure concerns interacting versions, so it bears on the version-lock signal only indirectly; DM §4.6 grades the logical and operational distinction moderate, because Istio is the shared strand |
| Per-unit overhead grows with the number of units | DM §11's signal table lists Segment (unlocated) and Kanev et al. (A; R, M). Kanev et al.'s fleet-wide measurement of "tax cycles" concerns warehouse-scale overhead in general, not the consolidation of deployments |
| Architectural-refactoring catalogues name the move, and one calls it an undoing rather than a refactoring of its own | Zimmermann's 2015 table names Merge Deployment Units, Collapse Tiers and Consolidate Nodes, as names only; mapping them to this entry is the catalogue-moves register's reading. Stocker & Zimmermann's Distribute Application Frontend, Option E, returns to a monolith and "actually is not a full refactoring on its own, but merely undoes other options". Via the catalogue-moves register, CM-71 (A) |
| Istio's consolidation is cited as a reverse transformation observed in practice: "The service mesh Istio realized the reverse transformation and went from microservices to modular monolith" | Stocker & Zimmermann, Split Application Backend Logic, via the catalogue-moves register, CM-71. The citation is to the same Istio report the row above rests on, so it adds no independent strand |
| Recovery, binding a module's interface to a transport again, depends on the logical interface the consolidation kept | Stocker & Zimmermann state of Split Application Backend Logic, the distribution this entry's `inverse-of` row names, that "logical layering is a prerequisite for it". Via the catalogue-moves register, CM-U1 (A). It supports the recovery's condition that reversal is easy while the interfaces are enforced. The distribution's own driver, independent scalability, maps to no vocabulary key, so the source is not cited for the route |
| Logical modules and their deployment are different structures, and physical criteria should not set the logical design | Parnas, Clements & Weiss: "there is no simple relation between modules and processes." (ICSE 1984; full; R for the A-7E work behind it). Service Cutter: "Physical services might be congruent with logical services but very often more complex cases split logical services in multiple physical services." (thesis §3.1; full). Riel's heuristic 9.1: "Object-oriented designers should never allow physical design criteria to corrupt their logical designs.", which goes on: "However, very often physical design criteria is used in the decision making process at logical design time." (1996 list; summary). *The Hard Parts* keeps three logical parts in one service: "make three distinct architectural components in the single service. We can delineate assignment, routing, and shared code with separate namespaces" (ch. 7; full). Via the catalogue-forces register, CF-71 (A; R for Parnas, Clements & Weiss). Supports the logical and physical distinction the entry draws through DM-A §4.2, and step 6's record of an assumption imported into the first cut. Service Cutter reports the distributing direction, this entry's unlinked inverse. *The Hard Parts* reaches this entry's end state by not splitting, not by consolidating, and does not say whether namespaces keep an interface enforced, so it supports the Result, not the logical-interface precondition |
| Messages across a boundary cost, and grouping the parts of a critical operation into one service removes them | Richardson: "A distributed system operation’s efficiency is proportional to the number of messages that are exchanged between the services that implement it and the size of those messages." (force pages; full), and his remedy, "you should strive to group the subdomains so that the critical operations are as simple as possible." (Assemblage step 3; full). Service Cutter's CC-5 Latency: "These nanoentities should be modelled in the same service to avoid remote calls." (thesis §4.2; full). *The Hard Parts*' workflow integrator, with its limit: "This assumes, of course, that overall performance matters. There’s more leeway in the case of backend functionality where an end user isn’t waiting for the request to complete." (ch. 7; full). Via the catalogue-forces register, CF-72 (A). Supports the route's clause that data crossing the boundary costs more than the units' own work, and the co-lifecycle precondition's measured transfer cost; the limit supports measuring it on the path that matters. Our reading: Richardson's subdomains stay modules inside the service they are grouped into, so his remedy is this entry's move, not the merge. **Recorded, not adopted:** *The Hard Parts*' rule of thumb for putting services back together when most requests need a workflow between them, as a threshold, because a share of requests is not a recorded cost; and Richardson's complexity force and his rule that highly available critical operations be local, as route facts, because neither is a co-lifecycle or a data cost (the reading the CF-66 disposition gives his co-location remedy) |
| A pair of units whose dependencies cannot be reconciled to one version is left out of the consolidation | Richardson: "two Java-based subdomains that use different versions of the same library must be packaged as different components." (the record cites his Support multiple technology stacks and Fast deployment pipeline pages for the criterion as a whole; full). Via the catalogue-forces register, CF-U3 (A). Supports the one-version precondition: his pair is packaged apart, which is the precondition's leaving the pair out. He names no reconciliation, which the precondition also allows, and says different where the precondition says incompatible. CF-U3 and CF-U1 are unmapped in the register: a split made for a technology, a pipeline or a quality requirement alone has no vocabulary key, so no source in this row is cited for the route. **Recorded as consistent, and no more:** *The Hard Parts*' scalability driver asks "Do parts of the service need to scale differently?" (ch. 7; full; CF-U1). It asserts nothing; the scaling-record precondition asks the same of each unit. **Recorded, not adopted**, three sentences from CF-U1, each of which would add to a precondition or narrow one. Richardson's limit, "Segregating subdomains by their resource requirements is mostly beneficial when operating at high scale when there are significant cost savings." (Segregate by characteristics; full): the scaling record asks whether a unit needs a different instance count, hardware or scaling curve, and states the cost of scaling such units together. It does not weigh that cost, and on his account a unit with such a need at low scale could still be packed. The difference is recorded as his. *The Hard Parts*' limit on its fault-tolerance driver, "when those services need to talk to one another, nothing is really gained from a fault-tolerance perspective." (ch. 7; full): the failure and trust record asks whether a unit has to survive another's crash, and does not ask whether the unit can work without the other. The limit bears on the near miss above, whose two units are called only by each other. On the source's account their separate failure domain buys no fault tolerance. The near miss keeps them apart so that a crash or a template escape in one does not reach the other's data, and so that it holds none of the other's credentials, which the limit does not speak to. Service Cutter's CC-7 Availability Criticality, "As providing high availability comes at a cost, nanoentities classified with different characteristics should not be composed in the same service." (thesis §4.2; full): its reason has the shape of the scaling record's cost, applied to availability, which no precondition states, and the failure and trust record asks whether a unit has to survive another's failure, not what availability each is owed |
| **Recorded, supporting no field:** the over-fine service of the smell catalogues, with three proposals not adopted | The catalogue-smells register's CS-40 says that a smell of units split more finely than they pay for duplicates this entry's signals, beside those of [merging units that change together](entry-merge-units-that-change-together.md). Its sentences on a service too fine-grained to pay for itself are cited in that entry, which the register names first. The service-based repository's sentence is as consistent with this route's deployment boundary that costs more than it gives, and no sentence of the record says whether the services' interfaces are kept, which is what tells this entry's case from a merge's. So the choice of entry is a visible trade-off, and a note in the evidence register gives the maintainer the point that the row above on messages across a boundary reads Richardson's grouped subdomains as modules that stay. The register makes three proposals for this entry. *Recognition texts at the scale of services*, as signals. A service of very limited functionality, an interface of one or very few operations and one service for each developer are sizes or a ratio, and no signal here states one. Tighilt et al.'s large number of services is nearer the third signal, operational work whose total grows with the number of units, and the row above on per-unit overhead; it names no repeated work. Their services that exchange a lot of information are nearer the second signal, a transfer that sets the scaling limit or the cost; they name no cost. Each of those two is one item of a list with no case, and neither is credited. A new signal is a material change. *Richardson's floor of one service for each team*, as an observation for the ownership test. It is a rule, where the co-lifecycle precondition asks for the release history, the pipelines, the on-call roster and the load records, and it says nothing of a failure, trust or scaling record. As in the merge entry, it is consistent in general form with a team line as a reason that a boundary was drawn, which Application step 6 records here, and no more. Units of different teams can be packed here where each owner accepts (the authority precondition), which by our reading goes below his floor; the difference is recorded as it is there. *A consolidation that goes too far*, as a failure mode, from Tighilt et al.'s warning and from a description by authors of *The Hard Parts*, both of which are cited in the merge entry and are not graded here. This entry counts a cost of packing in the scaling-record precondition, where units are scaled together at the cost of the larger demand; in the one-version precondition; in the Forces' price, which is a larger failure domain, lost fault isolation, upgrades that reach every module and a reversal that is not free; in the Transition's separate deployables kept runnable for rollback; in the two obligations dropped, isolation and independent rollout; in the Costs; in the falsifiers; and in the recovery. Left off that list are the failure and trust precondition, the near miss and the first and last contraindications, which keep a unit out or leave the design and count no cost of packing. The nearest is the Costs' sentence that the logical boundary erodes once calls are in-process unless something enforces it. One sentence and two fragments with no case add no failure mode. Via the catalogue-smells register, CS-40 (A; M for the two microservice studies, by the register's grading). No signal, precondition, contraindication or cost is added, and the evidence register's disposition for CS-40 has the quotations |
| **Recorded:** the distributed monolith of the smell catalogues, whose remedy this entry's alias names; with four proposals not adopted | The catalogue-smells register's CS-43 says that a smell of separately deployed units that change and release together duplicates this entry's signals, beside those of [grouping services behind a domain gateway](entry-group-services-behind-a-domain-gateway.md). Its record quotes two sentences of Richardson's that say what a distributed monolith is (his posts; full access), and by our reading they describe two structures. One describes a release: services that are tested and released as a whole are one deployable. Three entries have a signal of units that release or deploy together, this one, the gateway entry and [merging units that change together](entry-merge-units-that-change-together.md), and the sentence states none of the facts that tell their cases apart, so it is cited for no signal. The other describes a change: services that often change together. That is a co-change, which this entry's opening says is not the fact it tests, and the merge entry already cites the same author for it. The survey passage that this entry's provenance lists for distributed monoliths (DM-A §4.3) describes a release, and a note in the evidence register gives the two readings of the alias to the maintainer. *His remedies.* He gives a merge of the services, which may not address team autonomy, or a reassignment of responsibilities, with one case; and, for services released behind a test of the whole, fewer services or a monolith. A merge, fewer services and a monolith are each consistent with this entry's move and as consistent with the merge entry's, and no more, since he does not say whether the services' interfaces are kept; they are cited here, in the entry that the register names first, a visible trade-off. The reassignment keeps the units apart, as the alternative of the third contraindication does, and its case does not show the route of [placing a responsibility with the data it uses](entry-place-a-responsibility-with-the-data-it-uses.md), to which the register maps it. The cost is consistent with the authority precondition, under which packing the units of different teams is an ownership change, and no more. No contraindication is added. *The four proposals*, none adopted. A commit history, as an observation for the co-lifecycle precondition: that precondition asks for a release record, and a commit history shows a co-change. A release gated on an end-to-end test, as a signal: it is a practice and not a record of releases, and a new signal is a material change. His comparison of coupled packages with coupled services, as evidence that the boundary that costs is the deployment one: it is consistent, in general form, with the Forces' one release in place of a train, and no more, since it names a code base and a commit and its packages stay coupled. Taibi, Lenarduzzi & Pahl's count, as a caution on how often the signal is reported: none of their 27 interviewees had experienced the proposal that the register calls the nearest (the register's report), which is a count of interviewees and observes no release. Via the catalogue-smells register, CS-43 (A for Richardson; M for the count, by the register's grading). No alias, signal, precondition, contraindication, cost, route or relation is added, and the evidence register's disposition for CS-43 has the quotations and the readings |
| **Recorded, supporting no field:** the smell catalogues' operation that spans many units; with an operation's availability not adopted as a fact of the route | The catalogue-smells register's CS-44 says that a smell of one operation that spans many units duplicates the catalogue-forces register's CF-72 and CF-66. The row above on messages across a boundary and [weakening an over-specified promise](entry-weaken-an-over-specified-promise.md) already hold, through those two, its record's sentences on performance, on a transitive failure and on the client's cost. Richardson has one line more: an operation has low availability and high latency where it spans too many services and needs too many network round trips (his Assemblage page; full access). It is a further statement by the author of the efficiency force in the row above, and no second source. Its latency half is as near the routes of [coarsening a chatty interface](entry-coarsen-a-chatty-interface.md) and [collapsing layers in the implementation](entry-collapse-layers-in-the-implementation.md), which name round trips, as the data-cost clause here, and it is cited for no field. The service-based repository's Service Chain, a chain of service calls that fulfils common functionality, states no cost and supports no field. **An operation's availability, not adopted as a fact of the route.** The availability half of that line, and Richardson's remedy of fewer services for an operation, say that a chain of units lowers an operation's availability. The CF-66 disposition did not adopt his remedy of co-location for availability as a fact of this route, which asks for a co-lifecycle or a data cost and for a record that no unit needs its own failure domain, and the CF-72 disposition read his rule for highly available operations the same way. The smell catalogues add that line, one more sentence of the remedy and names with no sentence, and no case or measurement, so those dispositions stand. A note in the evidence register gives the maintainer what the records say together. Via the catalogue-smells register, CS-44 (A, by the register's grading). No alias, signal, precondition, contraindication, cost, route or relation is added, and the evidence register's disposition for CS-44 has the quotations |
| The isolation, trust and scaling record as a route condition, the logical-interface condition, the photo-book and report-renderer cases and the `either` routing answer | New synthesis from the sources' failure statements |
| The requirement trigger on publication of an endpoint or deployment-level promise rather than on the consumer inventory; the transition's end condition, which says when the owner may retire an alias and never whether a record is owed; the authority precondition's drop clause; the Application step, obligation rows and falsifier that carry them | New synthesis. The branch applies the pattern settled by `seed-contract-weakening-k142`, as in `give-peers-a-higher-level-owner`, and `replace-inheritance-with-delegation` revision 2. The sources report packaging changes and do not say whether any endpoint was published |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |
| **General-form consistency only:** physical consolidation keeps logical task code stable and shares release/failure costs | Microsoft, [Compute Resource Consolidation](https://learn.microsoft.com/en-us/azure/architecture/patterns/compute-resource-consolidation), Context/Solution and Problems and considerations, through the catalogue-solutions register's CS-39 (A). Consistent only with the existing logical/physical distinction and shared release/failure costs. Shared hosting need not be one deployable or one process. Neither utilisation nor compatible resource demand establishes this entry's complete co-lifecycle, interface, isolation, scaling, preservation or authority predicate. No new mechanism, alias, condition or efficacy credit. |

DM grades the consolidation of always-co-deployed units **moderate**: Istio
shared between the surveys, plus A's Prime Video and Segment. The independent
strands are Prime Video (A, archived) and the DI-read Segment post; no source
compares the move with a control.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.9 row C69, §4.6, §5.8, §6.1's
agreed-claims table, §9's case table and §11's signal table; the underlying
survey `docs/research/decomposition-moves-a.md` §2.3 (Istio's test), §2.4
(the failed-decomposition table), §4.2 (Ghemawat et al.), §4.3 (distributed
monoliths), §4.5 (Su, Li & Taibi) and row 61 of its move table;
`docs/research/decomposition-moves-b.md`'s Istiod paragraph and its row M13;
ES (`docs/research/existing-system-recomposition-a.md`) §7.4 (Istio as an
operator saving); and `docs/research/design-iteration.md` §5.1, §13.2 and §13.4. Access
is survey-mediated, not a fresh primary-source read, except that DI §5.1
records a direct read of the Segment post. No primary text is quoted beyond
short phrases the surveys quote.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-71 and
CM-U1. Access was full for Stocker & Zimmermann's catalogue and names only for
Zimmermann's 2015 table. The quotations are the register's, which it checked
against its saved source texts. The catalogue is CC BY-ND, so its wording is
quoted, not adapted. The inverse, distributing along an existing boundary, is
the register's CM-U1, a separate candidate, and is named here unlinked. The
disposition of CM-U1 used its logical-layering precondition for one evidence
row. CM-U1 was not admitted, because its driver is a quality attribute that no
vocabulary key names, so the row stays unlinked.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-71,
CF-72 and §1. Access was full for the ICSE 1984 edition of Parnas, Clements &
Weiss, Service Cutter's thesis, Richardson's force pages and Assemblage posts,
and *The Hard Parts* chapter 7, and summary for Riel's list. The quotations
are the register's. Service Cutter's criteria data is Apache 2.0, but nothing
here adapts its wording, and the rest is summarise-only. The criteria names
gave no alias: each names a force, not the move.

A second catalogue-forces merge used CF-U1 and CF-U3, with the register's §1
and §3.13. Access was full for Richardson's force pages, *The Hard Parts*
chapter 7 and Service Cutter's thesis. The quotations are the register's.
Service Cutter's criteria data is Apache 2.0, but nothing here adapts its
wording, and the rest is summarise-only. Both candidates are unmapped, since
their drivers have no vocabulary key, so they gave no alias, route or
relation, and the `inverse-of` row stays unlinked. The sentences not adopted
are in the register's dispositions for CF-U1 and CF-U3.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-40,
with its §1 and §8.1. Nothing is quoted here and no field is supported. The
record's sentences on an over-fine service are cited in [merging units that
change together](entry-merge-units-that-change-together.md), and the three
proposals that its Contributes-to line makes for this entry are recorded as
not adopted. The record's names name a situation and gave no alias. Its Kinds
line gives `over-split`, this entry's route, and no route is added.

A second catalogue-smells merge used `docs/research/catalogue-smells-a.md`
CS-43 and CS-44, with its §1, §4.11, §5.3 and §8.1. Access was full for
Richardson's posts and pages, for the author version of Taibi, Lenarduzzi &
Pahl, for the service-based repository's entries and for *The Hard Parts*
chapter 7. Nothing is quoted here: Richardson's site and the book are
summarise-only, and nothing is adapted from the sources whose terms allow
it. The names in both records name a situation and gave no alias. Both Kinds
lines give `over-split`, this entry's route, and CS-44's adds
`requirement-coupling`, which this entry does not route; no route is added.
The quotations, the readings and the sentences not adopted are in the
evidence register's dispositions for CS-43 and CS-44.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The reversals remain source evidence only.

The catalogue-solutions CS-39 merge reconsulted the saved primary Azure
Context/Solution, Problems and considerations and When to use text, with a
public-page verification on 7 October 2026. Only the consistency stated above
is credited. Resource-pooling examples, complementary resource profiles,
checkpointing and the production-monitoring recommendation are recorded
without adoption. CCP Shared Component's equal-functionality/common-service
premise is a comparison only, not a synonym for this entry. No source wording,
code or figure is adapted; no blanket Azure/CCP reuse grant is verified. The
bounded source reads, unsupported contracts and dispositions remain in
`docs/catalogue-evidence/solutions-requirement-and-regroup-k541.md` in the
Grove repository.

**Admission record.** Revision 1's author was the commissioned seed session
`seed-boundary-consolidation-k167`, and its admitter the same session, acting
under the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Revision 2's author and admitter is
`publication-scoping-facade-retirement-a-k545`, acting under the repository
owner's commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`). Independence: **self-admitted**: each revision's
author and admitter are one session, so admission supplies no independent
support. Rationale: the full entry was read against the entry form; the
`transition` field is triggered by outside consumers and pipelines, and
`requirement` by the branch that retires a published endpoint alias or stops
delivering a published deployment-level promise, triggered by publication, not
by the consumer inventory; the `either` answer
follows because the shared version-lock case and the shipped-data case are both
served by the same packaging; the report-renderer near miss tests the failure
and trust record (quality), distinct from the contrast's logical-interface
condition (well-formedness). The evidence register holds the record. Revision
3's author and admitter is the maintenance session `merge-hides-nothing-k577`, a
child of `merge-inverse-whole-predicate-k242`, under the commission for the
catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf;
it remains self-admitted.

**Revision record.** Substantive revision 3, by `merge-hides-nothing-k577`
under `merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material:
the contraindication said to merge the units where they also change together
and the logical boundary hides nothing, and the `alternative-to` row to merging
said that where the units change and release together and the boundary also
hides nothing both boundaries can go. Each now takes changing together, and
releasing together, as signals, lists merging's whole predicate in the
contraindication and hands the row to it, and says that where the predicate is
not shown to hold this move keeps the logical boundary. The Boundary effect,
the well-formedness cell that names merging as the question, routes,
preconditions, near miss and other relations were read and left, and no
quotation was added. Revision 2 had no recorded application, so no exposure is
carried. Substantive revision 2 repairs the publication scoping
(`requirement-branch-publication-scoping-k223`, its classification record
`docs/catalogue-evidence/requirement-branch-publication-scoping-k223.md`). The field also covers a queue, topic or store published to a party outside the change, and the preservation precondition says a published promise either holds or is dropped first through the record. The
entry declared no `requirement` field, though its Transition retired each
published endpoint alias once its consumer's owner had "moved or confirmed", and
dropped the separate-rollout and isolation promises with no record. It now
declares the field, scoped to the branch that retires a published alias or stops
delivering a published deployment-level promise. The introduction, the authority
precondition, a new Application step, the transition's end condition and
stopping states, the obligation rows, the costs, the falsifiers, the recovery
and the positive case state the same test: publication triggers the record,
whoever has moved, and the owners' confirmations say only when the contract
owner may retire the alias. The entry carried no incidental-label sentence to
repair. Revision 1 was the first admitted text. Consumers identify this text by
its enclosing VCS commit or export digest. An editorial change by `worked-examples-k30` named the worked example in Examples; no claim changed. An editorial change by `moves-over-split-k196` merged the catalogue-moves register's CM-71. It added three aliases, the catalogues' evidence and the inverse the recovery already described, as a named, unlinked relation. No claim changed. An editorial change by `moves-unmapped-and-screened-k207` added one evidence row from the register's CM-U1, supporting the recovery's existing condition. No claim changed. An editorial change by `forces-over-split-k263` merged the catalogue-forces register's CF-71 and CF-72 as evidence for the logical and physical distinction, the Result and the data-cost clause of the route, with no alias. No claim changed. An editorial change by `forces-unmapped-and-screened-k274` added one evidence row from the catalogue-forces register's unmapped CF-U3 and CF-U1. Richardson's library-version sentence supports the existing one-version precondition; a question on scaling is recorded as consistent with the scaling-record precondition, and two limits and Service Cutter's CC-7 as not adopted. No alias, route or relation was added. No claim changed. An editorial change by `smells-over-split-k325` recorded the catalogue-smells register's CS-40 with no field supported. Its sentences on an over-fine service are cited in the merge entry, and recognition texts at the scale of services as signals, a floor of one service for each team as an observation for the co-lifecycle precondition and a consolidation that goes too far as a failure mode are recorded as not adopted. No alias, signal, precondition, contraindication, cost, route or relation was added. No claim changed. An editorial change by `smells-deployment-split-k326` recorded the catalogue-smells register's CS-43 and CS-44. Richardson's two sentences on the distributed monolith, one on a release and one on a change, are recorded and cited for no signal. His remedies of a merge, fewer services and a monolith are consistent with the move, and no more, and the cost of a merge with the authority precondition. A commit history as an observation for the co-lifecycle precondition, a release gated on an end-to-end test as a signal and an operation's availability as a fact of the route are recorded as not adopted. No alias, signal, precondition, contraindication, cost, route or relation was added. No claim changed.

An editorial change by `solutions-requirement-and-regroup-k541` adds only
CS-39's scoped consistency evidence and provenance. Substantive revision 1,
the original admission and untested standing remain. The old/new source
locators and unchanged-meaning rationale are recorded in
`docs/catalogue-evidence/solutions-requirement-and-regroup-k541.md` in the
Grove repository.

**Agent premise.** The human-era premise is that deployments are split along
team lines, so each team ships on its own schedule (DM-A §5.8: Conway; Istio's
"disparate teams"). Where parallel agents need separable work, the survey's
hypothesis is fewer reasons to split deployments and more reasons to isolate
logically, with first-hand support (DM-A §5.8), and DM-B's reading of Istio is
that operator cost motivated the consolidation and that automated operations
may lower it without making distribution free. DI's default is to commit to
logical boundaries early and defer deployment boundaries (§13.4, Low).
Isolation, trust and scale are machine costs, and DM-A §5.8 lists distribution
costs as unchanged by who writes the code. Each of these is a hypothesis for
the trials.

## Examples

**Invented positive case.** In the photo-book tool above, the last six releases
were each a train of three deployments, and the imaging library's three copies
drifted twice. The three services are run by one team, none handles
untrusted input differently from the others, none holds separate credentials,
and their load is one curve. Each has a message interface that its own tests
check. Pack them as three modules of one deployable, replace the object-store
handoff between layout and print preparation with an in-memory call through the
existing interface, keep one imaging library version, and keep the three old
endpoints as aliases. They were published to the two outside callers, so
retiring them drops them whoever has moved: each retirement waits for the
requirement record and its owner's decision as well as for the two callers'
move. The next format change is one release.

**Invented contrast.** Two services release together and are owned by one
team, and a designer proposes packing them. But the interface between them is
a table that both read and write directly: there is no module contract to
keep, and packing would only remove the network hop from a tangled pair. Unlike
the near miss, no isolation or trust need is recorded. The logical-interface
condition fails instead. Give the shared table one owner first, or merge the
two, and only then decide the deployment.

**Worked example.** The skill's `references/example-existing-system.md` replays Istio's consolidation as a contrasting case, where the target is supported and the route is a named gap. The skill's `references/example-from-a-brief.md` cites Prime Video as a finding. It is a replay, not an application record, and leaves this entry untested.
