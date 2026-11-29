---
id: invert-a-dependency
substantive-revision: 2
title: Invert a dependency onto an abstraction its user owns (dependency inversion)
kind: enabling
entanglements: [dependency-tangle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [dependency inversion, dependency inversion principle]
conditional: [transition, checkability]
---

# Invert a dependency onto an abstraction its user owns

Adapted from row C12 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The cases
below are invented; they are neither executions nor results. Selection comes
first: read the route, its preconditions and the near miss before the
application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules this entry answers to.

## Selection

**Entanglement.** A unit that holds a policy depends directly on a unit that
holds a detail: a rule engine calls a particular store's classes, a planner
constructs a particular solver. The dependency points from the more stable,
more valuable decision towards the more changeable one, so a change to the
detail reaches the policy, and the policy cannot be built, checked or reused
without the detail. Where the detail also depends back on the policy, the
edge closes a cycle.

### Route: dependency-tangle

**Choose when:** A candidate boundary is obstructed because a policy-holding
unit depends on a detail-holding unit; the policy's need can be stated as an
abstraction written in the policy's terms and owned beside it; the detail can
implement that abstraction without the policy depending on anything the
detail alone defines; and a variation or a check that needs the detail
replaced actually exists. Check [the preconditions](#conditions), especially
that something varies.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; the direction rule and the speculative-interface cost come from the
source, and the ownership and stated-need conditions are synthesis.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `dependency-tangle` question asks whether the
obstructing dependency participates in a cycle. Inversion reverses one edge.
Where the edge points the wrong way but lies on no cycle, the answer is `no`
and inversion corrects the direction. Where it lies on a cycle, the answer is
`yes`, and reversing the edge is one of the two ways Martin gives for breaking
a cycle (DM C13). Applicability implies neither answer.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the definition of the interaction, currently
held by the detail unit as its own interface, from the detail's
implementation. The definition moves to an abstraction owned beside the
policy, and the detail unit keeps only its implementation of it. A
responsibility currently under one owner is separated, so the current-unit
regroup alternative is owed: keep the policy and the detail under one owner
and compare. If the scoped design has no current detail unit, only an intended
one, record that structural fact.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `dependency-tangle`: a change of storage, device, format or algorithm choice
  forces edits in the units that hold business or planning rules.
- `dependency-tangle`: checking a policy requires building or starting the
  concrete detail it names, because nothing else satisfies its dependency.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The abstraction can be stated in the policy's terms, not as the detail's interface renamed | Well-formedness | Write its operations and their meaning. If they copy the detail's calls one for one, the policy still depends on the detail's shape; name the need first, or leave as is |
| The detail can implement the abstraction without the policy importing anything the detail defines | Well-formedness | Trace the types in each operation's signature. A signature that mentions the detail's own types keeps the dependency; move or restate those types first |
| Every implementation meets the abstraction's semantics, including failures | Preservation | A conformance check run against each implementation. Without it, a check of the policy against a substitute establishes only that composition; conformance stays unknown, not satisfied |
| A change or check scenario actually needs the detail replaceable | Quality | Name the scenario and compare its reach before and after. When nothing varies, the interface is speculative (DM C12); treat an unsupported prediction as a probe |
| The policy's and detail's owners are known, and the change of ownership of the interface is authorised | Authority | The detail's owner must accept implementing an interface it does not own; a published detail interface keeps its consumers until they move |

**Contraindications and alternatives.** When nothing actually varies, an
inverted interface is speculative: keep the direct dependency (DM C12). When
the detail is an external mechanism such as a database, device or remote
service, and the abstraction must state purpose-specific interactions with
their consistency and failure semantics, [put the mechanism behind a
purposeful port](entry-purposeful-ports.md), which is that case worked out.
When the dependency closes a cycle through a responsibility that belongs
elsewhere, [move the responsibility](entry-move-responsibility-to-break-a-cycle.md)
rather than add an interface. When the two units always change together,
compare the regroup alternative (the regroup in Relations). That is a signal,
and merging's whole predicate decides: at least one of its two-sided tests met
by a recorded observation or a stated scenario, the reason the units were
separated no longer holding, with no isolation, trust, scaling or
independent-ownership need keeping them apart, no other consumer depending on
them staying apart, and a merged unit that joins no larger coupled cluster.
Changing together is one of those tests, not the reason, and does not show that
nothing keeps the units apart. Callbacks, one form of inversion, are called a
"last resort" for levelization in the survey's secondary notes (DM C15).

**Near miss.** An ordering module depends on a pricing module, and pricing
depends on ordering's order type. A designer introduces a pricing interface
beside ordering, but its operation returns `PriceBreakdown`, a type defined
in the pricing module. The edge looks
inverted, but the interface's signature still names the detail's types, so
ordering still depends on pricing's definitions and the cycle persists. The
distinguishing fact is the signature's vocabulary. Restate the result in
ordering's terms, or move the shared type to its owner first.

**Forces.** Both policy and detail depend on an abstraction the policy owns,
so the detail can be replaced and the policy checked without it. Interfaces
are extra units to maintain, and an abstraction nothing varies behind is
speculative. (DM C12)

## Application

1. The designer names the policy unit, the detail unit and the scenario that
   needs the detail replaceable or absent.
2. The designer states what the policy needs from the detail, in the policy's
   terms, as an abstraction with its results and failures, and places it with
   the policy's owner.
3. Make the detail implement the abstraction, keeping its existing interface
   for other consumers during the change. Where checks need one, write a
   substitute implementation, and one conformance check every implementation
   must pass.
4. Change the policy to depend only on the abstraction, and move construction
   of the detail to a composing unit that knows both.
5. Confirm with a dependency check that no path from the policy reaches the
   detail, then compare observable behaviour on the same inputs.

**Transition (conditional field).** For an existing system, the detail
implements the new abstraction beside its existing interface first. The policy
moves to the abstraction one call at a time; direct and inverted calls coexist
until the last moves, and each intermediate composition uses the same detail,
so no state migrates. The supported stopping state has the policy reaching the
detail only through the abstraction. The detail's existing interface stays for
its other consumers; retiring it is a separate change with its own consumers.

## Result

**Contracts.** The abstraction, owned beside the policy, states the
operations, results and failures the policy relies on. Each implementation
honours it. The policy depends only on the abstraction; a composing unit
chooses and constructs the implementation.

**Preserved obligations.** Preserve the policy's observable behaviour with the
current detail, including failures that the detail reported and the policy
handled.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Define the interaction between policy and detail | Moved from the detail unit to the abstraction's owner, beside the policy | Review each operation for the detail's vocabulary |
| Choose and construct the implementation | Moved from the policy to a composing unit | Dependency check: no path from the policy to the detail |
| Implement the interaction correctly | Unchanged in the detail, now against the abstraction | Conformance check against the real detail |
| Keep substitutes in agreement with the real detail | Introduced for the abstraction's owner | The same conformance check run against each substitute |
| Make the policy's decisions correctly | Unchanged; checkable against a substitute | Policy checks with a substitute |

**Costs and failure modes.** The abstraction and the composing unit are extra
code, and the abstraction becomes a contract both owners must keep. An
interface nothing varies behind is speculative. A substitute more permissive
than the real detail lets policy checks pass while the real composition fails.
An abstraction written in the detail's terms keeps the dependency under a new
name.

## Check and recovery

Check **preservation** by running the policy's external operations with the
real detail before and after, including the detail's failures. These are
proposed checks, not results.

Check **improvement** with the named scenario: replace the detail, or check the
policy without it, and count which units change. Falsifiers include a detail
change that still reaches the policy, a dependency path that survives the
inversion, and a conformance check that the real detail fails.

**Verification benefit (conditional field).** The local property is the
policy's behaviour against the abstraction, checked with a substitute without
building the detail. The real detail's conformance to the abstraction remains
a composition assumption, discharged by the conformance check against it. No
joint-extent counts or savings have been measured for this invented case.

**Inverse/recovery.** Make the policy depend on the detail directly again and
delete the abstraction; its consumers were internal, so nothing observable
changes. If other consumers adopted the abstraction meanwhile, they move first.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Put external mechanisms behind purposeful ports](entry-purposeful-ports.md) | The detail is an external mechanism, and the abstraction must carry its consistency and failure semantics |
| `alternative-to` | [Move responsibility to break a cycle](entry-move-responsibility-to-break-a-cycle.md) | The edge closes a cycle because a responsibility sits with the wrong owner |
| `alternative-to` | Baseline: leave as is | Nothing varies behind the detail, and checks with it are cheap |
| `alternative-to` regroup | [Regroup the policy and the detail under one current owner](entry-merge-units-that-change-together.md) | The two always change together, or the detail has no other consumer; compare one owner's reach with the inverted pair's |
| `inverse-of` | Depend on the detail directly again (named unlinked alternative) | The abstraction proved speculative; structural only |

## Evidence

**Origin.** Adapted from the combined research's C12 transformation. The
routing predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| High-level policy should not depend on low-level detail; both should depend on an abstraction the user owns, so details can be replaced | DM C12 reports Martin 1996 (A): design-principle argument with examples, no measurement. One survey only. |
| Extra interfaces are the cost, and inversion is speculative when nothing varies | DM C12's cost column; source argument, no measurement |
| Inversion is one of two ways to break a cycle | DM C13 reports Martin 2000 (A) |
| The second of those two ways, in Martin's words | Martin: "Cycles can be broken in two ways. The first involves creating a new package, and the second makes use of the DIP and ISP." ("Granularity" and the 2000 paper, read in full by the register, which says in neither which holds the sentence). Via the catalogue-forces register, CF-50 (A). By our reading it is the statement DM C13 reports in the row above: a further reading of the same source, not a second one. It names interface segregation beside inversion; that principle is the register's CF-41, since admitted as [giving each client group its own interface](entry-give-each-client-group-its-own-interface.md), whose group interfaces stay in the provider's terms under the provider's owner and so are not this entry's abstraction |
| Depend on what changes less: a dependency on something of low volatility is a good one | Martin: "Depend in the direction of stability."; "a “Good Dependency” is a dependency upon something with low volatility."; and "Any package that we expect to be volatile should not be depended upon by a package that is difficult to change!" ("Stability" and the 2000 paper; full access). Larman's Low Coupling, as its sample chapter applies it: "higher coupling in and of itself is not a problem; rather, it is especially coupling to unstable things that is a problem." (summary access). Via the catalogue-forces register, CF-51 (A). Supports the Entanglement's direction claim and the first signal, that a change to the detail reaches the policy. Stable Dependencies names a criterion, not this move, and gives no alias |
| The principle's own limit: a concrete unit that does not change is a good dependency | Martin: "The DIP makes the assumption that anything concrete is volatile." (same sources). Via the catalogue-forces register, CF-51 (A). Supports the first contraindication and the quality precondition for one of its scenarios: where the scenario is a change to the detail that reaches the policy, a detail that does not change supplies none, and the direct dependency stays. His example of the exception: "the string.h standard C library is very concrete, but is not at all volatile." (quoted in the register's CF-03 record, to which CF-51's points). The same author's limit on the principle DM C12 reports, so not a second source. **Recorded, not adopted:** that the detail does not change, as a contraindication by itself, which the register proposes. The quality precondition also admits a check that needs the detail absent and a second implementation to be offered, and neither turns on whether the detail changes; the second signal names a detail that must be built or started before the policy can be checked, which an unchanging detail can still be. Martin's example has neither scenario in view, so it does not narrow them. Martin's "Not all packages should be stable" limits his criterion and supports no field here. His proxy, "there is one factor that influences volatility that is very easy to measure. I call this factor stability.", is a metric, which the register lists among its instruments (§5.1) |
| Callbacks are a "last resort" for levelization | DM C15, from secondary notes on Lakos, whose book the survey read only as a table of contents; weak and unverified |
| The move is catalogued at the component scale as callbacks and protocol classes | Lakos's Callbacks, "Client-supplied functions/data that enable lower-level subsystems to perform specific tasks in a more global context.", in five flavours (data, function, functor, protocol, concept), and his Pure Abstract Interface, or protocol class, after which there are "Absolutely No Compile- or static Link-Time Dependencies" between client and implementation (CppCon 2016 slides 273–366 and 577–585, slide 580; summary access). Via the catalogue-moves register, CM-53 (A). Supports the dependency check's no-path condition at the physical scale. Lakos calls the data callback "Effectively Demotion" (slide 274), which is [moving the shared part down](entry-move-responsibility-to-break-a-cycle.md), so "callbacks" names more than this mechanism and gives no alias; the protocol class names the abstraction, not the move |
| Inverting severs a dependency that obstructs checking | Feathers 2002: "Fortunately, you can easily sever the connection between any two objects. This is known as dependency inversion". His Extract Interface, Extract Implementer and Adapt Parameter are catalogued for it (ch. 25, from the contents and index; the technique text is not read). Via the catalogue-moves register, CM-53 (A). Supports the second signal. The techniques are named for putting code under test, the register's CM-57, so they give no alias; CM-57 admitted them as the parameter placement of [breaking a dependency to create a test seam](entry-break-a-dependency-to-create-a-test-seam.md), the step before an inversion no check yet protects |
| The persistence case: the domain owns the repository's interface, and only the composition knows its implementation | Schwentner's Split Repository into Interface and Implementation, commented alias "Apply DIP": "Database access is a technical detail that the domain layer should have no knowledge of." and "Only the configuration of the dependency injection is allowed to know the repository implementation." (full access). Via the catalogue-moves register, CM-53 (A). Supports Application step 4. Our reading: a database is the external mechanism the first contraindication routes to [purposeful ports](entry-purposeful-ports.md), which cites the same step as the follow-up of its storage split; "Apply DIP" is already this entry's alias |
| Extracting an interface is catalogued for shared client subsets | Fowler's Extract Interface (1st ed. p. 341; one-line summary and ch. 3): "Several clients use the same subset of a class's interface, or two classes have part of their interfaces in common." Via the catalogue-moves register, CM-53 (A). Our reading: it supplies step 2's abstraction, but its trigger is client subsets and the interface has no stated owner, so it gives no alias. The client-subset trigger is now evidence in [giving each client group its own interface](entry-give-each-client-group-its-own-interface.md), where the name gives no alias either |
| Abstractions and their managers are extra units | OORP, Transform Conditionals into Registration: "You have to define two new classes, one for the object representing tool representation (plugin) and one for the object managing the registered tools (plugin manager)." (L1112; full access). Via the catalogue-moves register, CM-53 (A). Supports the cost of extra interfaces. The pattern is driven by conditional dispatch, the register's CM-06, now [replacing type dispatch with variant units](entry-replace-type-dispatch-with-variant-units.md), where it is evidence for the selection point's registry option, so it gives no alias. Bisig's Architectural Refactoring Tool knowledge base entry Introduce dependency injection to improve maintainability and testability (ar/27; full access) is named by the register for step 4 without its fields, so it supports only that the step is catalogued |
| **Recorded, not adopted:** a count of an abstraction's users or of its subtypes as an observation for the route's variation clause, and an abstraction whose users are outside the analysed code as a near miss | The catalogue-smells register's CS-42 files the smell catalogues' Speculative Generality as a duplicate of the limit that the catalogue-forces register's CF-03 states, protect only a variation that can be named, and names this entry first of four whose conditions on variation it says CF-03's disposition fed. What the smell catalogues say of an unused hierarchy is cited in [merging units that change together](entry-merge-units-that-change-together.md), whose third signal has a level of a hierarchy that nothing uses and whose aliases carry the remedies' names. It describes an abstraction that exists, where this route starts from a policy that depends on a detail. The record's two proposals for the four entries are recorded here, in the one that it names first and whose fields use the smell's word. **The tests as observations.** Fowler's test is that the only users of a function or class are test cases, and the design-smell article's is a supertype with at most one concrete subtype. Neither is adopted for the route's clause that a variation, or a check that needs the detail replaced, actually exists. Before the move there is no abstraction whose users or subtypes could be counted, and the quality precondition asks for a named scenario and its reach. After it, an inversion made for a check alone leaves an abstraction with one concrete detail in the production code and a substitute in the checks. Read on the production code alone, the subtype test counts one concrete subtype there, where the route counts the check as a ground; read with the code of the checks, it counts two, and the record does not say which reading is meant. On the first reading the test would narrow the route, which is a material change, and on the second it adds nothing to the scenario that the quality precondition asks for. Fowler's test reads the users of a function or class, and the policy uses the abstraction, so the test reads nothing that the clause asks. The sources give no case. This entry already keeps the direct dependency, or calls an interface speculative, where nothing varies behind the detail: in the quality precondition, the first contraindication, the Forces, the Costs, the baseline relation, the unlinked inverse and the contrast. A count of subtypes is credited to none of them. **The near miss.** The design-smell detector's authors report that it flags an abstraction wrongly, for the most part, where the project that uses it is not included in the analysis. Of the three tests for a proposed near miss, the first fails: a reader could not take this route to hold for an abstraction that already exists, since the route's first clause has a policy-holding unit that depends on a detail-holding unit, and the abstraction is what the move writes. The near miss is unchanged. **A mark.** By the register's account, Jerzyk & Madeyski set the smell against making a fixed binding replaceable; this record has no sentence of theirs for it. The two sentences behind it are in [breaking a dependency to create a test seam](entry-break-a-dependency-to-create-a-test-seam.md), whose row reads them as consistent with the first contraindication here, and no more. The mark adds no case, and nothing is added. Via the catalogue-smells register, CS-42 (A). [Hiding a changeable decision](entry-hide-a-changeable-decision.md), [separating policy from mechanism](entry-separate-policy-from-mechanism.md) and [purposeful ports](entry-purposeful-ports.md), the other three, are not edited; the evidence register's disposition for CS-42 answers the proposals for each and has the quotations |
| A supertype that refers to its subtype, as the smell catalogues describe it, with what was found of it and two exceptions to it. **Recorded, not adopted:** a client that names both an abstraction and its implementation, as a signal, and a factory or composing unit, as a near miss | The catalogue-smells register's CS-51 files three structures under one title, as a specialisation of this entry. **A supertype that refers to one of its subtypes.** The design-smell article's definition is consistent with the Entanglement, and no more, on our reading of the supertype as the more general unit and the subtype as the more specific; inheritance then supplies the edge back that closes a cycle. The definition does not say that the supertype holds a policy or that the subtype changes more, and it shows no clause of the route. The same article's remedy for a supertype that needs its subtypes' services, a state or strategy object, is recorded in the evidence register and cited for no field here: those objects are an alias of [replacing type dispatch with variant units](entry-replace-type-dispatch-with-variant-units.md), and nothing in the remedy tells that entry's mechanism from this one's. **A client that names both.** Azadi et al. describe a client that uses a service through an abstract type and also names one concrete implementation of it. It is not adopted as a signal: the sources give a definition and no case. By our reading the structure is already here, as a state counted against a finished move, where the client holds a policy: the Contracts have the policy depend only on the abstraction, a path from the policy to the detail that survives is a falsifier, and the Transition has direct and inverted calls coexist until the last call moves. Where the client is the composing unit, naming both is the Contracts' own result. The definition does not say which the client is. **What was found of the record's structures**, which no signal here states. Judged: Mo et al. showed three groups of their inheritance pattern to one system's architect, who rejected one as cheap to maintain; the project had 102 detected instances, neither of their papers reports precision or recall, and the record does not say which form the groups were. Reported: Arcelli Fontana et al. 2016 say, citing others, that a supertype's knowledge of its subtypes is common in programs and has not been shown to harm maintainability; theirs is a synthesis with no rates. Against that, Azadi et al. hold that a supertype which refers to its subtype is more probably a mistake than an ordinary cycle is, and the record has no instance for it. Measured effect: none. **The near miss.** A factory or composing unit is not adopted as a near miss. The first clause of the route has a unit that holds a policy, and this entry gives its composing unit the work of choosing and constructing the implementation and no policy, so a reader would not take the route to hold for it. **The first exception.** The design-smell article accepts the smell where the two types are known not to change. On the reading above that is consistent with the first contraindication and the quality precondition, for the scenario of a change to the detail that reaches the policy, and no more: it is hedged and has no case. That the detail does not change is still not adopted as a contraindication by itself, for the reason in the row above on the principle's own limit. **The second exception.** The same article accepts a supertype that refers to its subtypes where the supertype is the point at which they are registered or made, so that clients name the supertype alone. By the register's account, Arcelli Fontana et al. favour leaving a supertype that names its default implementation; the record does not reproduce their case. On the reading above, this entry's result would move the construction of the subtype to a composing unit, and its check would count the supertype's reference to the subtype as a path that survives. Whether the route would hold for either case is not shown. The first is for changes that are not anticipated, which the quality precondition treats as a probe, and the record has no more of the second than that a default exists. So no disagreement with this entry is shown, no contraindication is added, and both exceptions are recorded as their authors' own. The row above from CS-42 lists fields in which this entry already keeps the direct dependency or calls an interface speculative. Read against the entry in its order, that list leaves out the route's last clause, the regroup in the Boundary effect, the cell of the first precondition, which says to name the need first or leave the dependency as it is, the fourth contraindication and the regroup relation, for two units that always change together, the Evidence rows on the cost of extra interfaces and on the principle's own limit, and the Agent premise. Among costs it leaves out the introduced obligation to keep substitutes in agreement with the real detail. The nearest of all these is the baseline relation, and neither source says that nothing varies. Via the catalogue-smells register, CS-51 (A; M for Mo et al.). The evidence register's disposition for CS-51 has the quotations, the samples and the tests |
| A dependency on a less stable unit, as the smell catalogues and their detectors describe it, with what was found of it. **Recorded, not adopted:** a practice that one study's authors call the smell, as a caution about this entry's result | The catalogue-smells register's CS-54 files a dependency against stability as a specialisation of this entry and a duplicate of the catalogue-forces register's CF-51. **The definition.** Azadi et al. define the smell by a dependency on a component that is less stable than the one that depends on it. It is consistent with the Entanglement's direction claim, and no more: the definition does not say what less stable is, and by the register it is a metric on a snapshot in two tools and co-change in the history in a third, which the authors expect to give different results. **Martin's exception.** Two more sentences of the paper behind the row above on the principle's own limit say that a dependency on a concrete module is acceptable where the module is proven and does not change, and that concrete packages on which many depend do no harm where they are unlikely to change. Each is consistent with the first contraindication and the quality precondition, for the scenario of a change to the detail that reaches the policy, and no more: the first is hedged, and the second is put in terms of the author's metric, which the record does not define. They add no source. **What was found of the smell as a detector reports it**, which no signal here states. Judged: of 14 detections by one detector on one library, at its hardest tier, 6 were judged genuine, 6 partly valid and 2 intended, by one author and then two more annotators, in a preprint; the register does not give the detector's rule. Perception: a study of 21 practitioners in three companies has the smell seen as harmful and not critical, and calls it less visible than other smells without tooling; the record does not say whose remark that is. Prevalence: a detector found it in 95 of 103 projects (the register's report). Measured effect: none. **The caution.** Sas et al. 2021 report practitioners who put an interface of its own in front of components that change often, so that their changes spread less, and call that the smell misread as good practice. The register reads the practice as this entry's move, and proposes a caution that a metric detector scores this entry's result as a defect. Neither is adopted. The report does not say which unit owns the interface, or which way it and the components behind it depend. In this entry's result the policy depends on the abstraction alone and the detail implements it. So by our reading the policy then depends on no less stable unit, unless a tool counts the abstraction with the units that implement it, which the record does not say. The composing unit does depend on the detail, and how a tool scores it is not in the record either. An interface in front of what changes is also in the results of [restricting dependencies to declared paths](entry-restrict-dependencies-to-declared-paths.md), [hiding a changeable decision](entry-hide-a-changeable-decision.md) and [purposeful ports](entry-purposeful-ports.md), and nothing in the report tells them apart. It is credited to no field. Via the catalogue-smells register, CS-54 and §4.8 (A; M and X for the studies, by the record's grading). The evidence register's disposition for CS-54 has the quotations, the samples and the judges |
| An interface can be placed separately from its implementation so that its client need not depend on that implementation | Fowler's [Separated Interface](https://martinfowler.com/eaaCatalog/separatedInterface.html), public intent/motivation (fresh primary read; A), via catalogue-solutions CS-23. General-form consistency with the existing Contracts' implementation separation only. Package separation does not establish policy-owned meaning, signature freedom from detail types, actual variation/check need, conformance or migration/compatibility. No alias, packaging delivery, dependency route or substantive condition is added |
| The ownership and signature-vocabulary conditions, the near miss and the `either` routing answer | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.2, rows C12, C13 and C15, and the
underlying survey `docs/research/decomposition-moves-a.md` rows 12, 13 and 15
with its dependencies paragraph quoting Martin 1996 and Martin 2000. Access
here is survey-mediated, not a fresh primary-source read. No primary text is
quoted, and no permission to reproduce primary prose, code or figures is
inferred from survey access.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-53, §1
(access and licences), §4 and §8.1. Its access was summary for Lakos's slides,
Fowler's first-edition summary and Feathers's contents, index and 2002 paper,
and full for Schwentner's entries, OORP's LaTeX sources and Bisig's tool
knowledge base, which is Apache 2.0. The quotations and locators are the
register's, which it checked against its saved source texts. The books are
summarise-only, OORP is CC BY-SA 3.0 and briefly quoted, and nothing is
adapted. The register leaves the transition and the near miss empty. The
survey's "last resort" grading of callbacks (DM C15) is not in the register's
quotations of the slides, so it stays as the survey's secondary note.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-51,
the remedy sentence of CF-50, the Martin example in CF-03's record that CF-51
points to, §1 (access and licences) and §5.1. Its access
was full for Martin's postings and summary for Larman's sample chapter. The
quotations are the register's, which it checked against its saved source
texts. Both sources are summarise-only, and nothing here adapts their wording.
The register files CF-51 under `dependency-tangle`, this entry's route, with
`shared-decision` as a secondary kind, which is not added. Khononov's
volatility and Richardson's use of the principle on his deployment-pipeline
page are listed in CF-51's record without a quotation and support no field.
Criteria judge a dependency and preserve nothing, so this entry's preservation
preconditions stay its own.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-42,
with its §1. Nothing is quoted here and no field is supported: the two
proposals that the record makes for the entries with a condition on variation
are recorded as not adopted, with a mark from Jerzyk & Madeyski's catalogue.
What the smell catalogues say of an unused hierarchy is cited in [merging
units that change together](entry-merge-units-that-change-together.md).
Speculative Generality names a situation and gives no alias. The record's
Kinds line gives `over-split`, which is not this entry's route, and no route
is added.

A second catalogue-smells merge used the register's CS-51 and CS-54, with its
§1, §4.3, §4.8 and §4.10. Nothing is quoted here. The register's access was
full for the design-smell article, Azadi et al., Mo et al., Arcelli Fontana et
al. 2016 and Martin's paper, and it gives the studies of Dinu et al. and Sas
et al. as its §4 has them. All of these are summarise-only, and nothing here
adapts their wording. Martin's paper is the one that the catalogue-forces
merge read for CF-51, so its two further sentences add no source. The records'
names, such as Cyclic Hierarchy, Subtype Knowledge and Unstable Dependency,
name a situation and give no alias. Both records' Kinds lines give
`dependency-tangle`, this entry's route, and no route is added. The register
leaves measured effect empty for CS-51 and evidence for either move empty for
CS-54.

The catalogue-solutions CS-23 merge used the register's §1–2, its owned
record and the bundled §4.3 PoEAA referral. Fowler's public intent and complete
motivation were freshly read through the chapter-continuation link; the
diagram, linked chapter and full book remain unmined. Copyrighted, with no
adaptation grant established; fresh summary only, with no quotation, code or
figure. Whole-contract comparisons, unsupported fields, source correlation
and old/new locator mapping are in the repository's
`docs/catalogue-evidence/solutions-translation-and-interface-placement-k535.md`.
No semantic preservation or implementation conformance is credited. Existing
evidence retains its original access and limits.

**What each source preserves.** Martin's principle states no refactoring
invariant. Fowler's refactorings keep observable behaviour, and Feathers holds
"existing functionality invariant" (ch. 1, the register's CM-57). The
register records none for Lakos's, Schwentner's or Bisig's entries. This entry's
preservation preconditions are its own (catalogue-moves register §8.1).
The catalogue-smells register's record for CS-42 describes a smell and names
its remedies, and states no preserved property.
Its records for CS-51 and CS-54 describe smells, report studies of them and
name remedies, and state no preserved property.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. Source-reported uses of the principle remain source evidence
only.

**Admission record.** Author: the commissioned seed session
`seed-dependency-tangle-k143`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `either` answer follows because inversion corrects
a wrong-direction edge on or off a cycle; the pricing near miss tests a
signature that still names the detail's types, distinct from the contrast's
quality condition that nothing varies. The evidence register holds the record. Author and admitter of revision 2: the maintenance session `merge-contraindications-k580`, a child of `merge-inverse-whole-predicate-k242`, acting under the repository owner's commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf, self-admitted in the same way.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial change by `seed-merge-moves-k166` linked the now-admitted merge-units-that-change-together (DM C66) regroup alternative in Relations; no claim changed. An editorial change by
`dependency-shape-merges-k212` merged the catalogue-moves register's CM-53 as
evidence, with no alias, and stated what each source preserves. No claim
changed. An editorial change by `test-seams-dependency-breaking-k220` linked
the now-admitted seam entry (CM-57) in the Feathers evidence row, as the home
of the techniques that row names; no claim changed. An editorial change by
`variation-type-dispatch-k232` linked the now-admitted CM-06 entry in the
OORP registration evidence row, where the pattern is also evidence; no claim
changed. An editorial change by `forces-dependency-shape-k267` merged the
catalogue-forces register's CF-51 as evidence for the Entanglement, the first
signal, the first contraindication and the quality precondition, and the
remedy sentence of CF-50 as a further reading of the cycle row's source,
with no alias or route. That the detail does not change is recorded as not
adopted as a contraindication by itself. No claim changed. An editorial
change by `forces-client-interfaces-k271` linked the now-admitted entry for
interface segregation (the catalogue-forces register's CF-41) in the two
evidence rows that name it. No claim changed.
An editorial change by `smells-over-split-k325` recorded the two proposals
that the catalogue-smells register's CS-42 makes for the entries with a
condition on variation: a count of an abstraction's users or of its subtypes
as an observation for the variation clause, and an abstraction whose users are
outside the analysed code as a near miss. Neither is adopted, and a mark that
sets the smell against making a fixed binding replaceable adds nothing. No
alias, signal, near miss, contraindication, cost, route or relation was added.
No claim changed.
An editorial change by `smells-cycles-and-direction-k330` merged the
catalogue-smells register's CS-51 and CS-54 as evidence, with no alias,
signal, near miss, contraindication, cost, route or relation. A supertype that
refers to its subtype and a dependency on a less stable unit are each
consistent with the Entanglement, and no more, the first on a stated reading.
A client that names both an abstraction and its implementation as a signal, a
factory or composing unit as a near miss, and a practice that one study's
authors call the smell as a caution about this entry's result are recorded as
not adopted. Two sources' exception for a supertype that names its subtypes is
recorded as its authors' own, with no contraindication added. No claim
changed.

Editorial evidence by `solutions-translation-and-interface-placement-k535`
merges CS-23's implementation-separation consistency only. Substantive
revision 1, admission and untested exposure remain: no selection, mechanism,
necessary answer, preservation, check, alias, relation or application result
changes. The external delivery record maps the earlier and current locators.

Substantive revision 2, by `merge-contraindications-k580` under `merge-inverse-whole-predicate-k242` (classification record `docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material: the contraindication said that when the two units always change together the regroup alternative applies, on one test with no hand-over. It now compares the regroup alternative, lists that entry's whole predicate and says that changing together is one of its tests, not the reason, and does not show that nothing keeps the units apart. The typed regroup row, which nominates the regroup on facts and says to compare one owner's reach with the inverted pair's, and the Boundary effect's owed regroup were read and left. The routes, preconditions, near miss and other relations were read and left, and no quotation was added. Revision 1 had no recorded application, so no exposure is carried.

**Agent premise.** The human-era premise is that interfaces cost reading and
maintenance, so inversion waits for a real variation. An agent may write
interfaces and substitutes cheaply; whether that invites speculative inversion
that hides the dependency without removing it is a hypothesis for the trials.
Cheap writing does not discharge the conformance obligation between
substitutes and the real detail.

## Examples

**Invented positive case.** A delivery-route planner constructs a specific
map provider's client and reads its road-segment objects. A second provider is
to be offered in one region, and planner checks currently need network access.
State the planner's need as "travel time between two stops at a departure
time", owned beside the planner; each provider implements it, and a fixed-table
substitute serves checks. One conformance check covers both providers,
including an unreachable stop.

**Invented contrast.** A command-line converter's parsing policy calls one
file-reading helper in the same package; the helper has no other caller, and
nothing is planned to replace it. An inverted reader interface would add an
abstraction, a composing step and a conformance obligation, and hide no
changeable detail. Unlike the near miss's signature vocabulary, this tests the
quality condition: nothing varies. Leave the direct dependency.
