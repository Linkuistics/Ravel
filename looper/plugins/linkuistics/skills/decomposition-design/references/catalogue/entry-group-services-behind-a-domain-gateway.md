---
id: group-services-behind-a-domain-gateway
substantive-revision: 4
title: Group services behind a domain boundary (one gateway per domain, constrained dependencies)
kind: inverse
entanglements: [over-split]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [domain-oriented services, domain gateway, gateway-fronted domain, regroup services into domains, rewrite behind a gateway]
conditional: [transition, requirement]
---

# Group services behind a domain boundary

Adapted from row C70 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK9.6, with row S11 of the existing-system survey (ES:
`docs/research/existing-system-recomposition-a.md` §5.2). The cases below are
invented; they are neither executions nor results. Selection comes first: read
the route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to.

Many services exist, and a consumer who wants one capability must know and
depend on several of them: a feature passes through a long chain of services
owned by many teams, and services that look independent still have to be
deployed together. The move groups the services that jointly serve one domain
capability behind one boundary, a gateway that states the capability as one
interface, and constrains who may depend on what across domains. The services
stay separate. Consumers use the domain's capability, and the internal
organisation of the domain can vary, including being rewritten behind the
gateway. It is an inverse of the fine split only in part: nothing is merged, and
a coarser boundary is added above the fine ones.

The evidence is one organisation's report of its own system, which both
underlying surveys read, so it is one source and not two. DM grades domain
grouping as correlated, one organisation's self-report, and names it among the
moves that rest on a single advocate-level source. The entry is admitted with
that weakness stated first, as the catalogue did for other single-source moves.

## Selection

**Entanglement.** An invented delivery platform has forty services: dispatch,
routing, driver location, driver payout, restaurant menus, order state and many
more. A new "scheduled delivery" feature needs changes in nine of them, owned
by five teams, and the consumer apps call eleven services directly to show one
order screen. Each service's own interface is reasonable. Together, a consumer
must know which services hold which part of "an order", and every rewrite of
one of them needs the apps to change.

### Route: over-split

**Choose when:** Several existing services jointly serve one domain
capability, and consumers or changes must know and reach several of them: a
change to the capability reaches many services, teams or callers, and callers
depend on service details. The grouped services share a domain concern, a
changeable decision or contract that consumers meet across them, so one gateway
can state the capability while the services behind it vary. Check [the
preconditions](#conditions), especially the shared-domain and hub conditions.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The move, its motive and its costs are DM C70 (Gluck 2020, via DM-A row
62 and DM-B row M12), and its use as a seam for rewrites is ES S11. Reading the
grouping condition as a shared changeable domain concern is synthesis, from the
row's failure column: an indiscriminate facade becomes a new hub.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `over-split` question asks whether the current units
share one changeable decision or invariant. The grouping applies when the
services of one domain do: the capability's rules and data are what consumers
experience across them, and the gateway states that shared contract once. Where
the services share no such concern, a gateway over them is the "indiscriminate
facade" that DM-B's failure column says becomes a new dependency hub, so the
move is not offered under `no`. Reading the shared concern as the question's
fact is our synthesis.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. What consumers meet of a domain, now spread over
each service's own interface and under each service's owner, is moved to a new
unit, the domain's gateway. A responsibility now under several owners is
separated from them, so the current-unit regroup counter-move is owed: merge
the domain's services under one owner, so that no gateway is needed.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `over-split`: one feature or change reaches many services and several teams,
  as in work that went "through around 50 services across 12 different teams"
  (Uber, via DM-A §4.4).
- `over-split`: services that appear independent all have to be deployed
  together, which Uber called "Networked monoliths" (via ES §7.4).
- `over-split`: a consumer depends on the details of several services to use
  one capability, and cannot say which of them it needs to know.
- `over-split`: a rewrite or migration of one part of a capability requires
  every consumer to change because nothing stable stands in front of it (Uber,
  via ES S11).

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The services to group are named, with the one capability they jointly serve, and consumers' use of it can be written as one interface | Well-formedness | List the services and state the capability as operations a consumer would call. If no single capability states what consumers want, the group is arbitrary; see the near miss |
| The grouped services share a changeable domain concern that consumers meet across them | Quality | Cite the changes or scenarios in which one change to the capability reached several of the services, and the rules or data they share. Co-occurrence of calls from one consumer is not a shared concern |
| The gateway can carry the capability's traffic within latency and availability bounds, and its owner can keep it thin | Quality | Estimate the load and the added hop. Name what the gateway does not own, so that business rules stay behind it. A gateway that accumulates logic or policy becomes the bottleneck or hub (DM C70's failure column, via DM-B) |
| The dependency rule can be enforced: consumers outside the domain reach it only through the gateway, and the share of consumers that have moved is measured | Quality | State how a direct call from outside is prevented or detected, and how adoption is counted. Preventing a call to a published direct endpoint retires it, which the authority precondition below and the [requirement change record](#requirement-change) govern; until then, detect and count. Partial adoption leaves the "networked monolith" outside the gateways (ES S11) |
| The organisation has enough services and teams to justify another layer | Quality | Count the services and the teams a typical change crosses. The survey records that Uber advises small organisations against the move (DM-A row 62), and gives no threshold |
| Behaviour through the gateway is the behaviour consumers had directly | Preservation | Compare responses, error outcomes and effects for the same requests through the gateway and directly, for each consumer that moves |
| The domain's owner is named, and the owners of the grouped services and of outside consumers accept | Authority | Name who owns the gateway's interface and the dependency rule. Where the services belong to different teams, the gateway is an ownership decision, not only a routing one |
| Retiring, blocking or hiding a published direct endpoint is authorised | Authority | A published endpoint is part of its service's contract whoever currently uses it, even when every known consumer is inside the change, has moved to the gateway or none is known, and even when the gateway meets every known consumer's need. Take the test from the service's own interface statement, for each element separately: does it offer the endpoint's call and address, the responses and effects it produces, and the access it gives, to parties outside the change? Where any of them is offered, the service's owner decides, even if the endpoint is called incidental, and the [requirement change record](#requirement-change) is completed first. Without the record and the decision, keep the endpoint as it is; running the gateway beside it drops nothing. An element never published needs only the finding that it was not, and that exempts only that element: retiring the whole endpoint also ends its other elements, which need their own publication read from the same statement. Removing the gateway in recovery is the same kind of retirement for its own published operations and addresses, once it has been offered to parties outside the change (see Inverse/recovery) |

**Contraindications and alternatives.** If the services share no domain
concern, do not group them: the gateway would need every service's rules and
become a hub through which every change passes. If the grouped services also
change and release together, those are tests of
[merging them](entry-merge-units-that-change-together.md), which removes the
need for a gateway only where that entry's whole predicate holds: at least one
of its two-sided tests met by a recorded observation or a stated scenario, the
reason the services were separated no longer holding, with no isolation,
trust, scaling or independent-ownership need keeping them apart, no other
consumer depending on them staying apart, and a merged unit that joins no
larger coupled cluster. Changing and releasing together do not show that
nothing needs the services' separate boundaries. If they are only always
deployed together, [consolidating their
deployment](entry-consolidate-deployment-keep-the-logical-boundary.md) does.
Uber's reported response to the networked monolith was a second layer of
structure and not consolidation, because "there is no turning back" (Gluck
2020, via ES §7.4), which is a reason for that organisation, not a rule. If
consumers depend on one service's internals and not on a capability spread over
several, [hide the changeable decision](entry-hide-a-changeable-decision.md)
behind that service's owner. If the cost is many fine calls to one service,
[coarsen the interface](entry-coarsen-a-chatty-interface.md). In a small
organisation, leave the services as they are.

**Near miss.** In the invented delivery platform, a designer proposes one
"commerce" gateway in front of the payment, fraud-check, receipt and tax
services, because the checkout screen calls all four. It looks like the
entanglement: a consumer must know four services. But the four change for
unrelated reasons, tax law, fraud rules, receipt layout, and each has other
consumers. The checkout screen's coincidence of calls is not a shared decision.
The distinguishing fact is the shared-domain condition: a gateway over the four
would have to know every one's rules and route every change, and would become
the hub that DM-B warns of. Give the checkout screen its own thin orchestration
of the four instead, or leave it.

**Forces.** Consumers meet one contract and each domain can be reorganised or
rewritten behind it. The price is what the sources name: a new layer and rules
about it, gateway growth, leakage of policy into the gateway, a bottleneck, and
partial adoption that leaves the fan-out where the gateway does not reach (DM
C70; ES S11). The move rests on one organisation's report, made after seven or
eight years of the design (DM-A §4.5), and that organisation's advice against
it for small ones.

## Application

1. Name the domain: the services, the capability they jointly serve, and the
   changes or scenarios that reached several of them. Leave out any service
   with no shared concern.
2. Write the gateway's interface as the capability, not as the union of the
   services' interfaces, and state what the gateway does not own. Business rules
   stay in the services.
3. State the dependency rule and how it is enforced: outside consumers use the
   gateway, and calls inside the domain follow the domain's own layer rules.
   Count the share of consumers that have moved. Enforcement by blocking a
   published direct endpoint is the retirement of step 7, not a way of
   counting; until step 7 is met, detect and count.
4. Move consumers one at a time, comparing each one's results through the
   gateway with its results by direct calls.
5. When a domain is to be rewritten, do it behind the gateway: the gateway is
   the seam that keeps the rewrite local. The source reports that two large
   platform rewrites happened this way, and that without a gateway their
   migration would have been "extremely high" in cost (Gluck 2020, via ES §3.2).
6. Record the observation that would show the gateway has become a hub: the
   share of changes to the domain that also need a gateway change, and the
   gateway's latency and availability against its bound.
7. A direct endpoint is retired, blocked or hidden only when none of its call
   and address, its responses and effects, or the access it gives was ever
   published, each read from the service's interface statement, on that
   finding. Where any of them is published, the endpoint stays, as it is, until
   the requirement change record and its owner's decision authorise the
   retirement, even when every known consumer has moved or none is known.

**Transition (conditional field).** Outside consumers call the services
directly, or are offered the direct endpoints, known or not. Where an endpoint's
call, its responses and effects, or the access it gives is published, complete
the requirement change record before retiring, blocking or hiding it. Keep each
direct endpoint unchanged and run the gateway beside it. Measure the share of
consumers that use the gateway. The source reports roughly half its domains
implemented at the time of writing, so a partial state is the reported stopping
state, and it leaves the networked monolith outside the gateways. The supported
stopping states are direct endpoints only, the gateway beside direct endpoints,
and the gateway as the only entry once the endpoints' owners have decided and
the end condition holds. A direct endpoint kept beside the gateway is the bypass
the dependency rule exists to close, so the owner needs a retirement condition.
The end condition says when the owner may retire it, never whether a record is
owed: the retirement drops a published endpoint whoever has moved. It is
observable, such as no call of the endpoint over a stated window with every
inventoried consumer moved, and it never stands in for the owner's recorded
decision.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory on the restricting
branch: the gateway is to become the only entry, and a service's published
direct endpoint is to be retired, blocked or hidden from outside consumers. It
is also mandatory where recovery would remove a gateway whose capability
interface has been offered to parties outside the change, for each of that
interface's operations and addresses, tested separately from the gateway's own
statement. An endpoint's call and address, the responses and effects it produces, and the
access it gives are each published outcomes when the service's contract offers
them to parties outside the change. It is mandatory even when every known
consumer is inside the change, has moved to the gateway or none is known, since
the promise was published whoever currently uses it. Where an element was never
published, record that finding instead for that element; the endpoint's other
elements need the same finding before the endpoint itself is retired, and are
otherwise recorded as dropped. Where direct endpoints stay beside the gateway,
nothing is owed for them, and only while they are offered: the gateway's
capability interface is a different contract and is not that retention, and
in the same way the direct endpoints that remain are not the gateway's
retention. Keep the
record with the campaign's requirement record, apart from the decomposition
work, so that dropping direct access does not pass for a simplification.

- **Current promise:** each service's published direct interface, as stated, with
  its call and address, its responses and effects and the access it gives, and
  any observed behaviour outside consumers rely on beyond the statement, such as
  a response that only one service produced.
- **Proposed revision:** the gateway's capability interface as the only entry
  for outside consumers, with each retired direct endpoint, and each of its
  published elements, named as dropped, and the stage at which it is dropped.
- **Classification:** whether the direct interface is a required user outcome,
  an external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), and the evidence. A still-published direct endpoint needs
  its contract owner's decision even if labelled an incidental choice. Only an
  evidenced never-published incidental choice, or an authorised revision, lets
  this branch proceed. An endpoint outcome the service was owed to give but
  never published still needs its accounting and its owner's approval for a
  drop.
- **Affected consumers:** each inventoried outside consumer of a retired endpoint,
  what it uses, and whether the gateway's interface meets that need, and any
  whose use the inventory cannot see; or the finding that none is known, which
  does not retract the promise.
- **Authorising owner:** the party who owns each retired interface, and the
  recorded decision. The branch stays a proposal until that decision exists.
- **Alternatives that keep the promise:** keep the direct endpoints beside the
  gateway and measure adoption; or leave the design as it is. Register these as
  alternatives before the revision is chosen.

## Result

**Contracts.** The domain's owner holds the gateway's interface and the
dependency rule. The services keep their own interfaces for callers inside the
domain. Consumers outside it use the gateway, and the services behind it may be
reorganised or rewritten without a consumer change. A published direct endpoint
stays, with its call, responses and access, until the requirement record names
what is dropped, who authorised it and the retirement condition, whoever has
moved.

**Preserved obligations.** Preserve every consumer's observable behaviour and
each service's contract for its callers inside the domain, and, for every
published direct endpoint that stays offered, its call, responses and access.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Provide the capability's operations to consumers | Retained, now through the gateway | The same requests through the gateway and directly |
| Keep each service's contract for callers inside the domain | Retained unchanged | The intra-domain calls before and after |
| Outside consumers' direct access to a service: each published endpoint's call and address, its responses and effects, and the access it gives | Retained beside the gateway while the endpoint is offered. On the restricting branch, retiring, blocking or hiding a published endpoint drops each element that was published, whoever has moved or none is known, on the owner's recorded authorisation, with no preservation credit; the gateway's capability operations are a different contract and do not stand in for them. An element never published is removed only on the finding that it was not | The service's own interface statement for each element; the requirement record and the owner's decision. The inventory of direct callers supplies the affected consumers and never decides publication |
| Offer the gateway's capability interface once it has been offered outside the change | Retained while the gateway stays. Removing it in recovery drops each of its published operations and addresses, whoever has moved back to the direct endpoints or none is known, on the gateway owner's recorded authorisation, with no preservation credit, even though every direct endpoint remains and can assemble the same effect. Never published: removed on that finding | The gateway's own interface statement; the requirement record and the owner's decision. The consumer inventory supplies the affected consumers and never decides publication |
| Keep the domain's rules with their owners | Retained in the services; the gateway states and does not own them | No rule from the recorded list is implemented in the gateway |
| Latency and availability of the capability's calls | Introduced for the gateway: one more hop, and a new availability dependency | The measured added latency and the gateway's availability against its bound |

**Costs and failure modes.** A new layer and rules about it. Gateway growth,
policy leakage and a bottleneck (DM C70's failure column); a facade over
services that share nothing becomes a new hub. Partial adoption keeps the
networked monolith outside the gateways. A domain drawn around the wrong
capability makes consumers cross gateways as they crossed services. The gateway
is one more thing to keep available. The direct evidence is one organisation's
report of its own system.

## Check and recovery

Check **preservation** by sending the same requests for each moved consumer
through the gateway and directly and comparing responses, error outcomes and
effects. These are proposed checks, not results.

Check **improvement** with the next real or stated change scenarios that
crossed several services: does each now stop at the gateway's interface and the
domain's own teams? Falsifiers include a change to the domain that also needs a
gateway change, a consumer that still needs a service's details, adoption that
stalls with the fan-out in place, a gateway whose latency or availability
misses its bound, and a published direct endpoint retired, blocked or hidden
with an empty requirement record because the inventory showed no outside
consumer, or because only one of its elements was found unpublished, and a gateway
offered to outside consumers removed in recovery with an empty record because
the direct endpoints still exist. A domain in which the feature still needs the same nine teams
has not gained.

**Inverse/recovery.** Route consumers back to the direct endpoints, and remove
the gateway only where its capability interface was never offered to parties
outside the change. Once it has been offered, its operations and addresses are
published, and removing it drops them whoever has moved back, on the requirement
record and the gateway owner's decision; until then keep it beside the direct
endpoints, since the direct endpoints reach the same effect but are a different
contract. Moving consumers back is safe while the direct endpoints exist; once
they are retired, forward repair replaces reversal, and the requirement record
that the retirement owed names who must re-publish each endpoint.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | [Merge units that change together](entry-merge-units-that-change-together.md) | The domain's services change and release together and their logical boundaries hide little, which nominate the merge for comparison; where that entry's whole predicate holds for them, putting them under one owner leaves no gateway to build, and those facts do not settle its reason, consumer or cluster conditions |
| `alternative-to` | [Consolidate deployment, keep the logical boundary](entry-consolidate-deployment-keep-the-logical-boundary.md) | The domain's services are always released together and no isolation, trust or scaling record needs them apart |
| `alternative-to` | [Hide a changeable decision](entry-hide-a-changeable-decision.md) | Consumers depend on the internals of one service, not on a capability spread over several |
| `alternative-to` | [Coarsen a chatty interface](entry-coarsen-a-chatty-interface.md) | The cost is many fine calls to one service |
| `alternative-to` | Baseline: leave as is | The organisation is small, the services share no domain concern, or the fan-out is not a recorded cost |

## Evidence

**Origin.** Adapted from the combined research's C70 transformation and the
existing-system survey's S11 row. The routing predicate, the shared-domain and
enforcement conditions, preconditions, near miss, cases and field structure are
our synthesis. They are not quotations or claims that the cited authors
endorsed this entry. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| About 2,200 services were regrouped into about 70 domains behind gateways with constrained dependencies, roughly half implemented at the time of writing | DM C70, ES §3.2 and DM-B row M12 report Gluck 2020 (R, the organisation on its own system). Both underlying surveys read it, so it is one source (DM §6.1: correlated) |
| The motive: work went "through around 50 services across 12 different teams", and "Networked monoliths … where services that appear to be independent all have to be deployed together" | DM-A §4.4 and ES §7.4 report Gluck 2020 (R) |
| The response was a second layer of structure, not consolidation, because "there is no turning back" | ES §7.4 reports Gluck 2020 (R). The reason is one organisation's |
| Feature integration went "from three days to three hours" | DM-A §4.5 reports Uber's outcome in a table (R). The comparison and its conditions are not stated in the survey |
| "Two of Uber's largest platform rewrites in the last year happened behind gateways", and without a gateway "the cost of migration in these cases would have been extremely high" | ES §3.2 reports Gluck 2020 (R); ES S11 records partial adoption and the networked monolith outside gateways |
| Costs: a new layer, gateway growth, policy leakage, a bottleneck, and an indiscriminate facade becoming a new hub; semantic fan-out may persist | DM-B row M12's failure column and DM C70 (B's deduction and a field report; not a measured outcome). DM-A row 62 records a new layer and Uber's advice to small organisations against the move, without quoting it |
| Domain grouping rests on one organisation's self-report | DM §6.1 grades it correlated and lists it among the single-source, advocate-level moves. No independent source supports it, and the survey makes no claim about frequency |
| A consumer must know which services hold which part of a capability, depends on the details of several services, and has nothing stable in front of them (the Entanglement, one clause of each of the third and fourth signals, the route's clause for consumers that must know and reach several services, and the Transition's before-state); a small organisation's services are left as they are (the fifth precondition, the contraindication for a small organisation, the baseline relation, and the advice that the Forces and the evidence row on costs report): how the microservice smell catalogues describe an application that has no gateway, and where their interviewees met the cost. **Recorded, not adopted:** awareness of an application's division as a signal, a number of services as a threshold, and detection rules that no signal states | **The descriptions.** By the catalogue-smells register's record for CS-45, Tighilt et al. have consumer applications that have to know the division of an application into its services (their catalogue's §4.3.3; an author's copy, full access); the record quotes a fragment and supplies its subject. Neri et al. say that, where there is no gateway, an application's clients are left with no other way than to call its services themselves (their review's §4.2; the preprint, full access). The register grades Tighilt et al. M, a catalogue from 27 papers and 67 open-source systems with no count for any entry, and Neri et al. A, a review of 41 studies of whose entries none was observed in a system. The first is consistent with the Entanglement, with the route's clause for consumers that must know and reach several services, and with the first clause of the third signal, and no more: it names no capability, and it does not say that the services share a domain concern. The second is consistent with the Entanglement's apps that call services directly, with the Transition's before-state and with the second clause of the fourth signal, and no more: it names no rewrite and no capability. **The proposed signal.** The register proposes the first description as a signal. None is added: a signal for a whole application would be wider than the route, and the description comes with no case. **A number of services.** Taibi, Lenarduzzi & Pahl report that their interviewees could work with systems of 50 connected services, and met communication and maintenance problems where there were more (the author version's Table 1.3, full access; M: 27 interviews, in which 4 interviewees reported this anti-pattern, with a median perceived harm of 5 of 10, by the register's report). The remark is consistent with the fields that leave a small organisation's services as they are, and no more. It is what interviewees reported, and it counts the services of a system, where the fifth precondition's cell counts the services and the teams that a typical change crosses. No threshold is adopted. It is also another quantity than the 50 services of the first signal, which one piece of work passed through. The count of interviewees is no finding about a signal of this entry, since no signal carries the anti-pattern's name. **Rules that no signal states.** A detector from Neri et al.'s group flags any node that can be reached from outside and is not a message router (its code; the register found no validation of it). Taibi et al.'s detection text, by the register, is any direct communication between services. Walker, Das & Cerny warn above fifty modules, say that code analysis by itself cannot always establish that a gateway is missing, and, by the register, had a detector that missed a gateway in one benchmark (the register's secondary source for the 2018 names). None is a signal of this entry, and none is adopted. The fourth precondition's cell asks how a direct call from outside the domain is prevented or detected; the detector's outside is outside the application, so its rule is not that detection. No precision is cited for a signal. By the register, no study was found that asks owners whether detected instances of any microservice smell were intended, and none that measures an effect. The quotations are in the evidence register's disposition for CS-45 |
| The grouped services jointly serve one capability and share a domain concern (the route, the first and second preconditions with their cells, the routing rationale, the contraindication for services that share no concern, and the near miss); callers inside a domain keep the services' interfaces, and the dependency rule is for consumers outside it (the Contracts, the fourth precondition and the contrast): the smell catalogues' remedy, one entry point for every client of an application, and what the register's record does and does not say of it. **Recorded, not adopted:** an edge gateway as a variant of this entry's gateway | **The remedy.** By the catalogue-smells register's record for CS-45, the microservice catalogues' remedy for clients that call services directly is a gateway. Neri et al. describe a gateway as the one way in for every client, and report agreement among the studies that discuss the smell; the register lists their share of mentions as a literature weight, evidence of attention and not of use (A). **What their gateway is.** The record gives its position and not its interface. That it serves all of an application's capabilities at once is the register's inference, and the record does not say whether it states a contract of its own or offers each service's operations at one place. The one typing in the record is a detector's rule, which by our reading has the gateway as a message router. **The variant.** The register asks whether such a gateway is a variant of this entry's. None is adopted. One gateway for several domains' capabilities would change the first precondition, and one over services that share no concern would remove the condition that the near miss tests; either is a material change, and the record gives no case for it and no precondition for an edge gateway. The evidence register's disposition for CS-45 works the cases field by field, and each verdict there is a reading. **Whether the remedy and this entry conflict.** It is not shown. The record gives the remedy with no condition and, for Neri et al., with no cost, where this entry has conditions. Whether the remedy prescribes what this entry does not offer turns on what the gateway states and over which services, which the record does not say. **Services among themselves.** Taibi, Lenarduzzi & Pahl's sense of the smell is services that communicate with one another directly (M for the interviews; the description is the authors'). Read of services in different domains, it is consistent with the before-state of the fourth precondition and of the contrast, and no more. By the register their detection text is any such communication, so a detector on that text would report the calls inside a domain that the Contracts keep. **Where the remedy is left.** The register hands the API gateway to the cluster that mines solution patterns, and the message router to the cluster that mines coordination. The quotations, and the other entries that were read, are in the evidence register's disposition for CS-45 |
| The gateway's added hop (the third precondition, Application step 6, the last row of the obligations table, the improvement check and the Agent premise); the leakage of policy into the gateway (the third precondition's cell, the Forces, the Costs, the fourth row of the obligations table and the improvement check); and the hub that a gateway can become: what the smell catalogues say that an API gateway costs, with the fields of this entry that leave services or calls as they are, that decline the gateway for another move, and that count a cost of it. **Recorded, not adopted:** what may be centralised in a gateway, the hop as a force, and a prototype as an exception | **The hop.** Tighilt et al. say that an API gateway can lengthen the services' response times, since requests then make further network operations (§4.3.3, their trade-offs; full access; M for the catalogue, with no count for any entry). Via the catalogue-smells register, CS-45. It is consistent with the fields named above for the hop, and no more: the sentence is hedged, reports no measurement, and is of an API gateway, which the register's record takes as a gateway at the edge. The register expected a contraindication with its alternative from these trade-offs; its record has a cost and no alternative, and the entry already has the cost with its bound. The register also proposes the cost as a force. The Forces name a bottleneck and no latency, and none is added. **What gathers at a central point.** By the register's record, Ponce et al. make a smell of authorisation that is handled only at one central point, typically the edge, with no finer control at the level of the services, and say that such a point tends to become a bottleneck (their review of security smells; compact access; A; CS-45 and CS-60). Their quoted words have a central point and no gateway; that the point is the gateway is the register's wording. Neri et al. say, of the authentication of end users and of throttling, that these can be done once, in the gateway, for a whole application, and need not be built into each service (A). Two surnames are on both papers, by the register's reference list, and the register sets the two beside each other as opposite remedies; one sentence is of authorisation and the other of two other functions. This entry does not define policy, and names none of the three functions. On the reading that a rule for who may do what in a domain is one of the domain's rules, Ponce et al.'s sentence is consistent with the leakage that the fields named above state, and no more, and Neri et al.'s commends what the third precondition's cell warns of. On the reading that the three are cross-cutting functions and no rule of a domain, no field of this entry speaks of either sentence. A sentence of *The Hard Parts* that two other entries of this catalogue quote, on another question, lists authentication and authorisation among cross-cutting infrastructure functions, which is the second reading. So Ponce et al.'s sentence is credited on the first reading alone, and Neri et al.'s is recorded as its authors' own. Their driver is security, which the register records as unmapped. Nothing is added: by the register, no source says what may be centralised in a gateway. **The hub.** The register's record points to two other candidates for the hub that a gateway becomes, and quotes no source for it; this entry has that cost from its own source. **A prototype.** A term paper that Brown et al. host reports, of the kind of thing that their Known Exceptions hold, that a stovepiped system may be undesirable in production and acceptable in a prototype or in research and development. It is secondary, the register asks that it be checked against the book, and its record does not say which of two anti-patterns it is of. It is not adopted. No field of this entry reads whether a system is a prototype; by our reading the nearest is the baseline relation, where the fan-out is not a recorded cost. **The fields**, from the entry as it stood before this merge, in its order. *That leave services, or calls, as they are, or return to that:* the routing rationale, which does not offer the move over services that share no concern; the cells of the first and second preconditions; the fifth precondition with its cell; the contraindications for services that share no concern and for a small organisation; the near miss, in its last alternative; the last sentence of the Forces, for the source's advice to small organisations; Application step 1, for a service with no shared concern, and step 3, for calls inside a domain; the Transition, for direct endpoints kept and for its first stopping state; the requirement record's alternatives; the Contracts, the Preserved-obligations sentence and the second row of the obligations table, for callers inside a domain, with the retained half of the third row; the Inverse/recovery; the baseline relation; and the evidence row on costs, for the same advice. *That decline the gateway for another move or design:* the Boundary effect's regroup; the contraindications that name the merge, the consolidation, the hiding of a decision and the coarsening; the near miss, in its first alternative; and the four relations that link those entries. *That count a cost of the gateway:* the route's pointer to the hub condition; the Predicate-origin paragraph and the routing rationale, for the hub; the cells of the third and fourth preconditions; the contraindication for services that share no concern, and the near miss, for the hub; the Forces; Application step 6; the Transition, for a partial state and a bypass; the requirement record and the dropped half of the third row of the obligations table, for what the restricting branch drops; the last row of that table; the Costs and failure modes; the improvement check's falsifiers; the evidence rows on rewrites, for partial adoption, and on costs; the Agent premise; and the contrast. *On none:* the lead paragraphs; the Entanglement; the route's own clauses; the Boundary effect's statement; the signals; the preservation and authority preconditions; the sentence on why the source did not consolidate; Application steps 2, 4 and 5; the first and fourth rows of the obligations table, of which the fourth is the guard against the leakage; the preservation check; the other evidence rows and the statements that the evidence is one organisation's report; the provenance, lifecycle, admission and revision records; and the positive case. The quotations are in the evidence register's disposition for CS-45 |
| The shared-domain condition, the enforcement condition, the commerce near miss, the `yes` routing answer and the requirement branch | New synthesis from the source's failure statements and the requirement-field pattern settled by `seed-contract-weakening-k142`. The branch is keyed on publication of the direct endpoint's call, responses and access, whoever currently uses it, not on whether any outside consumer is known to use it (`publication-scoping-access-and-calls-k550`), and recovery that removes an offered gateway is tested the same way (`publication-scoping-access-and-calls-k566`) |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The mechanism's support is one report (R) by the organisation that made the
change. Nothing in the sources compares the move with a control, measures its
cost beyond the reported outcome, or reports it from a second organisation.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md` §8.9 row C70, §6.1's agreed-claims table
and §9's case table; the underlying surveys
`docs/research/decomposition-moves-a.md` §2.3 (the regrouping list), §4.4
(features that span services), §4.5 (long-term experience) and row 62 of its
move table, and `docs/research/decomposition-moves-b.md` row M12 and its Uber
paragraph; and ES §3.2, §5.2 row S11 and §7.4. Access is survey-mediated, not a
fresh primary-source read. No primary text is quoted beyond short phrases the
surveys quote.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-45,
with sentences of the records for CS-50, CS-60 and CS-82, and the register's
§1, §4.5, §4.6, §4.9, §5.1, §5.2, §6, §7, §8.1, §8.2 and §9. By the record's
Sources line, with register §1 and §9 for the copies read, its access was full
for Table 1.3 of Taibi, Lenarduzzi & Pahl's author version, for §4.2 of Neri
et al.'s preprint and for §4.3.3 of Tighilt et al.'s paper in an author's
copy; compact for Ponce et al.'s preprint; the code of the detector; and a web
table and slides, in summary, for Brown et al. Walker, Das & Cerny's article
is the register's secondary source for the 2018 names, and the term paper is
secondary. Nothing is quoted in the rows that this merge
added: each source is paraphrased, and the quotations are in the evidence
register's disposition for CS-45, where the mining register checked them
against its saved source texts. A figure given without a source's sentence is
the register's report. Register §1 lists Taibi et al.'s author-version text
and the rules in the detector's code as adaptable for this candidate (CC BY-SA
4.0 and MIT); nothing adapts any source's wording. No API Gateway, Stovepipe
System and the record's other names name a situation, and API gateway names a
remedy that is not shown to be this entry's mechanism, so none gives an alias.
The record's Kinds line gives `over-split`, this entry's route, and
`caller-obligation`; no route is added. The record states no preserved
property. Its other sources, and what was not adopted, are listed in its
disposition for CS-45.

**Lifecycle/trial rationale.** Active after seed admission; untested because no
actual application of this entry has been recorded. Known uses of this exact
entry: none. The reported reorganisation remains source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-boundary-consolidation-k167`. Admitter: the same session, acting under
the repository owner's scope grant for the seed catalogue
(`strategy-catalogue-k29`). Independence: **self-admitted**: author and
admitter are one session, so admission supplies no independent support.
Rationale: the full entry was read against the entry form; the `yes` answer
follows because the grouping needs services that share a domain concern and the
source's failure case is a facade over services that do not; the commerce near
miss tests the shared-domain condition (quality), distinct from the contrast's
enforcement condition (quality). The evidence register holds the record.
Revision 4's author and admitter is the maintenance session
`merge-hides-nothing-k577`, a child of `merge-inverse-whole-predicate-k242`,
under the commission for the catalogue's maintenance leaves
(`catalogue-breadth-k20`), with no review leaf; it remains self-admitted.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest.
An editorial change by `smells-partition-knowledge-k332` merged the
catalogue-smells register's CS-45 as evidence, with no alias, signal,
threshold, precondition, contraindication, near miss, cost, force, route or
relation. What two microservice catalogues say of consumers and clients where
there is no gateway is consistent with the Entanglement, with one clause of
each of the third and fourth signals, with the route's clause for consumers
that must know several services and with the Transition's before-state, and
no more. An edge gateway, one entry point for every client of an application,
is recorded as not adopted as a variant of this entry's gateway: the register's
record gives its position and not its interface, and no case or precondition
for it. Whether the catalogues' remedy conflicts with this entry's conditions
is recorded as not shown. What one catalogue says of a gateway's added hop is
consistent with the fields that name the hop, and no more; what a review says
of authorisation handled only at a central point is consistent with the
leakage of policy on one stated reading, and no more. Awareness of an
application's division as a signal, a number of services as a threshold,
detection rules that no signal states, what may be centralised in a gateway,
the hop as a force and a prototype as an exception are recorded as not
adopted. The row on costs lists the fields that leave services or calls as
they are, that decline the gateway for another move and that count a cost,
and names what is on none. No claim changed.

Substantive revision 2, by `publication-scoping-access-and-calls-k550`, is
material. It keys the `requirement` field on publication of a direct endpoint's
call and address, its responses and effects, and the access it gives, not on
whether an outside consumer uses it: the record is owed even when every known
consumer has moved to the gateway or none is known, and only an element never
published, or an endpoint that stays offered, exempts itself. The
incidental-label sentence is replaced by the contract owner's decision for any
still-published endpoint. A new Authority precondition, a new Application step
7, the Transition and its end condition, the requirement paragraph's affected
consumers, the Contracts and Preserved obligations text, the direct-access
obligation row, the falsifiers, the recovery sentence, the positive case and the
claim row on the requirement branch state the same test, and the fourth
precondition's cell and Application step 3 keep enforcement from retiring a
published endpoint without it. Routes, aliases, relations, questions, sources
and quotations are unchanged. Revision 1 had no recorded application, so no
exposure is carried.

Substantive revision 4, by `merge-hides-nothing-k577` under
`merge-inverse-whole-predicate-k242` (classification record
`docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material.
The contraindication said that where the grouped services also change and
release together and nothing needs their separate boundaries, merging them
removes the need for a gateway, and the typed regroup row said to merge them
under one owner so that no gateway is needed. The contraindication now takes
changing and releasing together as tests of merging, lists that entry's whole
predicate and says that they do not show that nothing needs the separate
boundaries; the row names the facts that nominate the merge for comparison and
hands the choice to that predicate. The Boundary effect's owed regroup, the
other contraindications, routes, preconditions, near miss and other relations
were read and left, and no quotation was added. Revision 3 had no recorded
application, so no exposure is carried.

Substantive revision 3, by `publication-scoping-access-and-calls-k566`
(integrating review `publication-scoping-access-and-calls-review-k565`), is
material. Revision 2 let recovery remove the gateway whenever the direct
endpoints existed, but a gateway that has been offered to parties outside the
change publishes its own capability operations and addresses, which the direct
endpoints do not retain. Recovery now removes it only where it was never
offered; once offered, its removal is a drop of each element on the gateway
owner's decision and the requirement record, whoever has moved back. The
Authority precondition, the requirement paragraph, a new obligation row, the
falsifiers, the Inverse/recovery paragraph and the evidence claim row state the
same test. Routes, aliases, relations, questions and sources are unchanged and
no quotation was added. Revision 2 had no recorded application, so no exposure
is carried.

**Agent premise.** The human-era premise is that domains follow team ownership,
and DM-B notes that human ownership and discoverability are prominent in the
report, so that treating a domain as an agent's unit of context is an untested
adaptation. ES S11's agent-era note is a hypothesis: the gateway is the unit
boundary that makes agent-driven rewrites local (ES §8.3). DM-B adds that
generated routing may lower some effort while semantic fan-out persists. The
gateway's added hop and its availability cost are machine costs, unchanged by
who writes the code. Each of these is a hypothesis for the trials.

## Examples

**Invented positive case.** In the delivery platform above, nine of the
forty services hold parts of "an order": order state, order items, pricing
snapshot, promised time, substitutions and so on. Their teams change them
together for every order feature and the apps call eleven of them. They are
grouped as an order domain. Its gateway offers place, amend, cancel and show
order, keeps no order rule of its own, and is the only route the apps use.
The order-state service is then rewritten behind it with no app change, and
the count of apps still calling a service directly is reported each week
until it reaches zero. The platform's interface statements list the eleven
direct endpoints as internal to the platform, with no promise to any party
outside the domain's teams, so none of their calls, responses or access was
published, and they are retired on that finding with no requirement record, once
the count is zero. Had a statement offered them to the apps' release train or
to partner integrators, the record and the owner's decision would be owed
before any was retired, even if the apps were their only known callers.

**Invented contrast.** A gateway is placed in front of a well-grouped set of
services, but sixty other services call them directly and nothing stops or
counts that. Six months later a fifth of the callers use the gateway and the
domain's rewrite still breaks the rest. Unlike the near miss, the services do
share a domain concern. The enforcement condition fails instead: with no rule
and no count, the gateway is a second way in, not the boundary. Add the rule
and the count before the gateway is claimed as the domain's interface.
