---
id: intercept-at-the-edge
substantive-revision: 1
title: Intercept at the edge and route between old and new (strangler fig)
kind: enabling
entanglements: [transition-obstacle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [strangler fig, strangler fig application, edge interception, event interception, strangler proxy]
conditional: [transition]
---

# Intercept at the edge and route between old and new

Adapted from row S8 of the existing-system survey (ES:
`docs/research/existing-system-recomposition-a.md` §5.2 in the Grove
repository), with the event interception of its row S10, which the synthesis
carries as rows EK11.8 and EK11.10. The cases below are invented; they are
neither executions nor results. Selection comes first: read the route, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules this entry answers to.
The skill's existing-system path owns kept stopping states, state movement,
ordering, recovery and the retirement record this entry relies on.

The move puts a router at a point that every inbound request or event already
passes through, outside both the old implementation and the new one: a URL
route, a reverse proxy, an API endpoint, a message router or an event stream.
The router keeps the inbound contract as it is and sends each route to the
old implementation or the new one, until no route reaches the old
implementation and it is retired. Fowler's account is a new system grown
"around the edges of the old" until the old is "strangled" (Fowler 2004a, via
ES); moving it route by route is our reading of S8's old and new "routed by
URL, field or product". The router is a seam: whichever delivery builds the
new side is assessed as its own move, and this entry prescribes none. It earns
no decomposition credit of its own, and seams taken from the old structure
tend to reproduce it (Seacord et al. 2001, via ES §7.5).

## Selection

**Entanglement.** An invented ferry operator's booking system is one old
application behind one web address. It serves the timetable pages, booking
lookups, new bookings, check-in and the agents' desk. The operator wants these
on new implementations, in a runtime the old code cannot host. Travellers,
travel agents' systems and the port's kiosks all call the same addresses, and
none of them can be changed or cut over together. The old code has no internal
seam where its callers could be moved, because its callers are outside it.

### Route: transition-obstacle

**Choose when:** Reaching the target moves the serving of a system's inbound
requests or events from an old implementation to a new one while the inbound
contract stays as it is; consumers reach the part to move through one
interception point outside both implementations, such as a URL route, a
proxy, an API endpoint, a message router or an event stream, rather than
through calls inside the code; and the traffic divides into routes that one
implementation can serve whole, each with a stated state strategy. Check
[the preconditions](#conditions), especially the complete inbound inventory
and the state strategy.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism;
the predicate adapts S8's preconditions (a seam at the edge; a shared session
and state strategy) and the interceptable events of S10's. The outside-the-code
qualification is synthesis from `branch-by-abstraction`'s contraindication,
and the whole-route qualification is our synthesis, nearest S22's failure in
which shared capabilities block slicing.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `transition-obstacle` question asks whether
externally held state or consumers must move to reach the target. The move
applies in both cases. Its target keeps the inbound contract, so no consumer
outside the change has to move. Where the new side serves its routes over the
old store, read and written in place, no externally held state moves either:
that is the `no` branch. Where a route's new side needs a store of its own,
the state must move, and the router is the point at which that state move's
reads and then writes are switched, which is the `yes` branch; the state move,
its authoritative writer and its recovery belong to it, not to this entry.
Applicability implies neither answer.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent; the trigger is whether the router
stays in the target. If it is removed once every route is on the new side, the
new implementation dispatches its own routes, as the old one did, and no
responsibility has changed owner. While routes are split, the old and the new
implementation each serve some of them, but that split is migration
machinery: the target serves every route from the new side, and the split is
judged as a stopping state under the existing-system path, as
`branch-by-abstraction`'s section split is. If the router stays, it holds the
dispatch of requests to routes, which the old application held for itself, as
a unit apart from the implementation, and the current-unit regroup is owed
(see Relations). An undecided trigger reserves the regroup. If the new side is
itself several units, the division of the old system's responsibilities among
them is the effect of the redesign's own mechanism and is assessed with it. A
kept router that begins to state a capability contract of its own is
[group services behind a domain gateway](entry-group-services-behind-a-domain-gateway.md),
not this move.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `transition-obstacle`: the replacement of a whole system, or of a large part
  of one, was planned as one switch, and the consumers that call it cannot all
  be changed or cut over at once.
- `transition-obstacle`: the new implementation cannot run inside the old
  one's build or process, so no seam inside the code can host both.
- `transition-obstacle`: consumers reach the system only through addresses, an
  API, a message bus or an event stream, on which a proxy or router could sit.
- `transition-obstacle`: an earlier incremental replacement left the old and
  the new system both live, with no record of which one serves what.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The interception point is named, and every consumer's request or event to the part being moved passes through it; none reaches the old implementation another way | Well-formedness | Inventory the inbound paths under the existing-system path's discovery rule, including external readers of data and configuration. A direct database reader, file drop or second endpoint is not routed and surfaces only at retirement. Route it through the point, or give it a feed from the new side, before its data moves; until then the old implementation or store stays in service for it |
| The inbound contract is written down and stays unchanged at the router: addresses, request and response forms, errors, sessions and the behaviour consumers rely on | Preservation | Write it as the path's preservation claim. Before any route moves, replay recorded read requests through the router, or requests whose effects go to an isolated sink, never live writes. GOV.UK reconstructed an old URL contract from logs because no list existed, and replay against its redirector found that old addresses were case-insensitive (GDS 2012, via ES §2.2 and §4.4). If the contract must change, that is a separate move (see the contraindications) |
| The traffic divides into routes, by address, request kind (read or write), field, product, event type or cohort, each of which one implementation can serve whole, and which implementation serves each route is recorded | Well-formedness | List the routes and keep the record. A request that needs both implementations' logic within one call cannot be moved alone: move it with its neighbours, or make a seam inside the code first. Where a route's store moves, its reads and its writes are separate routes |
| Each route has a state strategy: its new side reads and writes the old store in place, or the route's state moves by its own move, with one authoritative writer at each stage; sessions shared across the two sides are stated too | Preservation | Name the store each route reads and writes before it switches. Sharing the old store keeps it the integration point (ES S8). A new store is a state move, and its reads switch before its writes (Cartwright et al. 2024; Calçado 2014; via ES §3.3) |
| The router's added hop, its availability and its routing record are acceptable, and the routing is kept as code in the repository | Quality | Estimate the added latency and the new availability dependency. Routing held only in a console or service is lost with the tool (ES §10) |
| What the router is to route to serves the campaign: the new side's seams are drawn from the target design, not from the old system's structure | Quality | Trace each route's new implementation to a target contract, as the path requires of every seam. Incremental replacement that separates the old system "along the lines dictated by the legacy architecture" tends to reproduce it (Seacord et al. 2001, via ES §7.5). A quality unknown here makes the router a bounded probe, not a rejection |
| A named migration owner moves the routes, retires the old implementation and decides whether the router stays, against a removal condition stated before the first route moves | Authority | Name them before the router takes traffic. Only 3 of 16 surveyed migrations were fully complete (Di Francesco et al. 2018, via ES §2.1), and strangulations stall into a hybrid (ES S8) |

**Contraindications and alternatives.** If the part to replace is reached
through calls inside one codebase that can host both implementations, put the
seam there with [branch by abstraction](entry-branch-by-abstraction.md); an
interception point inside the old code, such as its persistence layer, is that
move's seam, not this one. If old and new can share a build and the component
keeps its interface and call structure,
[port it faithfully](entry-port-faithfully-behind-a-frozen-interface.md). If
the inbound contract itself must change, that is
[expand, migrate, contract](entry-expand-migrate-contract.md) at the edge, and
a route or a consumer the new side will not serve is a requirement change for
the campaign's requirement record, not a routing step. If the change is new
behaviour for some consumers of one deployment, rather than a new
implementation of the same contract, use
[separate exposure from deployment](entry-separate-exposure-from-deployment.md).
If the services behind the edge should share one capability interface that
consumers move onto, that is
[group services behind a domain gateway](entry-group-services-behind-a-domain-gateway.md).
If no one will own the old system's retirement, or a lasting hybrid would cost
more than either system, leave the design as is.

**Near miss.** In the ferry system above, the team routes `/bookings` to a
new booking service with its own store. Travellers, agents and kiosks all use
that address, so the router looks like the only way in. But the harbour
master's nightly manifest report reads the old booking tables directly, and so
does the port's customs feed. After the switch both keep reading tables that
no longer change. The distinguishing fact is a consumer reaching the old
implementation other than through the interception point, which fails the
inventory precondition. Route those readers through the point, or give them a
feed from the new store, before the bookings route moves.

**Forces.** Consumers never move, each route switches, and can switch back,
on its own, and stopping part-way still returns value (Fowler 2004a, via ES,
for the last). The price is transitional architecture built to be thrown
away, "several years" of work and two systems to operate (ES S8).
Strangulations stall: the old stack stays while new technology is layered
over it (Cartwright et al. 2021, via ES §3.4), the shared database stays the
integration point, and seams taken from the legacy structure reproduce it
(ES S8; §7.5).

## Application

1. The designer names the part to move, the interception point, the inbound
   contract as the path's preservation claim, and the routes. The migration
   owner states the removal condition.
2. The implementer puts the router in front with every route sent to the old
   implementation, keeps the routing as code, and replays recorded read
   requests through it. Nothing else changes.
3. For each route, in the order the path's ordering rule gives (forced
   dependencies first), the new side is built by a separately registered
   delivery, and its state strategy is stated. Where a store moves, its read
   routes switch before its write routes (ES §3.3). Before a read route
   switches, the router can send each call to both sides and return the old
   result (see Relations); a write route is compared only with its effects
   isolated, as that entry requires. The owner then switches the route and
   records it.
4. Where the part is reached through an event stream or message router outside
   the code rather than through requests, intercept there. The reported
   sequence is a synchronised copy validated for parity, then reads
   redirected, then writes, so that the new side becomes the system of record,
   then logic moved (Cartwright et al. 2024, via ES §3.2). The copy and the
   switch of writes are a state move, under its own record.
5. When no request has reached the old implementation over a stated window,
   and every inbound path in the inventory is routed or given a feed from the
   new side, the owner retires the old implementation under the path's
   retirement row, and removes the router or keeps it by decision.
6. For every mixed state, the record names which side serves each route and
   each temporary component's purpose and removal condition (ES §10).

**Transition (conditional field).** The move runs against the live system,
and every state it passes through is exposed. Stopping states: before the
move; the router in place with every route to the old implementation; routes
split between the two; every route on the new side with the old
implementation still running as a fallback; and after the old
implementation's retirement, with the router kept or removed. Each is
operable. A split state is acceptable as a final state only if its owner
accepts operating two systems, which the sources show is where transitions
stop (Müller 2020; Di Francesco et al. 2018; via ES §2.1), so the path judges
it as a kept state rather than as progress. The migration owner is the
temporary owner of the router and of the old implementation. The removal
condition is observable: no traffic to the old implementation over the stated
window, and every inventoried inbound path and every reader of its stores
routed or fed from the new side. While the old implementation serves,
switching a route back is recovery for code; data the new side wrote for that
route needs the path's recovery rules. After retirement there is none short
of rebuilding. Consumers outside the change do not move. In the `yes` branch,
the state move's own stopping states, authoritative writer and recovery
belong to that move; this field covers only the router's.

## Result

**Contracts.** Consumers depend on the inbound contract at the interception
point, not on either implementation. Each route is served by one recorded
implementation. After retirement, the new side serves every route.

**Preserved obligations.** Every consumer's behaviour through the inbound
contract, at every step, served by whichever implementation serves its route.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Serve each consumer's inbound contract | Unchanged in contract; moved from the old implementation to the new one, route by route | Recorded read requests replayed per route, and write routes checked with isolated effects, before and after each switch |
| Dispatch each request to the implementation recorded for its route | Moved from the old application to the router's owner; returned to the new implementation if the router is removed | The routing code matches the record |
| Keep sessions and shared state consistent while routes are split | Introduced for both sides while split, under each route's state strategy | The named session and state checks with routes split |
| Carry the added hop within latency and availability bounds | Introduced for the router's owner | The measured latency and availability against the bound |
| Serve every reader of the old stores before retirement | Introduced for the migration owner: each is routed or fed from the new side, never dropped | The inventory, and the path's retirement record |

No required promise is dropped: the old implementation retires only once every
route and reader is served by the new side. A route or consumer the new side
will not serve is a requirement change, recorded apart from this move.

**Costs and failure modes.** Beyond the forces above: a hybrid more complex
than either system, new technology layered without decommissioning, and a
shared database left as the integration point (ES S8); consumers found only
at retirement; and a router that stays for good, which Chicken Little's
reviewers report of its gateways ("some gateways may remain in the finished
target system"; Brodie & Stonebraker 1995, via a secondary review, ES §7.5).
Reading those gateways as this router is our inference. The router is one
more thing to keep available.

## Check and recovery

Check **preservation**: replay recorded read requests for each route through
the router, before and after it switches, and check write routes with their
effects isolated, comparing the responses, errors and effects the inbound
contract covers. These are proposed checks, not results.

Check **improvement**: the move's own claim is that the old implementation is
retired with no consumer moved, and that the routing record matches the
routing. Falsifiers include a route no one can attribute to a side, a consumer
found at retirement that bypassed the router, the old implementation still
running after the removal condition held, and a split state kept with no
owner's decision. Whether the new side decomposes better is the redesign's
check: a new side whose services call each other as the old modules did has
reproduced the old structure.

**Inverse/recovery.** While the old implementation runs, switch every route
back and remove the router; consumers keep their behaviour. After retirement,
the move cannot be undone short of rebuilding the old implementation. Where
the new side wrote state, recovery follows the existing-system path.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | No one will own the old implementation's retirement, or a lasting hybrid would cost more than either system |
| `alternative-to` regroup | Remove the router once every route is on the new side, so that the new implementation dispatches its own routes (unlinked) | The router would stay, and one implementation remains behind it; compare the kept router's upkeep and hop with dispatch inside that implementation |
| `alternative-to` | [Branch by abstraction](entry-branch-by-abstraction.md) | The part to replace is reached through calls inside one codebase that can host both implementations, including at a persistence layer inside it |
| `alternative-to` | [Port a component faithfully behind a frozen interface](entry-port-faithfully-behind-a-frozen-interface.md) | Old and new can share a build, and the component keeps its interface and call structure |
| `alternative-to` | [Expand, migrate, contract](entry-expand-migrate-contract.md) | The inbound contract itself must change |
| `alternative-to` | [Separate exposure from deployment](entry-separate-exposure-from-deployment.md) | What changes is the behaviour some consumers of one deployment see, not which implementation serves an unchanged contract |
| `alternative-to` | [Group services behind a domain gateway](entry-group-services-behind-a-domain-gateway.md) | The services behind the edge should share one capability interface that consumers move onto |
| `composes-with` | [Group services behind a domain gateway](entry-group-services-behind-a-domain-gateway.md) | A domain gateway already stands in front of the services to be replaced; route there. The gateway's capability contract and dependency rule are that entry's, the routing of each call to old or new is this one's |
| `enables` | [Run the old implementation as the oracle](entry-run-the-old-implementation-as-the-oracle.md) | The router can send a call to both implementations and return the old result; the experiment sits at the router, under that entry's effect-isolation condition |
| `enables` | Whole-system or bounded-component replacement, phased by route: the guide's replacement delivery (not a catalogue entry) | The router is the switch point through which the delivery reaches consumers one route at a time |
| `composes-with` | [Dual write, backfill and switch](entry-dual-write-backfill-and-switch.md), reconciling the stores (EK11.16) | A route's state moves to a new store; that move's authoritative writer and reconciliation are its own |
| `creates-need-for` | Retirement of the old implementation with an owner and removal evidence: the existing-system path's retirement row (not a catalogue entry) | Every application; the move otherwise stalls into a hybrid |
| `inverse-of` | Switch every route back and remove the router (unlinked) | Structural only, while the old implementation runs; data the new side wrote is not restored |

## Evidence

**Origin.** Adapted from ES's S8 transition strategy and the event
interception in its S10. The routing predicate adapts their conditions; its
qualifications, the typed preconditions, the near miss, cases and field
structure are our synthesis. They are not quotations or claims that the cited
authors endorsed this entry. No source code, diagram or long passage is
reproduced.

| Claim | Support and limits |
|---|---|
| An outside facade can redirect old clients; its extra hop introduces an availability and performance dependency | Catalogue-evolution CE-37 / CAP-S02: [Extract Component and Add Façade](https://kgb1001001.github.io/cloudadoptionpatterns/Strangler-Patterns/Extract-Component-and-Add-Fa%C3%A7ade/), solution/client options and final trade-offs (fresh primary draft read; A). General-form seam support and cost consistency only. Direct new-client access and translation are allowed by the draft; neither proves this entry's all-path, unchanged-contract, whole-route or state predicate. No preservation, retirement authority or efficacy result follows. The k515 record owns variant comparisons and locator mapping |
| Temporary seam costs include dismantling; retirement follows dependencies, not a date | Catalogue-evolution CE-29: Cartwright, Horn and Lewis, [Transitional Architecture](https://martinfowler.com/articles/patterns-legacy-displacement/transitional-architecture.html), How It Works and Architecture Evolution (fresh primary read; A advice, R reported programme). Consistent with the existing temporary-owner/removal-condition and cost fields only. Named ownership is our synthesis; the account supplies no local removal authority or universal state recovery. The same programme overlaps earlier PLD evidence. The external record `docs/catalogue-evidence/evolution-transition-scaffolding-k525.md` owns comparisons and mapping |
| Outside redirection is one mechanism within gradual modernisation; partial migration and retained facades remain possible | Catalogue-evolution CE-30: [Newman's Strangler Fig summary](https://samnewman.io/patterns/refactoring/strangler-fig-application/), opening; [Richardson's Strangler Application](https://microservices.io/patterns/refactoring/strangler-application.html), Solution; [Fowler 2024](https://martinfowler.com/bliki/StranglerFigApplication.html), seams/transitional-architecture paragraphs; [Cloud Adoption Strangler Application](https://kgb1001001.github.io/cloudadoptionpatterns/Strangler-Patterns/Strangler-Application/), solution/limits (fresh public primary articles/summaries; A). Supports the mechanism in general form and is consistent with existing kept-state/cost limits, not all-path interception, whole routes, preserved contracts, state/session strategy, target seams or authority. Fowler/Newman already reached this entry through ES; access adds no independent strand. A transcoding facade needs its own compatibility contract. No umbrella alias or route is added; the k525 record owns source accounting and mapping |
| A product/cohort partition must carry its complete product capability | Cartwright, Horn and Lewis, [Extract Product Lines](https://martinfowler.com/articles/patterns-legacy-displacement/extract-product-lines.html), How It Works / Successfully deliver the parts (fresh public primary read; A advice, R insurance report), via catalogue-evolution CE-28. Consistent with the existing whole-route condition only. The case already reached this entry through ES/S22; fresh access adds no independent strand. A complete product scope supplies neither all-path interception nor unchanged inbound contracts, session/state strategy, shared-invariant preservation, routing bounds or removal authority. No alias, route or semantic field changes; `docs/catalogue-evidence/evolution-product-line-extraction-k524.md` holds the comparison and locator mapping |
| Grow a new system around the edges of the old until the old is "strangled"; stopping part-way still returns value | ES §3.2 and S8: Fowler 2004a (A); Fowler 2024 (A) accepts transitional architecture as a cost worth paying; Newman 2019 (A, pattern excerpts). Pattern writing, not evaluations. Switching route by route is our reading of S8's routing column |
| Completed strangulations over two to three years; in the airline case every major release removed part of the old stack | ES §3.2: Hammant 2013 (R), a collection by an advocate that reports no failed strangulation |
| Traffic, not code, made incremental: one field at a time, each manual, then side-by-side, then canary, then migrated | ES §7.3: Khan Academy (Dangoor 2019–2021; Kosarchyn 2021; R). One organisation's report |
| Interception at events: a synchronised copy, then reads, then writes, then logic | ES §3.2: Cartwright et al. 2024 (R, a consultancy's own case, extracting one domain from a layered monolith), with its warning that changed write behaviour may break "a vital implicit contract". Where that interception sits inside the old code it is `branch-by-abstraction`'s seam; treating an outside event stream as this entry's interception point is our inference |
| Reads switch before writes where two systems cannot both emit | ES §3.3: Calçado 2014 (R); Cartwright et al. 2024 (R) |
| Outside interception and the existing distinction from an inside persistence seam | Catalogue-evolution CE-25: Cartwright, Horn and Lewis, [Event Interception](https://martinfowler.com/articles/patterns-legacy-displacement/event-interception.html), How It Works and Stages 1–4 (fresh public primary read; A advice, R reported case). HTTP/message routing supports the outside mechanism in general form; the staged case instead uses an inside persistence seam. It does not establish this entry's complete traffic inventory, whole routes, unchanged inbound contract, state strategy, target seams, cost bounds or retirement authority. The same case already reached this entry through ES, so fresh access adds no independent strand. Write authority, bypassing reporting readers and state recovery retain their existing owners; post-commit CDC alone does not intercept a write decision. No semantic field or alias changes; `docs/catalogue-evidence/evolution-event-interception-k521.md` holds the scoped comparison and locator mapping |
| Completion is the exception; transitions stall with the old stack in place | ES §2.1: Di Francesco et al. 2018 (M), 3 of 16 migrations complete; Müller 2020 (R). ES §3.4: Cartwright et al. 2021 (R), organisations "unable to decommission"; Calçado 2015 (R) |
| Seams taken from the legacy structure reproduce it | ES §7.5: Seacord et al. 2001 (R), one analysis of one modernisation |
| Gateways "may remain in the finished target system" | ES §7.5: Brodie & Stonebraker 1995 (A), read only through a secondary review, about Chicken Little's gateways; ES found no primary text (§15). Applying it to this router is our inference |
| An external contract reconstructed from logs and replayed against a redirector | ES §2.2 and §4.4: GDS 2012 (R), a redirection of old addresses, cited for the replay check only, not as a strangulation |
| Routing kept as code survives the tool; routing in a console does not | ES §10, the survey's walk-away check (synthesis) |
| **Recorded, not adopted:** a stable legacy component whose problems come with changes to its clients, as a signal | The catalogue-smells register's CS-70 proposes it as a signal here, from Demeyer, Ducasse & Nierstrasz's routing in Fix Problems, Not Symptoms (*Object-Oriented Reengineering Patterns*, OORP; full access; R by that register's grading): where a legacy component's code is basically stable and the problems come mainly with changes to its clients, the trouble is likely its interface and not its implementation. **Read against the route.** On OORP's case the legacy implementation stays, where the route's first clause moves the serving of requests from an old implementation to a new one, and the remedy gives the component a new interface, where the router keeps the inbound contract as it is. So the first clause fails on that case, by our reading, and no signal here has a stable component whose problems come with changes to its clients. The branch is held elsewhere: the catalogue-moves register's CM-84 records OORP's routing as evidence for the replacement delivery, its wrap branch is that register's CM-14, merged into [purposeful ports](entry-purposeful-ports.md), and the catalogue-smells register's §8.2 hands OORP's choice among wrapping, refactoring and replacing to `catalogue-evolution`. The signal is not adopted, and no field is credited. Via the catalogue-smells register, CS-70. The evidence register's disposition for CS-70 has the quotations |
| The outside-the-code and whole-route qualifications, the state-strategy and read-only replay conditions, the `either` answer and the parameter-dependent boundary effect | New synthesis from those sources, the oracle entry's effect-isolation condition and the sibling seam entries; no measured retrieval or application result |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

ES records no comparison of a strangulation with another route on one system
(§15), and lists named post-mortems of stalled strangler migrations among the
searches not run when its budget ran out.

**Mining provenance.** Exact material used: the repository survey
`docs/research/existing-system-recomposition-a.md`, §2.1, §2.2, §3.2–§3.4, §4.4,
§5 (introduction and rows S8, S10 and S22), §7.3, §7.5, §8.5, §10 and §15,
and the synthesis `docs/research/decomposition-synthesis-a.md` §8.2 rows
EK11.8 and EK11.10. Access here is survey-mediated, not a fresh primary-source
read. No primary text is quoted beyond the survey's short quotations, and no
permission to reproduce primary prose, code or figures is inferred from
survey access.

A later catalogue-smells merge used the register
`docs/research/catalogue-smells-a.md`, CS-70, with its §1, §8.1 and §8.2. Its
access to the reengineering patterns was full. The row that the merge added
paraphrases them and quotes nothing.

Catalogue-evolution CE-25 adds the fresh primary access named in the Evidence
table, alongside `docs/research/catalogue-evolution-a.md`, CE-25 and §5.2.
It corroborates the existing seam distinction, not the complete application
contract. The staged case was already cited through ES. Summaries only; no
primary prose, code or figures are reproduced or adaptation grant inferred.

Catalogue-evolution CE-28 adds the fresh product-scope access named in the
Evidence table, alongside `docs/research/catalogue-evolution-a.md`, CE-28,
§1 and §5.2. The ES/S22 source strand remains correlated. Summaries only;
no source wording, code or figures are adapted. Product slicing is a
candidate unit, and its redesign and state move retain their own contracts.

**Lifecycle/trial rationale.** Active after seed admission; untested because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported strangulations remain source evidence
only.

**Admission record.** Author: the commissioned seed session
`seed-edge-interception-k183`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `either` answer follows because the target keeps
the inbound contract whether or not a route's state moves behind the router.
The entry prescribes no replacement: its conditions on the new side (whole
routes, a state strategy, seams from the target) say what the router may
route to, not how the new side is built, and the delivery's unit, bounds and
costs are registered with the delivery. The manifest-report near miss tests
the inventory condition (well-formedness), distinct from the contrast's
target-seam condition (quality). The evidence register holds the record.

**Revision record.** Substantive revision 1, the first admitted text.
Consumers identify this text by its enclosing VCS commit or export digest. An
editorial change by `seed-state-moves-k184` linked the now-admitted
dual-write-backfill-and-switch entry (EK11.16) in the state-move
`composes-with` row, keeping the condition; no claim changed. An editorial
change by `smells-transition-k334` recorded the proposal that the
catalogue-smells register's CS-70 makes for this entry, OORP's stable
component whose problems come with changes to its clients, as a signal, as not
adopted, with no field credited, since on OORP's case the legacy
implementation stays. No alias, signal, precondition, contraindication or
relation was added. No claim changed.

An editorial CE-25 merge retained revision 1 and untested exposure, adding
scoped evidence and provenance only. The external record
`docs/catalogue-evidence/evolution-event-interception-k521.md` maps the source
locators. The existing event-interception alias remains scoped by this
entry's outside predicate; no alias, route or semantic field changed.

An editorial CE-28 merge by `evolution-product-line-extraction-k524` retains
revision 1, seed admission and untested exposure. Only Evidence, provenance
and revision notes change, adding whole-route consistency evidence with
the source mapping in `docs/catalogue-evidence/evolution-product-line-extraction-k524.md`.
Shared integrations, state recovery and retirement retain their existing
owners; no alias, route, relation or semantic field changes.

An editorial CE-29/30 merge by `evolution-transition-scaffolding-k525` retains
revision 1, seed admission and untested exposure. Only Evidence, provenance
and revision notes change. Fresh access to the articles/summaries named above
is read alongside CE-29/30 and §5.2–5.4; no full book or linked experience
report was read. Summaries only, with no source prose, code or figures adapted.
`docs/catalogue-evidence/evolution-transition-scaffolding-k525.md` maps the
locators and dependence. Predicates, aliases, routes, relations and checks remain.

Editorial CE-37 evidence by `evolution-coarse-extraction-k515` retains revision
1, seed admission and untested exposure. Fresh public draft access above is
read alongside CE-37 and CAP-S02 (§5.3); summaries only, with no source wording,
code or figures adapted. Only Evidence and this provenance/revision note change.
`docs/catalogue-evidence/evolution-coarse-extraction-k515.md` maps locators and
records the direct-client and translating variants' limits. All semantic
fields, aliases, routes, relations and checks remain.

**Agent premise.** The human-era premise is that transitional architecture is
costly glue, built to be thrown away, and that a strangulation takes years of
two systems (ES S8). Hypothesis: cheap production cheapens the router, the
mirroring and the per-route adapters, which favours phased routes over a
single switch (ES S8 and §8.5); completion discipline still decides the
outcome, and operating two systems is transition cost, not production cost.
Hypothesis: agents lose context between sessions, so the routing record, the
inventory and each temporary component's removal condition must be written
down (ES §4, agent lens; §10). Documented evidence: cheap generation moves the
bottleneck to review and rollout (Wright 2020, ch. 22; Nikolov et al. 2025; R;
via ES §3, agent lens).

## Examples

**Invented positive case.** In the ferry system above, the operator puts a
reverse proxy in front of the old application, with every route sent to it,
and replays a week of recorded read requests through the proxy. The timetable
pages move first: the new implementation reads the old timetable tables in
place, so no store moves. Booking lookups follow, mirrored to both sides and
compared for two weeks before the switch, since they only read. New bookings
and check-in wait for their own state move, whose reads switch before its
writes. Test that the manifest report and the customs feed are in the
inventory before any write route moves.

**Invented contrast.** A second operator strangles its booking system the
same way, route by route, and the router works: every consumer keeps its
addresses and the old system is retired in three years. But each new service
was cut to match one old module, and they call each other exactly as the old
modules did, so a fare change still touches the same five services and teams.
Unlike the near miss's bypassing reader, this fails the target-seam condition:
the router carried the transition, and the decomposition stayed the old one.
Draw the new side's seams from the target design before routing to it.
