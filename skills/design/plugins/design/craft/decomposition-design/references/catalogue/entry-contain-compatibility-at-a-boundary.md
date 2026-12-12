---
id: contain-compatibility-at-a-boundary
substantive-revision: 2
title: Contain compatibility at a boundary (version-change modules, compatibility shims)
kind: re-conception
entanglements: [transition-obstacle]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [compatibility contained at a boundary, version-change modules, compatibility shims, introduce version mediator, add compatibility gateway, support virtual version]
conditional: [transition, requirement]
---

# Contain compatibility at a boundary

Adapted from row S19 of the existing-system survey (ES:
`docs/research/existing-system-recomposition-a.md` §5.3 in the Grove
repository), which the synthesis carries as row EK11.18. The cases below are
invented; they are neither executions nor results. Selection comes first: read
the route, its preconditions and the near miss before the application. The
[guide](guide.md) owns the vocabulary, questions and counter-move rules this
entry answers to. The skill's existing-system path owns the preservation
claim, mixed-version rules and the retirement record, and `simplifying-a-repository-while-preserving-its-contracts`
owns the rule for when a compatibility adapter may be removed; this entry
applies them and does not restate them.

The move lets the core of a provider change its form while consumers who
cannot move keep theirs. Every interaction with the changing form passes
through one boundary that knows which form each consumer expects: a version
pinned to the consumer, a version carried in the request or record, or the
consumer's identity. The core implements only the current form, and the
boundary holds a module per old version, or per application, that translates
between that form and the current one. Stripe kept "older API versions
abstracted out of core code paths" in version-change modules, and Windows kept
application-specific behaviour, defects included, in shims apart from the core
(Leach 2017; Chen 2003, 2006; via ES). The boundary can be permanent, carrying
every old form, or bounded by a stated support window.

## Selection

**Entanglement.** An invented payroll provider publishes an export interface
that hundreds of customers' accounting integrations read, each released on
its customer's schedule. The provider must split a combined pay-and-allowance
field and rename three statuses. The customers cannot be made to move, and
some never will. Earlier changes were handled with conditionals in the core,
so every change to the export now has to be reasoned through four old shapes
scattered across its code.

### Route: transition-obstacle

**Choose when:** Reaching the target changes a form that consumers outside the
change rely on, whether a request or response, a behaviour, or a record or
event format they read; some of those consumers will not or cannot move, and
the owner accepts carrying their forms; every interaction with the changing
form passes through one boundary that can tell which form each consumer
expects; and each difference between the forms can be computed at that
boundary from the current form, with no effect the core would have to perform
differently per form. Check [the preconditions](#conditions), especially the
containment condition and the owner's acceptance.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
and failure mode; the predicate adapts S19's preconditions (a boundary through
which all client interaction passes; versioned requests or loader hooks) and
its failure mode (changes with side effects cannot be contained). The
owner-acceptance qualification is synthesis from the existing-system
specification's intentional permanent compatibility boundary and the
condition under which `expand-migrate-contract` and
`deprecate-with-enforcement` name this move.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the `transition-obstacle` question asks whether
externally held state or consumers must move to reach the target. The move
applies only where they would: the target changes a form that consumers
outside the change rely on, such as other organisations' integrations,
separately released clients or readers of records in an old format, so
reaching it moves them unless their forms are carried. The answer is recorded
before selection, and the move answers that fact by carrying their forms; it
does not turn the answer into `no`. Where the form was never published and
every consumer is inside the change, the `no` answer holds, nothing needs
containing, and the callers change with the provider, in one step or by
expand, migrate, contract. A published form is a promise whoever currently
uses it: changing it with no outside consumer known still drops it, and the
change goes by expand, migrate, contract with its requirement record.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates. Before the move the core serves the form
consumers use, and as the form changes the handling of each old form stays in
the core beside the current one. After it the core holds only the current
form, and the boundary's modules hold each old form's translation. Serving the
old forms, a responsibility of the core's owner, is separated into a distinct
unit at the boundary, so the current-unit regroup counter-move is owed: keep
each old form's handling in the core.

<a id="conditions"></a>
### Conditions and route scope

The route above is this entry's only tag; every condition applies to it.

**Signals:**

- `transition-obstacle`: a published interface or format must change, and
  some of its consumers belong to other organisations or release on their own
  schedules.
- `transition-obstacle`: each change to a published form must be reasoned
  through every old form, because checks for old versions or particular
  clients sit throughout the core.
- `transition-obstacle`: breaking an old consumer is not an option, because
  each blocked consumer is a reason for users not to take the new version
  (Chen 2003, via ES §2.2).
- `transition-obstacle`: records written in older formats must stay readable
  to consumers outside the change after the format changes.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The boundary is named, and every consumer interaction with the changing form passes through it, including consumers' reads of records in an old format | Well-formedness | Inventory the paths under the existing-system path's discovery rule. A path around the boundary meets the current form and breaks; bring it through the boundary first |
| The boundary can tell which form each consumer expects: a version pinned to the consumer, a version in the request or record, or the consumer's identity; a consumer first seen without one is pinned to the form it first received | Well-formedness | Where it cannot, give the forms distinct names or versions first, as expand, migrate, contract requires. A default that follows the current form changes unpinned consumers' behaviour with every core change, which is a drop under the requirement record, not containment. Pinning on first use is our synthesis |
| Each difference between the forms can be computed at the boundary from the current form, both ways where requests carry it; no effect, timing or state change must be performed differently per form | Well-formedness | Write each change's translation before making it. A change whose old form needs the core to act differently cannot be contained: Stripe avoids such changes (Leach 2017, via ES §2.3). Ship it by another route (see the contraindications) |
| Each consumer's form behaves as it did: an old consumer sees what it saw before the change | Preservation | Keep each form's recorded requests and responses and replay them through the boundary after every core change. The provider's own readers decode every version still persisted, under the path's mixed-version rules; Kubernetes removes no API version that has been persisted to storage (via ES §4.1) |
| The upkeep of carried forms is counted, its bound, if any, is stated, and it costs less than moving the consumers who would otherwise move | Quality | Count the forms carried and the work each core change adds to their modules, and compare it with moving those consumers. "Every new version is more code to understand and maintain" (Leach 2017, via ES §4.5). Where a support window bounds the forms, state it, as Kubernetes states its skew and deprecation limits (via ES §4.1) |
| The owner of the published form accepts carrying the old forms, names the boundary's maintainer, and records whether the boundary is permanent or bounded | Authority | Record it in the target design as an intentional compatibility boundary with its cost and contract, not as temporary scaffolding (existing-system specification, Transition). Without that acceptance the move does not apply: the old forms stay as they are served today until the owner decides, and retiring one goes by expand, migrate, contract or deprecation with its own requirement record. The same owner decides the retirement of any carried published form, whoever is still pinned to it, even if the form is labelled incidental |

**Contraindications and alternatives.** If the form was never published and
every consumer is inside the change, change the callers with the provider, as
the Linux rule changes in-tree callers together with an internal interface
(via ES §4.5), or use [expand, migrate,
contract](entry-expand-migrate-contract.md). A published form changed with
every known consumer inside the change, or none known, is still dropped, so it
goes by expand, migrate, contract with its requirement record. If a change has
an effect the core would have to perform per form, it cannot be contained:
change the interface with expand, migrate, contract and its requirement
record. If the consumers must leave the old form and an owner is staffed to
move them, use [deprecate with enforcement](entry-deprecate-with-enforcement.md).
If what differs is new behaviour for some consumers of one deployment, not an
old form kept for consumers who stay, use
[separate exposure from deployment](entry-separate-exposure-from-deployment.md).
If the old forms are few and their handling stays small and local, keeping
them in the core may cost less than a boundary (see Relations). If the form
was never published and no consumer outside the change relies on it, leave the
design as is and change it; a published form with no known outside consumer is
still a published promise.

**Near miss.** An invented freight-rate interface is to stop reserving
capacity when it returns a quote; in the new version a quote is only a price,
and capacity is reserved at booking. Old clients pin the old version and rely
on the quote reserving. It looks containable: pin those clients and translate
at the boundary. But the old form's difference is an effect, a reservation
the core would have to make for old clients and not for new ones, and no
module at the boundary can compute it from the current form. The
distinguishing fact is an effect the core must perform differently per form,
which fails the containment condition. Change it with expand, migrate,
contract, and keep the reservation's retirement in its requirement record.

**Forces.** Consumers are never forced to move, and the core carries one form
(Leach 2017, via ES). The price is upkeep that grows with every carried form,
reasoning across many versions that stays costly (ES S19), checks that leak
back into the core when a change is not truly contained, and the changes
that cannot be contained at all.

## Application

1. The designer names the boundary, the form consumers use, and how the
   boundary tells each consumer's form. The carried forms are every form
   published, whether or not a known consumer is pinned to it today; a
   published form the boundary will not carry is a drop, taken under the
   requirement record below. The form's owner records acceptance, the
   boundary's maintainer, and whether the boundary is permanent or bounded.
2. The implementer puts the boundary in place and pins each consumer to the
   form it uses today, with every form still served by the core. Nothing
   changes for any consumer. Each form's recorded requests and responses are
   kept for replay.
3. Where the core already handles old forms, the implementer moves each one's
   handling out of the core into a module at the boundary, one form at a
   time, replaying that form's records after each move.
4. For each change, the implementer changes the core in the current form
   only, updates each carried form's module to translate from the new
   current form, and replays every carried form's records through the
   boundary before the change merges.
5. The provider's own readers decode every version of stored data still
   persisted, and writes use the current format, under the existing-system
   path's mixed-version rules.
6. The maintainer counts the forms carried and the work each change adds, and
   reports when a check for an old form appears in the core.
7. Where the boundary is bounded, the oldest form is retired only at the end
   of its stated window, under `simplifying-a-repository-while-preserving-its-contracts`'s consumer and
   support-policy rule and with the requirement record below, which is owed
   whether consumers are still pinned to the form, have all moved, or none is
   known. A format that
   has been persisted is not retired while stored data in it remains: it
   leaves only after a state move has rewritten that data.

**Transition (conditional field).** Consumers outside the change do not move;
each keeps its form. Stopping states: before the move; the boundary in place,
every consumer pinned and every form still served by the core; some or all
old forms moved out of the core into modules; one or more changes contained;
and, on the bounded branch, the oldest form retired at its window's end. Each
is operable. A permanent boundary is a final state by design, recorded in the
target design as intentional with its cost and contract, not as a stalled
transition. The boundary's maintainer owns the modules. On the bounded branch
the removal condition for a form is observable: its window has ended, the
owner's decision to drop the published form is recorded in the requirement
record, and no stored data remains in it. Every consumer pinned to the form
having moved says only that the owner may retire it without breaking one; it
does not replace the record, since removing the form is a drop even after
every consumer moved. A module that translates wrongly is
repaired forward at the boundary. A core change can be reverted while no
stored data depends on its format; after that, recovery follows the path's
mixed-version and recovery rules.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory wherever the move stops
a published form, or a guarantee of one, being offered: on the bounded branch,
where a carried form is retired at its window's end, and on any branch where
the boundary does not carry a published form or one of its guarantees. It is
mandatory even when every consumer pinned to the form has moved, every known
consumer is inside the change or none is known, since the form was published
whoever currently uses it. Where a permanent boundary carries every published
form with its guarantees, or a form was never published, record that finding
instead and leave the rest empty. Keep the record with the campaign's
requirement record, apart from the decomposition work, so that retiring a form
does not pass for a simplification.

- **Current promise:** the retired form's published contract, each guarantee
  the boundary stops giving, and the support window stated for it.
- **Proposed revision:** the forms still carried, with the retired form or
  guarantee named as dropped at its window's end, or, on a branch with no
  window, at the change that stops the boundary giving it.
- **Classification:** whether the retired form is a required user outcome, an
  external compatibility constraint, an incidental choice or a proposed
  revision (DM C58), and the evidence. A form still published needs its
  contract owner's decision, even if it is labelled incidental; only an
  evidenced never-published incidental choice, or an authorised revision, lets
  this branch proceed. A form never published but owed to a consumer still
  needs its accounting and its owner's approval for a drop.
- **Affected consumers:** each consumer pinned to the form, and any whose form
  the boundary cannot see; or the finding that none is known, which does not
  retract the promise.
- **Authorising owner:** the party who owns the published form, and the
  recorded decision. The branch stays a proposal until that decision exists.
- **Alternatives that keep the promise:** carry the form permanently, or leave
  the design as is.

## Result

**Contracts.** The core serves the current form only. The boundary serves each
carried form to the consumers pinned to it, and a carried published form with
no consumer pinned is held the same way until its owner's recorded decision,
by translating to and from the current form. On the bounded branch, a form is carried until its window ends
and its removal condition holds, which includes the owner's recorded decision
to drop it.

**Preserved obligations.** Every consumer's behaviour through its own form,
for as long as that form is carried.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Serve the current form | Unchanged; the core | The core's tests |
| Serve each old form to the consumers pinned to it | Moved from the core to the boundary's modules | Each form's recorded requests and responses, replayed after every core change |
| Tell which form each consumer expects | Introduced for the boundary's maintainer | Resolution tests for pinned, versioned and first-seen consumers |
| Decode stored data in every persisted version | Retained, for the provider's readers | Round trips of every persisted version |
| Keep each carried form's module current with the core | Introduced for the boundary's maintainer | Every carried form's records replay before a core change merges |
| A published form retired at its window's end, or a published guarantee the boundary stops giving | Dropped, on the owner's recorded authorisation, with no preservation credit, whether a consumer is still pinned to it, every pinned consumer has moved or none is known; never a persisted format with data remaining. A form still carried is delivered unchanged | The requirement record and the removal condition; the inventory of published forms |

**Costs and failure modes.** Upkeep that grows with each carried form. A change
with effects that is forced through the boundary anyway, leaving old clients
with the wrong behaviour. Checks for old forms spreading back into the core
(ES S19). A default form for unpinned consumers that silently changes. A
boundary labelled temporary with no one to retire it, which is a permanent one
without its record. A carried form removed because every pinned consumer has
moved, with no record, which drops a published form.

## Check and recovery

Check **preservation**: after every core change, replay each carried form's
recorded requests through the boundary and compare responses, errors and the
stored data read back. These are proposed checks, not results.

Check **improvement** with the next real or stated changes to the form: does
each touch the core in the current form only, with the old forms' handling
confined to the boundary's modules? Falsifiers include a check for an old
version or a named client in the core, a change that could not be contained
and was contained anyway, a consumer broken by a core change, a carried form
retired, or a published guarantee no longer given, with no requirement record
because every pinned consumer had moved or none was known, and a count of
carried forms that grows with no recorded upkeep. A provider whose next change
still has to be reasoned through every old form in the core has not gained.

**Inverse/recovery.** Fold the modules back into the core as conditionals;
consumers keep their forms. Retiring a form is not reversed by this: once
a form has been retired, even after every consumer moved from it, restoring it
is a new decision of its owner under the requirement record.

## Relations

Targets without admitted entries are deliberately named, unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | No consumer outside the change relies on the form, no change to it is wanted, or the owner has not accepted carrying the old forms |
| `alternative-to` regroup | Keep each old form's handling in the core, beside the current form (unlinked) | The old forms are few and their handling stays small and local, so one owner's conditionals cost less than a boundary and its modules |
| `alternative-to` | [Expand, migrate, contract](entry-expand-migrate-contract.md) | The consumers will move to the new form within a window, or a change has an effect that cannot be contained |
| `alternative-to` | [Deprecate with enforcement](entry-deprecate-with-enforcement.md) | Consumers outside the change must leave the old form, and an owner is staffed to find and move them |
| `alternative-to` | [Separate exposure from deployment](entry-separate-exposure-from-deployment.md) | What differs is new behaviour for some consumers of one deployment, not an old form kept for consumers who stay |
| `creates-need-for` | [Deprecate with enforcement](entry-deprecate-with-enforcement.md) | The boundary is bounded, and consumers still pinned to a form at its window's end will not move on their own |
| `inverse-of` | Fold the modules back into the core (unlinked) | Structural only; restores the conditionals the move removed and returns no retired form |

## Evidence

**Origin.** Adapted from ES's S19 transition strategy. The routing predicate
adapts its conditions; its qualifications, the typed preconditions, the near
miss, cases and field structure are our synthesis. They are not quotations or
claims that the cited authors endorsed this entry. No source code, diagram or
long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Legacy client forms can be translated at an outside facade or retained inside proxy over a new implementation | Catalogue-evolution CE-37 / CAP-S02/06: [Extract Component and Add Façade](https://kgb1001001.github.io/cloudadoptionpatterns/Strangler-Patterns/Extract-Component-and-Add-Fa%C3%A7ade/), client options/bridging, and [Proxy Monolith Components to Microservices](https://kgb1001001.github.io/cloudadoptionpatterns/Strangler-Patterns/Proxy-Monolith-Components-to-Microservices/), contract/transformation paragraphs (fresh primary drafts read; A). General-form old-interface/new-implementation support only. Neither supplies complete form resolution, all-path coverage, computable effect-free differences, preservation or accepted upkeep. These are related variants in one author collection, not independent migration results. No proxy alias, new procedure or removal permission; the k515 record owns comparisons and mapping |
| A providing adapter can present the legacy interface over a new implementation | Catalogue-evolution CE-26: Cartwright, Horn and Lewis, [Legacy Mimic](https://martinfowler.com/articles/patterns-legacy-displacement/legacy-mimic.html#HowItWorks), providing variant (fresh public primary read; A). General-form mechanism support only: no complete containment/preservation predicate, form-resolution evidence, upkeep comparison or local removal authority. Consuming translation into an old store is not equivalent to containing every consumer interaction. Its temporary role supplies neither a new alias nor a route; substantive revision 1 and untested standing remain. The external record `docs/catalogue-evidence/evolution-legacy-mimic-k522.md` owns both-variant comparisons and locator mapping |
| Historical response translation and the limit on boundary-only encapsulation | [Leach 2017](https://stripe.com/blog/api-versioning), API versioning schemes / Versioning under the hood / Changes with side effects, via catalogue-evolution CE-21 (fresh primary read; R). Account/request version resolution and ordered backward change modules support the existing mechanism in general form. Core-side effect checks fail this entry's containment predicate. This is the same Stripe report cited through ES, not independent corroboration, a current deployment audit or an equivalence oracle; the ordered implementation is not a new application procedure |
| Persisted decoding outlives endpoint service | [Kubernetes Deprecation Policy](https://kubernetes.io/docs/reference/deprecation-policy/#deprecating-parts-of-the-api), Rules 2/4a/4b, via catalogue-evolution CE-22 (fresh primary policy read; A). Consistency evidence for the existing decoding/round-trip duties, not converter proof. The stored-version restriction is qualified by the policy's unresolved-issue note; it supplies no decoder-removal permission after a rewrite. Whole-resource exceptions, storage/rollback rules and project timelines remain source policy, not new entry conditions |
| Compatibility with every API version since 2011, through version-change modules that keep older versions out of core code paths | ES §4.5: Leach 2017 (R), one organisation on its own API. ES describes the modules as code "per version"; how they compose across versions is not in the survey, and this entry claims only a module per carried form |
| Changes with side effects resist this encapsulation and are avoided; the compatibility "isn't free" | ES §2.3 and §4.5: Leach 2017 (R) |
| Application-specific behaviour, buggy and undocumented included, kept in shims apart from the core, because a blocked application is a reason not to upgrade | ES §2.2: Chen 2003 (R, full) and Chen 2006 (R, partial); ES §10 describes the shims as code "per application" |
| Bounded skew, lossless round-tripping between versions, and no persisted version ever removed | ES §2.2 and §4.1: Kubernetes project policy (A) |
| A userspace boundary held stable indefinitely while internal interfaces change with their in-tree callers | ES §2.2 and §4.5: Linux kernel documentation, quoting Torvalds (A) |
| Clients rely on behaviour that was never promised | ES §2.2: Google AIP-180 (A) |
| Consumers are slow to move and cannot be made to | ES §4.5: Kula et al. 2018 (M); the Python 2 sunset (R). ES §8.7 grades the premise unchanged under agents (evidence, R/M) |
| An interface refactoring catalogue names the move for a version about to be retired, with old clients kept on it by translation | Stocker & Zimmermann's *Interface Refactoring Catalog*, Introduce Version Mediator (A), for when "One of its supported versions will be retired soon, but existing clients still use it. One or more breaking changes have been introduced in subsequent, active versions." The old endpoint becomes a mediator with a mapping rule for each kind of change (renames, added and removed fields, splits and merges), then for responses and errors; afterwards "A rule-based Compatibility Mediator implements the compatibility mappings, either as plain code or declaratively, and acts as a gateway between" the old clients and the provider. The source cites LinkedIn's marketing APIs as a known use, not read here. Via the catalogue-moves register, CM-81 |
| A change of role, responsibility or meaning cannot be contained | The same entry: "analyze whether the roles of an endpoint, responsibilities of an operation, and/or semantics of a Data Element change. Such changes require more than a rule-based mediator". Via the catalogue-moves register, CM-81 (A). It supports the containment precondition, from the side of meaning where Leach's supports it from the side of effects |
| A mediator is temporary, which is this entry's bounded branch | The same entry: "Do not prolong the lifetime of the intermediary/the temporary mediation endpoint; for instance, do not place a second gateway in front of the gateway". Via the catalogue-moves register, CM-81 (A). It supports the failure mode of a boundary labelled temporary that no one retires |
| The upkeep of a carried form includes testing it against the current one | The same entry: test "up to four (two times two) cases". Via the catalogue-moves register, CM-81 (A). Two further costs it names are recorded and not added to Costs. Old clients "might suffer from information loss through this filtering": translating to an old form cannot carry what only the current form holds, and an old consumer still sees what it saw before, so the preservation claim is unaffected. Latency rises "as the number of request/response messages is doubled": that is the cost of a mediator deployed as a separate endpoint, not of a module inside the provider's boundary, as Stripe's are |
| Another catalogue's refactoring uses the device in its own transition | The *Interface Refactoring Catalog*'s Segregate Commands from Queries, whose transition runs through a gateway or mediator (A; summarised). Via the catalogue-moves register, CM-81 |
| Aliases and forwarders | ES S19 cites Wright 2020, ch. 22 (R); the survey gives no detail, and this entry relies on nothing from it |
| A compatibility adapter is kept while a supported input, persisted format or downstream consumer crosses it | `simplify-project`, corpus guidance, assessed at ES §9.1 |
| A permanent compatibility boundary can remain in the target with its cost and contract | The existing-system specification (new synthesis) |
| The containment, form-resolution and owner-acceptance conditions, pinning on first use, the `yes` answer, the separating boundary effect, the extraction step and the requirement record and persisted-format exclusion | New synthesis from those sources, and the requirement-field pattern of `expand-migrate-contract`; no measured retrieval or application result |
| Retiring a carried form, or ceasing to give a published guarantee of one, drops it whoever has moved or is known; the owner's recorded decision is owed, and the removal condition says only when the form may be retired | New synthesis: the guide's Conditional fields rule and the spec's `dropped` disposition applied to this entry's bounded branch; no source quoted, no efficacy claim |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

The mechanism rests on first-hand reports from two organisations about their
own platforms (Stripe, Microsoft) and on two projects' published policies
(Kubernetes, Linux). None compares containment with another route, or
measures the upkeep it reports.

**Mining provenance.** Exact material used: the repository survey
`docs/research/existing-system-recomposition-a.md`, §2.2, §2.3, §4.1, §4.5,
§5 (introduction and row S19), §8.7, §9.1 and §10, the existing-system
specification `docs/specs/decomposition-existing-system.md` (Transition), and
the synthesis `docs/research/decomposition-synthesis-a.md` §8.2 row EK11.18.
Access here is survey-mediated, not a fresh primary-source read. No primary
text is quoted beyond the survey's short quotations, and no permission to
reproduce primary prose, code or figures is inferred from survey access.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-81,
from the *Interface Refactoring Catalog*'s full entries. The quotations are
the register's, which it checked against its saved source texts. The
catalogue is CC BY-ND, so its wording is quoted, not adapted. Its other names
for the move, Add Compatibility Gateway and Support Virtual Version, are
aliases; Add Tolerant Proxy is not, since a lookup by that name would lead to
the tolerant-precondition names of another entry. The register also lists
DDR's connection layer under CM-81. It is not carried here: the layer presents
the target interface over the monolith's old internals, so no consumer keeps
an old form. It is a temporary adapter under the existing-system path, as the
seed catalogue's EK11.10 disposition reads anti-corruption layers.

**Lifecycle/trial rationale.** Active after seed admission; untested because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported boundaries remain source evidence only.

**Admission record.** Author of revision 2:
`publication-scoping-compat-forms-k547`, under the repository owner's
commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`);
revision 1 by the commissioned seed session `seed-edge-interception-k183`
under the scope grant for the seed catalogue (`strategy-catalogue-k29`).
Admitter: the same session in each case.
Independence: **self-admitted** — author and admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form; the `yes` answer follows because the move applies only
where consumers outside the change rely on a form the target changes; a
permanent boundary that carries every published form keeps them all, so the
requirement field is scoped to the branch that stops offering one, whoever
is pinned to it. The freight-rate near miss tests the containment
condition (well-formedness), distinct from the contrast's upkeep condition
(quality). The evidence register holds the record.

**Revision record.** Substantive revision 2 is material and revises the
first admitted text, repeating full self-admission by
`publication-scoping-compat-forms-k547`, a commissioned maintenance leaf under
`catalogue-breadth-k20`: the requirement field is keyed on publication, not on
the consumer inventory, so retiring a carried form is a drop even after every
pinned consumer has moved or none is known, and a published form the boundary
does not carry is accounted there; the shared incidental-label disjunction is
replaced by the contract owner's decision for any still-published promise. The
routing rationale, contraindications, authority precondition, Application
steps 1 and 7, the Transition's removal condition, Contracts, the obligation
row, costs, falsifiers, recovery, positive case and contrast agree. Route,
question revision, aliases and relations are unchanged, and no source support
changes. Revision 1 was the first admitted text.
Consumers identify this text by its enclosing VCS commit or export digest. An
editorial change by `moves-transition-k197` merged the catalogue-moves
register's CM-81. It added three aliases and the catalogue's evidence,
recording two of its costs without adopting them. No claim changed.

Editorial evidence by `evolution-production-versions-k512` adds CE-21's
direct historical support and CE-22's persisted-decoding consistency evidence.
The earlier ES rows describe survey access; these direct reads do not add
independent source strands. Substantive revision 1, its admission and untested
standing remain. Scope, policy limits and old/new locator mapping:
`docs/catalogue-evidence/evolution-production-versions-k512.md` in the Grove
repository. No alias, route, application step or retirement rule changes.

Editorial CE-26 evidence by `evolution-legacy-mimic-k522` retains revision 1,
the existing admission and untested standing. It used the research register's
CE-26, §5.2 and MIO-S02 (§5.3), and freshly read Legacy Mimic's How It Works
and When to Use It; no quotation, code, figure or source wording is adapted.
The external record `docs/catalogue-evidence/evolution-legacy-mimic-k522.md`
maps earlier/current locators and records the consuming variant and permanent
external translation as contrasts, not additional containment evidence.

Editorial CE-37 evidence by `evolution-coarse-extraction-k515` retains revision
1, seed admission and untested exposure. Fresh public drafts above are read
alongside CE-37 and CAP-S02/06 (§5.3); summaries only, with no source wording,
code or figures adapted. Only Evidence and this provenance/revision note change.
`docs/catalogue-evidence/evolution-coarse-extraction-k515.md` maps locators and
records unsupported effects, form resolution and upkeep. All semantic fields,
aliases, routes, relations and checks remain.

**Agent premise.** The human-era premise is that each compatibility module is
code someone must write and maintain (Leach 2017, via ES). Hypothesis:
compatibility modules become cheaper to write, as ES §4.5 expects of format
and compatibility engineering generally, but the cost of reasoning over many
versions remains, for agents too (ES S19). Documented evidence: consumers'
calendars do not change with who writes the code (ES §8.7, R/M), so the
reason to contain rather than move consumers survives.

## Examples

**Invented positive case.** In the payroll export above, the provider pins
each customer's integration to the export shape it uses today, then moves the
four old shapes' handling out of the core into four modules at the export
boundary, one at a time, replaying each shape's recorded exports after each
move. The field split then lands in the core alone: the core writes pay and
allowance separately, and each module recombines them for its shape. The
owner records the boundary as permanent, with its upkeep counted each
quarter. Test that each old shape's recorded exports replay unchanged after
the split, before it merges. Retiring the oldest shape later, even once its
last customer has moved or none is known, would drop a published export shape,
so the owner's recorded decision comes first.

**Invented contrast.** An internal metrics service publishes its query format
to forty dashboards and reporting jobs owned by other teams, and changes the
format every few weeks as the metrics change. A boundary could translate every
old format, and the changes are pure reshapes, so each could be contained. But
a year in, the boundary would carry some twenty formats and every change would
update all twenty modules, while most dashboards' owners move within a release
or two when asked and only three unowned jobs never will. Unlike the near
miss's effect, this fails the upkeep condition: containment works and costs
more than moving the consumers who would move. Change each format with expand,
migrate, contract and a short stated window, and settle the three unowned jobs
under deprecation's requirement record. Retiring each old format, even after
every dashboard on it has moved, drops a published format, so its record
comes first.
