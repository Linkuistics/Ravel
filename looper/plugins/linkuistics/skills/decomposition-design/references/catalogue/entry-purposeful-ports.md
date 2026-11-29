---
id: purposeful-ports
substantive-revision: 1
title: Put external mechanisms behind purposeful ports (ports and adapters)
kind: re-conception
entanglements: [logic-effects]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [ports and adapters, hexagonal architecture]
conditional: [transition, checkability]
---

# Put external mechanisms behind purposeful ports

Adapted from row C51 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository). The cases
below are invented; they are neither executions nor results. Selection comes
first: read the route, its preconditions and the near miss before the
application. The [guide](guide.md) owns the vocabulary, questions and
counter-move rules this entry answers to.

## Selection

**Entanglement.** Application decisions are written against the details of an
external mechanism: a database's query dialect, a device's protocol, a user
interface's events or a remote service's error codes. Checking a rule needs the
mechanism or a mock that reproduces it, and changing the mechanism changes the
rules. Unlike a calculation that can become a value, the decision may still need
to perform its effects as it runs.

### Route: logic-effects

**Choose when:** Application decisions depend on an external mechanism's
protocol, data format or error vocabulary; the application's need can be
stated as purpose-specific interactions whose meaning does not depend on that
mechanism; and a real adapter can implement those interactions with the
consistency, ordering and failure semantics the application relies on. Check
[the preconditions](#conditions), especially that the port is not a renamed
mechanism interface.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim; the "purpose-specific" and ceremony conditions come from the source, and
the adapter-semantics condition is synthesis.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** a port keeps the effect inside the decision behind an
interface stated in application terms. It applies when the decision could
become a value executed separately, and equally when the decision must perform
its effect atomically through the port. Applicability therefore implies neither
answer to the `logic-effects` question.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates knowledge of the mechanism (its protocol, format
and error translation), currently held by the application units that call it,
from the application's decisions; that knowledge moves to adapters, and the
application keeps only the port's meaning. A responsibility currently under one
owner is separated, so the current-unit regroup alternative is owed. Where
several current units each speak the mechanism directly, inspect grouping that
knowledge under one of them. If the scoped design holds one application unit
and no separate mechanism code, record that structural fact.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `logic-effects`: checking an application rule needs a real database, device
  or UI driver, or a mock that reproduces the mechanism's protocol.
- `logic-effects`: replacing or upgrading a storage, device or remote mechanism
  forces changes to application rules.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The port's operations can be stated in application terms, not as renamed mechanism calls | Well-formedness | Write the operations and their meaning. If they map one-to-one onto mechanism calls, the port adds ceremony without isolation; regroup or leave as is |
| A real adapter can meet the port's consistency, ordering and failure semantics | Preservation | Trace a normal and a failing interaction through the real mechanism. If the port would promise what the mechanism cannot, such as an atomic multi-step change, narrow the port or keep the direct owner |
| Simulated adapters used in checks agree with the real adapter on the port contract | Preservation | A conformance check run against both. Without it, application checks establish only the simulated composition; conformance stays unknown, not satisfied |
| The port hides a mechanism decision that is likely to change or that obstructs checking | Quality | Name the change or check scenario and compare it before and after; an unsupported prediction makes this a probe candidate |
| The external contract and the mechanism choice have known owners, and the change is authorised | Authority | Retain the application's promised behaviour; a changed consistency or failure promise goes to its contract owner |

**Contraindications and alternatives.** If each port operation would mirror
one mechanism call, keep the direct dependency or regroup the mechanism
knowledge in one existing unit; there is no universally correct port count
(DM C51). If the decision can be expressed as values, [separate calculation from
effects](entry-separate-calculation-from-effects.md) may remove the effect from
the rule instead of hiding it. If only one input read blocks an extraction,
[lift it out](entry-lift-effects-before-extracting.md) instead. If the
mechanism's transaction or ordering semantics leak into every operation, a port
that hides them states a false contract; state them in the port, or leave the
design as is.

**Near miss.** A reporting module wraps its database library in a "repository"
whose operations are `run query(text, parameters)` and `run command(text)`. It
looks like a port, but its contract is written in the mechanism's own
vocabulary, so every rule still knows the schema and query dialect and a
mechanism change still reaches the rules. The distinguishing fact is that the
interface states mechanism terms, not application purpose. Name the purposes,
or regroup the query knowledge rather than calling the wrapper a port.

**Forces.** The port states application meaning and adapters translate, so
application rules can be checked with simulated adapters and the mechanism can
change behind the port. Adapters and simulations need conformance checks, and
ports that mirror operations add ceremony without isolation. (DM C51)

## Application

1. The designer lists the application's interactions with the mechanism and
   states each one's purpose, inputs, results and failures in application terms.
2. The designer groups those interactions into ports by purpose, not one port
   per mechanism call, and states each port's consistency, ordering and failure
   semantics.
3. Write a real adapter over the current mechanism and, where checks need one, a
   simulated adapter. Write one conformance check both must pass.
4. Move application calls from the mechanism to the port, one interaction at a
   time, comparing observable behaviour on each step.
5. Check the application rules against the simulated adapter and the real
   adapter against the conformance check; take the process's preservation and
   improvement verdicts on the same frame.

**Transition (conditional field).** For an existing system, introduce the port
with a real adapter over the current mechanism first. Application calls move to
the port one at a time; direct and port calls coexist until the last moves, and
each intermediate composition uses the same mechanism, so no data migrates. The
supported stopping state has every call through the port and no direct
mechanism dependency in the application units. The maintainer removes the
direct dependency only after a dependency check shows none remains. Changing
the mechanism itself is a separate step behind the port, with its own state and
consumer transition.

## Result

**Contracts.** Each port states application-level operations with their
results, failures and consistency and ordering semantics. The real adapter
implements that contract over the mechanism and translates its errors into the
port's. Simulated adapters implement the same contract for checks. Application
units depend on ports, not on the mechanism.

**Preserved obligations.** Preserve the application's observable behaviour,
including its consistency, ordering and failure semantics as seen by users and
other consumers. The port must not weaken a guarantee the mechanism supplied
and the application relied on.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Speak the mechanism's protocol and data format | Moved from application units to the real adapter | Adapter checks against the real mechanism |
| Translate mechanism errors into application failures | Moved to the real adapter; the port names the failures | Failure injection at the real mechanism; every mechanism error maps to a port failure |
| Make application decisions correctly | Unchanged in the application; checkable against the port | Rule checks with a simulated adapter |
| Keep simulated and real adapters in agreement | Introduced for the adapter owners | One conformance check run against both |
| Honour the port's consistency and ordering semantics | Introduced for the real adapter | Concurrent and failing-interaction scenarios at the real mechanism |

**Costs and failure modes.** Adapters and simulations are extra code that must
be kept in agreement. Ports that mirror operations add ceremony without
isolation. A simulated adapter that is more permissive than the real one lets
rule checks pass while the real composition fails. Semantics the mechanism
supplied implicitly, such as transactions, can be lost when the port does not
state them. (DM C51)

## Check and recovery

Check **preservation** by driving the application's external operations over
the real adapter on normal and failing paths, including the mechanism's
errors, before and after. These are proposed checks, not results.

Check **improvement** with one mechanism-change scenario and one rule change:
which units must change for each, and what a rule check now needs. Falsifiers
include a mechanism change that still reaches rules, ports whose operations
mirror mechanism calls, and a conformance check that the real adapter fails.

**Verification benefit (conditional field).** The local property is each
application rule's behaviour against the port contract, checked with a
simulated adapter at the port boundary. The real adapter's conformance to the
port and the mechanism's actual semantics remain composition assumptions,
discharged by the conformance check and real-mechanism scenarios. No
joint-extent counts or savings have been measured for this invented case.

**Inverse/recovery.** Inline the adapter into the application behind the same
external operations; the port was internal, so no consumer sees the change.
Recovery does not undo effects already made through a faulty adapter; those
follow the system's own correction policy.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Separate calculation from effects](entry-separate-calculation-from-effects.md) | The decision can be expressed as values and executed separately; this removes the effect from the rule rather than hiding it |
| `alternative-to` | [Lift side effects out before extracting](entry-lift-effects-before-extracting.md) | Only one input read blocks an extraction |
| `alternative-to` | Baseline: leave as is | The mechanism is stable and rule checks are already cheap with it |
| `alternative-to` regroup | Regroup the current units that speak the mechanism's protocol under one owner (unlinked) | Where several current units each know the mechanism's detail, give one existing unit that knowledge; compare its reach with a purpose-stated port |
| `inverse-of` | Inline the adapter into the application (named unlinked alternative) | The port adds ceremony without isolation; structural only |

## Evidence

**Origin.** Adapted from the combined research's C51 transformation. The routing
predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Translation can isolate the new application's model from a legacy or external model | Catalogue-evolution CE-26: Cartwright, Horn and Lewis, [Legacy Mimic](https://martinfowler.com/articles/patterns-legacy-displacement/legacy-mimic.html#HowItWorks), consuming variant / When to Use It, and Richardson's [Anti-corruption Layer](https://microservices.io/patterns/refactoring/anti-corruption-layer.html), Problem/Solution (fresh public primary reads; A). Consistency evidence for the adapter's existing translation responsibility only. Neither proves application-purpose operations, real/simulated conformance, consistency/ordering/failure preservation or this entry's change-or-checking quality condition. Temporary legacy integration and enduring external translation have distinct lifetimes; neither assigns write authority or permits local retirement. No alias, route or semantic field changes; `docs/catalogue-evidence/evolution-legacy-mimic-k522.md` holds both-variant comparisons, unsupported fields and locator mapping |
| Purpose-specific ports with adapters let the application be checked and the mechanism change independently | DM C51 reports Cockburn 2005 as a design proposal with an example (A). Both underlying surveys cite the same document, so the row is correlated, not corroborated. |
| Adapters and simulations need conformance checks; a port per operation adds ceremony without isolation; no port count is universally correct | DM C51's cost column and the second survey's discussion of isolation against too many adapters; source argument, no measurement |
| The move is catalogued for persistence as two steps: take storage out of the domain object into a repository, then split the repository into interface and implementation | Schwentner's Split Active Record into Aggregate and Repository, where an Active Record "does two things: (a) it represents a concept from the domain and (b) it manages the storage of that concept", and its stated follow-up, "Often, a follow-up step to this refactoring is to split the repository into interface and implementation." (full access). Via the catalogue-moves register, CM-31 (A; every example section is empty). Our reading: the port appears only with the follow-up, so neither name alone denotes this entry and neither is an alias |
| Direct and repository calls coexist while callers move | Schwentner's mechanics classify the methods as domain or data access, copy the data access into the repository, deprecate the originals ("Mark all data access methods in active record as @Deprecated or [Obsolete]or the like.", the source's spacing), re-point every call and remove them. Via the catalogue-moves register, CM-31 (A). Supports the Transition field |
| The move is catalogued for a legacy or unmodifiable component, with the interface stated in the new system's abstractions | Demeyer, Ducasse & Nierstrasz's Present the Right Interface, also known as Semantic Wrapper (OORP, Migration, L703–775; full access): "Implementing new components directly in terms of legacy components will bias the target towards the legacy architecture and design." (L720); "Identify the abstractions that you want to have in the new system, and wrap up the old software to emulate the new abstractions." (L731). Bachmann, Bass & Nord's Use a Wrapper (SEI §6.3.2; full access): "It is an interface for a module that transforms the data or control information for the module." Via the catalogue-moves register, CM-14 (A). Our reading: where the legacy component is a mechanism the application does not own, this is the entry's mechanism with the legacy software as the far side. Both are driven by migration or by the cost of changing the wrapped module, not by decisions written against an effect's protocol, so neither name is an alias and no `dependency-tangle` route is added |
| A port stated in the mechanism's terms adds nothing | OORP distinguishes the move from Adapter, which adapts an interface to one clients already expect, where this move introduces a new, more suitable one (L770, the register's paraphrase), and warns: "It can be hard to resist the temptation to simply wrap the procedural abstractions as utility classes." (L756). Via the catalogue-moves register, CM-14 (A). Supports the first precondition and the near miss |
| **Recorded, not adopted:** a wrapper cheaper to change than what it wraps | SEI: "The cost of changing the wrapper is assumed to be less than the cost of changing A. If it's not, the addition of a wrapper makes no sense." Via the catalogue-moves register, CM-14 (A). Our reading: this is SEI's criterion for its wrapper, not a condition of this entry, and it does not state the quality precondition. A port that makes rule checks possible without the real mechanism can repay itself through checking alone although its adapter costs more to change than the mechanism module, and a cheap wrapper shows neither a likely mechanism change nor an obstructed check. The quality precondition is unchanged |
| The port stands between the new and the old form during migration | OORP places the wrapper between target and legacy during migration (L347), and notes "The new interface may not be stable, so developers may be reluctant to use it." (L750). Via the catalogue-moves register, CM-14 (A). Supports the Transition field's port over the current mechanism, with the mechanism's replacement a separate step |
| **Recorded, not adopted:** extending or unifying a class that cannot change | Fowler's Introduce Foreign Method and Introduce Local Extension, for "A server class you are using needs an additional method, but you can't modify the class." (1st-ed. summaries), and Kerievsky's Unify Interfaces with Adapter and Extract Adapter (online summaries). Via the catalogue-moves register, CM-14 (A). Our reading: they add an operation or adapt to an interface callers already expect, stating no application purpose, so they support no claim here. Feathers's Skin and Wrap the API and its counterpart Responsibility-Based Extraction are named from the index only |
| Interaction mechanics held inside an application component are catalogued as an architectural smell, with a separate unit that holds them as the remedy | Garcia, Popescu, Edwards & Medvidovic's Connector Envy (QoSA 2009, §5.1; full access): "Components with Connector Envy encompass extensive interaction-related functionality that should be delegated to a connector." Via the catalogue-smells register, CS-30 (R, by the register's grading of the catalogue: two industrial systems and published cases). Our reading: where that functionality is the protocol or data format of a mechanism the component calls, the smell is consistent with the before-state of the Boundary effect, and the connector with the adapter's side, and no more. The record gives no refactoring and no interface stated in application terms, so it shows neither the route's purpose-specific clause nor the first precondition, and a connector that restates the mechanism is the near miss. The one example the record gives, a component of Grid Datafarm, is one the authors allow may have been built that way on purpose (the row on their exception, below). The harm the authors state, "If a test fails, either the application logic or the interaction mechanism could be the source of the error.", is consistent with the first signal and with the Verification benefit's local property, and no more: it says that a failure in the mixed component cannot be assigned to one of the two, not that a rule's check needs the mechanism or that a separated check was run. Nothing in the record tells this entry from `separate-calculation-from-effects`, since it does not say whether the decision becomes a value. It is cited in one of the two, the one the register names first |
| **Recorded, not adopted:** a list of interaction services, or a recognition rule, as what the signals look for | Garcia et al. name the services as "communication, coordination, conversion, and facilitation" (the record's Signal field). Via the catalogue-smells register, CS-30 (R), which proposes the list for the signals. The record gives the four words without definitions. By our reading, communication and conversion are the protocol and data format of the route's Choose-when; the other two cannot be mapped to a field of this entry from the record. The authors recognise the smell in a component that imports a communication library or whose interface converts data, and Mo, Garcia, Cai & Medvidovic's formal version sets a threshold that the architect chooses (both the register's paraphrase). The record says that neither is validated. Each would widen the signals on a list or a measure, with no case. The signals are unchanged |
| **Recorded, not adopted:** keeping the mechanics in the component for the sake of performance | Garcia et al.: "The Connector Envy smell may be acceptable when performance is of higher priority than maintainability. More specifically, explicitly separating the interaction mechanism from the application-specific code creates an extra level of indirection." They add that an application under tight resource constraints, with a simple interaction mechanism, may do better to keep the smell. Via the catalogue-smells register, CS-30 (R), which proposes a contraindication whose alternative is to keep the mechanism in place. This is the authors' exception, not a condition of this entry. It states a priority between two qualities, and the authors present every such smell as a trade-off for the architects to weigh (register §4.1). The record gives no case in which the exception was established: of their one example, the authors say only that its creators may have meant it. So it adds no field. This entry already leaves the direct dependency in place on design grounds of its own: a port would mirror the mechanism's calls; a port would promise what the mechanism cannot; the mechanism's transaction or ordering semantics leak into every operation and the port does not state them; the mechanism is stable and rule checks are already cheap; and a port would hide nothing that repays its interface and conformance obligation (the quality precondition and the contrast). The last is the nearest to the authors' test of net benefit, and the exception is consistent with it and no more. The costs this entry counts are extra code, a conformance check and ceremony. It states no run-time cost of an adapter, and nothing on a bound of time or resources. The contraindications and the costs are unchanged |
| Dependence on one vendor's product is catalogued as an anti-pattern, with a layer between the application and the product as the remedy | Brown, Malveau, McCormick & Mowbray's Vendor Lock-In (*AntiPatterns*, 1998; summary access, from the authors' archived site, which gives this entry at length): "A software project adopts a product technology and becomes completely dependent upon the vendor’s implementation." The remedy: "An Isolation Layer provides separation from other software packages and technology.", and "In contrast to most layers, this is a very thin layer that does not contain application objects." Via the catalogue-smells register, CS-31 (A). Our reading: the first sentence is consistent with the second signal, and no more, since it states the dependence and not that a change of product reaches application rules. The remedy is consistent with the adapter's side of this entry and with the division the Boundary effect states, and no more. It puts knowledge of the product in a separate unit that holds no application objects, which is also true of the near miss's wrapper. Neither sentence says in whose terms the layer's interface is stated, so they show neither the route's purpose-specific clause nor the first precondition, and the name gives no alias |
| **Recorded, not adopted:** leaving the dependence in place where one vendor's code is most of the application | *AntiPatterns*' Known Exceptions for Vendor Lock-In, which the register gives in full: "The Vendor-Lock-In AntiPattern is acceptable when a single vendor's code makes up the majority of code needed in an application." Via the catalogue-smells register, CS-31 (A), which proposes a contraindication whose alternative is to depend on the product directly. The sentence gives no case and names no alternative, and nothing in the record says how to tell when a product is the majority, so it is recorded as the authors' own. A share of the code is none of the grounds on which this entry leaves the direct dependency in place, which the row on Garcia et al.'s exception lists. The ART knowledge base's question for its smell Third party vendor dependency, "Is your system dependent on a third party product.", is not adopted as a signal: any use of a product answers yes, as the register says. The contraindications and the signals are unchanged |
| **Supporting no field:** only the sensors and the actuators connect a controller to the process it controls | *Our Pattern Language*'s Process Control (the page; full; A): "The only paths of information between the process and the controller are the sensors and the actuators. Information travels from the sensors to the controller (read only), and from the controller to the actuators (write only)." Via the catalogue-coordination register, CC-58, which reads the first sentence as removing any other coupling between controller and process; its heading's sensor and actuator interfaces are its own words. Read plainly, the sensors and actuators are devices, whose protocol is this entry's mechanism. The sentence names the paths that exist, and not in whose terms they are stated: a controller written against the devices' protocol is this entry's Entanglement, and one written against operations in its own terms is its Contracts. The sentence tells neither from the other, so it supports no field. It names no adapter, simulated adapter or conformance check, and gives no before-state. The register's heading also names [separating calculation from effects](entry-separate-calculation-from-effects.md), whose route asks for a calculation specified over explicit input values, with its result executed under a separately stated freshness and failure contract. Read-only sensing may give a control policy its inputs, but the record does not say that the policy's result is a value executed separately, and it says that the pattern makes no provision for hardware failures (the row below), so it states no failure contract for that execution. Nothing is cited there; the sentences are recorded here, where the record's Contributes-to line puts them |
| **Recorded, not adopted:** a direction for each port, observation or command, as part of its contract | The second sentence of the row above, which the catalogue-coordination register proposes as a port contract, an observation port and a command port. Via CC-58 (A). The Contracts give each port's operations results and failures, and Application step 1 states each interaction's results and failures. A path on which information travels only from the controller carries neither back, so as a clause for every port the rule would contradict the Contracts, and adding it would change a claim. As a clause for a controller's ports alone it rests on one pattern page with no case. Step 2 groups interactions into ports by purpose and states each port's consistency, ordering and failure semantics. Process Control groups the paths by direction, which step 2 does not name, so it is not cited for that step. The Contracts and the steps are unchanged |
| **Recorded:** the source's pattern makes no provision for hardware failures | *Our Pattern Language*: "the Process Control pattern itself makes no provision for hardware failures." Via the catalogue-coordination register, CC-58 (A). The register's §4.6 lists failure handling as a guarantee that the pattern drops, and its Contributes-to line offers the sentence as a reason to compose with a failure rule. This entry has no requirement field, and the guide asks for one on a branch that drops a published promise. The move as this entry states it drops no failure promise: the port names its failures (Application steps 1 and 2 and the Contracts), the real adapter translates the mechanism's errors into them (the second obligation row, checked by failure injection), the adapter-semantics precondition narrows a port that would promise what the mechanism cannot, and the preserved obligations keep the application's failure semantics. By our reading the sentence states a limit of the source's pattern that this entry does not inherit. No requirement branch is owed. No relation is added to [stating a failure rule for a remote call](entry-state-a-failure-rule-for-a-remote-call.md), whose route asks for a call that the caller waits on across an independent-failure boundary with no chosen bound; the record shows no call and no wait |
| Domain logic mixed with UI and infrastructure obstructs rule reasoning and checks | Evans's [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf), Layered Architecture, printed p. 10 (bounded primary reread; A), via catalogue-solutions CS-11. General-form consistency evidence for the existing Entanglement and checking signal only. Services, p. 14, names domain contracts but establishes no adapter semantics. Layering and location mediation are not this entry's complete purpose-stated port predicate; no new layer, service or broker contract is adopted |
| A messaging boundary can expose business interactions while keeping messaging details elsewhere | Hohpe/Woolf's [Messaging Gateway](https://www.enterpriseintegrationpatterns.com/patterns/messaging/MessagingGateway.html), public problem/solution and motivation, exposes a business operation with typed parameters; [Service Activator](https://www.enterpriseintegrationpatterns.com/patterns/messaging/MessagingAdapter.html) handles reception and invokes a service without exposing messaging to it (fresh public reads; A), via catalogue-solutions CS-12. Consistent with existing Application step 1 and mechanism separation only. Neither supplies the port's complete failure/ordering contract, adapter conformance, ownership or transition; invocation need not be pure. No alias or new contract is adopted |
| A foreign system's functionality can be presented in the local domain's terms at a translation boundary | Evans's [DDD Reference](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf), Anti-Corruption Layer, printed p. 34 (bounded saved-primary reread; A), and Microsoft's [Anti-Corruption Layer](https://learn.microsoft.com/en-us/azure/architecture/patterns/anti-corruption-layer), Solution (public open and saved-primary reread; A), via catalogue-solutions CS-21. General-form consistency with existing application-level operations and placement of protocol/format translation only. Neither establishes the whole purpose-specific port predicate, adapter consistency/order/failure or real/simulated conformance. Azure cites Evans's pattern; this is correlated design guidance, not independent efficacy. No alias, compatibility branch or new delivery is adopted |
| Storage or messaging format knowledge can sit outside domain units | Fowler's [Data Mapper](https://martinfowler.com/eaaCatalog/dataMapper.html), public motivation (fresh primary read; A), and EIP's [Messaging Mapper](https://www.enterpriseintegrationpatterns.com/patterns/messaging/MessagingMapper.html), public solution/discussion (saved-primary reread; A), via catalogue-solutions CS-22. Consistent in general form with the first Result obligation's placement of format knowledge only. Their third-party mapper can reference both representations while the domain knows no mapper; that is not admitted as a port call protocol or a new adapter delivery. Policy ownership, purpose-specific interactions, identity/update meaning, lossy conversion and conformance remain unsupported. No alias or route is added |
| The adapter-semantics precondition, near miss and routing answer | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

DM §6.3 records correlated absence of failure reports for hexagonal
architecture: neither survey looked hard, so the silence is not evidence that
the pattern does not fail.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.7, row C51, and §6.3, with the
underlying rows `docs/research/decomposition-moves-b.md` M10 and its isolation
discussion. Access here is survey-mediated, not a fresh primary-source read. No
primary text is quoted from that material, and no permission to reproduce
primary prose, code or figures is inferred from survey access.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-31 and
§1 (access and licences). Its access was full for Schwentner's two entries.
The quotations are the register's, which it checked against its saved source
texts; the catalogue carries no licence, so nothing here adapts its wording.
Schwentner states no preserved property; this entry's preservation claims are
its own. Lakos's Escalating Heavy-Weight Dependencies (CppCon 2016 slide 847,
summary access), which the register lists beside it, is not evidence here:
its loader, above the business logic, depends on the database directly with
no port, which is escalation, cited for CM-50. The follow-up interface split is
cited for CM-53.

The catalogue-moves merge of CM-14 used `docs/research/catalogue-moves-a.md`
CM-14 and §1. Its access was full for OORP's LaTeX sources and the SEI report,
and summary for Fowler, Kerievsky and Feathers. The quotations and line
locators are the register's, which it checked against its saved source texts.
OORP is CC BY-SA 3.0 and the SEI report and the books are summarise-only, so
each is briefly quoted and none is adapted. Baldwin & Clark's Porting, which
makes a module compatible with several systems through translator modules, is
not evidence here: its steps are secondary (Gamba & Fusari), and the entry
claims nothing about several hosts. OORP's Split Up God Class, which it names
as the competing move when the wrapped component itself must change often, is
recorded without a relation row, since the entry's text states no such
condition.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-30,
CS-31, §1 and §4.1. Its access was full for Garcia et al.'s QoSA paper and
for the ART data, and summary for *AntiPatterns*: the authors' archived site
gives Vendor Lock-In at length, and the book was not read. The quotations are
the register's, which it checked against its saved source texts. Each source
quoted is summarise-only, so each is briefly quoted and none is adapted. The
adaptable wording that register §1 lists for these two candidates, the
service-based repository's and Jerzyk & Madeyski's, is not used. Both records
say that no false-positive rate was measured. Connector Envy and Vendor
Lock-In name situations, not this entry's mechanism, so neither gives an
alias. The records' other sources, and the proposals not adopted, are listed
in the evidence register's dispositions for CS-30 and CS-31.

The catalogue-coordination merge used `docs/research/catalogue-coordination-a.md`
CC-58, with its §1, §4.1, §4.6, §5.3 and §8.2; its §5.1 and §5.2 name *Our
Pattern Language* and not this entry. Its access was full for *Our Pattern
Language*'s Process Control page. The quotations are the register's, which it
checked against its saved source texts. The site states no licence, only a
copyright footer, so it is summarise-only (register §1), and each sentence is
briefly quoted and none adapted. Process Control names a pattern for one kind of system, a
controller and the process it controls, not this entry's mechanism, so it
gives no alias. Register §8.2 hands *Our Pattern Language*'s structural
patterns, Process Control among them, to `catalogue-solutions` with their
invariants and pre- and postconditions; this merge used only the CC-58 record.

The catalogue-solutions CS-11/12 merge used
`docs/research/catalogue-solutions-a.md`, §1–2, the owned candidates and
every referring §4 row. Evans's selected printed pp. 10, 13–14 were reread
from the saved primary PDF/text; the two credited EIP public pages were read
directly through their book-continuation notices. DDD Reference is CC BY 4.0;
EIP licences only its identified core elements, not all surrounding prose.
New wording is summaries only, with no quotation, code or figure. Other
source referrals, whole-predicate comparisons, unsupported fields and
old/new locator mapping are in the repository's
`docs/catalogue-evidence/solutions-application-and-effects-k532.md`.
Existing evidence keeps its original access and correlation limits.

The catalogue-solutions CS-21/22 merge used the register's §1–2, both owned
records and every referring §4 row. Evans's printed pp. 34/38 and the EIP
public bodies were reread from saved primary files; the Azure and Fowler
pages were publicly opened, with the read extents limited to the Evidence
rows and external delivery record. DDD Reference is CC BY 4.0; EIP licences
only its identified core elements, not all surrounding prose; no adaptation
grant is inferred for the other pages. Summaries only, with no quotation,
code or figure. Source comparisons, unsupported fields, earlier correlated
dispositions and old/new source-locator mapping are in the repository's
`docs/catalogue-evidence/solutions-translation-and-interface-placement-k535.md`.
Existing evidence retains its original access and limits. No semantic
preservation, round-trip or new port delivery is credited.

**What each source preserves.** Cockburn's proposal and Schwentner's entries,
as the register and the survey give them, state no preserved property, and the
register records none for the wrapper sources (CM-14's invariant is empty).
This entry's preservation preconditions are its own (catalogue-moves register
§8.1). The catalogue-smells register's records for Connector Envy and Vendor
Lock-In state no preserved property. The catalogue-coordination register's
record for Process Control states none either: it records what the pattern
removes and drops.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. Source-reported uses of the pattern remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-logic-effects-k135`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `either` answer follows because a port applies
whether or not the decision can become a value; the query-wrapper near miss
tests an interface stated in mechanism terms, distinct from the contrast's
quality condition that nothing hidden is likely to change. The evidence
register holds the record.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial
change by `moves-invariants-and-effects-k198` merged the catalogue-moves
register's CM-31 as evidence, with no alias. No claim changed. An editorial
change by `dependency-shape-merges-k212` merged CM-14 as evidence, with no
alias and no added route, recorded the class-extending forms without adopting
them, and stated what each source preserves. No claim changed. An editorial
correction by `dependency-shape-merges-k216`, integrating the review
`dependency-shape-merges-k215`, recorded SEI's wrapper-cost condition as the
source's own criterion, not as support for the quality precondition, which it
does not state. No claim changed. An editorial change by
`smells-logic-effects-k317` merged the catalogue-smells register's CS-30 and
CS-31 as evidence, each consistent with a field and no more, with no alias,
signal, route or relation. Garcia et al.'s list of interaction services, their
recognition rule and their performance exception, *AntiPatterns*' Known
Exception and the ART question are recorded without being adopted. No claim
changed. An editorial change by `coordination-shared-rule-and-control-paths-k370`
recorded the catalogue-coordination register's CC-58, with no alias, signal,
contract clause, route or relation. Process Control's only paths support no
field, since the sentence does not say in whose terms the paths are stated.
Its direction for each path is
recorded as not adopted as a port contract, and its silence on hardware
failures as the source pattern's limit, which the entry's failure clauses do
not inherit. No claim changed.

Editorial CE-26 evidence by `evolution-legacy-mimic-k522` retains revision 1,
the existing admission and untested standing. It used CE-26, §5.2 and
MIO-S02 (§5.3), plus the fresh primary reads in the Evidence row. Summaries
only; no primary text, code or figure is reproduced or adaptation grant
inferred. The external record
`docs/catalogue-evidence/evolution-legacy-mimic-k522.md` maps source locators
and records the lifetime distinction without adopting a new port contract.

Editorial evidence by `solutions-application-and-effects-k532` merges CS-11
and CS-12's limited consistency contributions above. Substantive revision 1,
admission and untested exposure remain: no mechanism, selection, necessary
answer, preservation, check, alias, relation or application result changes.
The external delivery record maps the earlier and current source locators.

Editorial evidence by `solutions-translation-and-interface-placement-k535`
merges CS-21's local-domain translation and CS-22's format-knowledge placement
consistency only. Substantive revision 1, admission and untested exposure
remain: no selection, mechanism, necessary answer, preservation, check,
alias, relation or application result changes. The external delivery record
maps the earlier and current source locators.

**Agent premise.** The human-era premise is that writing adapters and
simulations is costly, so ports are added sparingly. An agent may make adapters
cheap to write; the second survey's reading is that the realism of the boundary
still matters, and whether cheap adapters invite ports per operation is a
hypothesis for the trials. Cheap writing does not discharge the conformance
obligation between simulated and real adapters.

## Examples

**Invented positive case.** A clinic scheduling application's booking rules
call a calendar server's API directly, so every rule check needs the server and
a change of calendar provider would reach the rules. Define purposeful
interactions, "find free slots for a clinician in a range" and "hold a slot",
and state that holding is atomic against a concurrent hold. A real adapter uses
the server's conditional create; an in-memory adapter serves rule checks; one
conformance check covers both, including the concurrent hold.

**Invented contrast.** A command-line tool reads one input file and writes one
output file; the file format is fixed and checks already use temporary files.
A storage port with real and simulated adapters would hide no decision likely to
change and would add an interface and a conformance obligation. Unlike the near
miss's mechanism-worded interface, this tests the quality condition: the port
hides nothing that repays it. Leave the design as is.
