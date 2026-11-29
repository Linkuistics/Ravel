---
id: let-the-caller-name-the-response-content
substantive-revision: 2
title: Let the caller name the response content (wish list, wish template)
kind: re-conception
entanglements: [caller-obligation]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [wish list, add wish list, wish template, add wish template, support response shaping and expansion, introduce payload feature toggle]
conditional: [transition]
---

# Let the caller name the response content

Adapted from candidate CM-40 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository), which read
Stocker & Zimmermann's *Interface Refactoring Catalog* in full. That catalogue
is CC BY-ND, so this entry summarises it and quotes it briefly; it adapts none
of its wording. The cases below are invented. They are not executions or
results. Selection comes first: read the route, its preconditions and the near
miss before the application. The [guide](guide.md) owns the vocabulary,
questions and counter-move rules that this entry answers to.

An operation returns one fixed content to every caller, though its callers
need different parts of the data it can provide. The move adds an optional
request parameter through which each caller names the elements it wants,
including related data the operation can fetch on its behalf, and the
supplier returns those. A request that names nothing gets the current
response. The mechanism has two deliveries. **A wish list** is a flat set of
element names. **A wish template** mirrors the response's structure, so a
caller can mark what it wants at any depth; its query language is best taken
from an existing one rather than invented.

## Selection

**Entanglement.** An operation's response fits some callers and not others.
Callers that need more than it returns assemble the rest themselves: they
follow links or call further operations for each result, hold what they have
fetched between calls, and handle a follow-up that fails. Several callers each
do this for their own mix of data. Callers that need less receive the whole
response and discard most of it; that adds to the cost, but on its own it is
not this entanglement. A single fixed shape cannot fit them all,
and a coarse operation per caller's task would multiply the supplier's
operations.

### Route: caller-obligation

**Choose when:** Named callers of one operation need different selections of
the data the supplier can provide; at least one named caller needs more than
the response returns and assembles it through follow-up calls to the
supplier, sequencing them and holding intermediate results; each caller knows
before its call which elements it wants; selecting an element changes only
whether it is present, never its meaning or value; and the follow-up calls
cost something, with any discarded data an added cost. Callers that only
discard data, none following up, do not meet this predicate. Check
[the preconditions](#conditions), especially the decided-in-advance condition
and the same-meaning condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The before-condition, the smells, the mechanism and its default are
Stocker & Zimmermann's Add Wish List and Add Wish Template, via the
catalogue-moves register (CM-40). The follow-up series as a caller obligation,
and the same-meaning condition, are our synthesis.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `caller-obligation` question asks whether callers
duplicate an execution or recovery protocol. When several callers each follow
up the same response with their own series of calls, and recover from a
series left half done, they duplicate an execution protocol, which gives
`yes`. A single caller that pays for its own follow-up series duplicates
nothing, which gives `no`. The move applies in both cases. Discarded data
never supplies either answer: a design whose callers only discard data has no
follow-up series, is outside the predicate, and is not routed here.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the choice of the response's content from the
supplier. Before, the supplier alone fixes what the response holds, and each
caller that needs more assembles it. Afterwards, the supplier owns what it
offers, the default and the assembly of every offered selection; each caller
that names a selection owns that choice for its own requests. A responsibility
under one owner is separated across two, so the current-unit regroup
alternative is owed (see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `caller-obligation`: several callers each follow one operation's response
  with their own series of calls for related data, holding the first result
  while they fetch the rest.
- `caller-obligation`: an operation has grown, or is asked to grow, a variant
  per caller that differs only in which fields or related records it returns.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Each caller knows before its call which elements it wants | Well-formedness | For each follow-up call, name what decides it. If a caller chooses what to fetch next from what the first response says, the series is its protocol; keep it, or state its order ([State environment assumptions](entry-state-environment-assumptions.md)) |
| Selecting an element changes only whether it is present, never its meaning or value | Well-formedness | Write each offered element's meaning once, and check that it is the same in every selection. If callers want the same element computed differently, that is a parameter of the computation or another operation, not a selection |
| A request that names nothing gets exactly the current response | Preservation | Compare the response with no selection, before and after, for the requests callers make today. Stocker & Zimmermann make the parameter optional for this reason |
| Every access rule that governs an element in a separate call governs it in every selection | Preservation | For each element, including related data fetched on the caller's behalf, name the rule that decided who may read it, and check it in the combined response. Stocker & Zimmermann warn that security measures may need adjusting |
| The callers' needs differ enough, and the follow-up calls, with any discarded data added, cost enough, to pay for a published choice | Quality | Count the distinct selections callers need, the follow-up calls they make and the share of each response they discard. If all callers need the same content, one fixed shape serves them. If no caller makes a follow-up call, the predicate fails before this condition is weighed. An unsupported prediction makes this a probe candidate |
| Publishing the parameter, and every offered element, is authorised | Authority | Each offered element and each combination becomes a published promise the supplier must keep. The supplier's owner decides which elements are offered, how deep a template may reach, and for how long |

**Contraindications and alternatives.** If all callers need the same content,
publish one fixed shape instead:
[coarsen a chatty interface](entry-coarsen-a-chatty-interface.md) for a
series every caller makes, or leave the design as it is. If the related data
is owned elsewhere and few callers need it, a link keeps the operation free of
the owner's store:
[link to related data instead of embedding it](entry-link-to-related-data-instead-of-embedding-it.md).
If callers need the same content computed differently, such as in another
order or with another strategy, that is a choice of how, not what:
[open the implementation](entry-open-the-implementation.md). If a caller
decides what to fetch next from what it has just read, keep its series. If an
operation already returns every field and callers read different subsets but
none follows up, the only cost is discarded data: over-fetching alone has no
vocabulary key (register §3.13, data parsimony), so it is a force for whoever
weighs the design, not a route to this entry. If one
caller, or a few under one owner, needs a different shape, regroup that
caller's assembly with the supplier rather than publish a choice for
everyone. Offer few elements: Stocker & Zimmermann warn that "Too many
optional parameters can lead to difficult-to-use APIs, impeding learnability".

**Near miss.** Three callers of an invented exchange-rate service each adjust
its prices after the call: one rounds to whole units, one to cents, one
converts to a second currency. It looks like each caller wants a different response, which
a selection parameter could serve. But the callers want the same element with
different values, not different elements. That fails the same-meaning
condition. A rounding or currency argument is a parameter of the computation,
not a selection among elements.

**Forces.** One operation serves callers with different needs, without an
operation per task and without follow-up series in each caller. The supplier
must assemble every offered combination, keep each element selectable, check
access per element, and bear requests that reach deep into related data;
where a wished-for element lives in another endpoint, the operation now
depends on it. Callers must know what they want before they ask. (Stocker &
Zimmermann, Add Wish List and Add Wish Template, via the register's CM-40)

## Application

1. The designer lists the operation's callers, what each reads from its
   response, and each follow-up call it makes and what decides it.
2. The designer confirms that each caller's selection is known before its
   call, and that every candidate element means the same in every selection.
3. The supplier names the elements it offers, the related data it will fetch
   on a caller's behalf, and the access rule for each.
4. The supplier adds the optional selection parameter, a wish list or a
   template, with no selection returning the current response. A template
   uses an existing query language where one fits.
5. Callers move one at a time: each names its selection and drops its
   follow-up series, or stops discarding data it did not need.
6. Callers that name nothing stay on the current response and are not
   changed.

**Transition (conditional field).** The operation is published, and callers
outside the change rely on its current response. Add the parameter as
optional, so that a request without it gets the current response, which
Stocker & Zimmermann do "to preserve the original behavior for clients that
omit the Wish List". The operation without the parameter and the operation
with it are both supported stopping states. Each caller migrates when its
owner names a selection. Nothing is retired, so no requirement record is
needed. Withdrawing an offered element later is a contract change for the
callers that name it. A wish list can later become a wish template by the
same route (Stocker & Zimmermann's "graduated" list).

## Result

**Contracts.** A request with no selection gets the current response. A
request with a selection gets the named elements, each with the meaning it has
in every selection, and only those the caller may read. The supplier owns
assembling every offered selection, the related data it fetches on a caller's
behalf, and the list of offered elements. A caller that names a selection owns
that choice for its requests.

**Preserved obligations.** Preserve the current response for requests with no
selection, each element's meaning, and every access rule, in every selection.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Assemble the related data a caller needs | Moved from each migrated caller's follow-up series into the supplier's assembly of the selection | The selection's content against what the caller's series assembled, from the same state |
| Recover from a follow-up series left half done | Removed from each migrated caller; the supplier states the outcome when a related element cannot be fetched | Failure injected at each related fetch, before and after |
| Choose the response's content | Moved, for each caller that names a selection, from the supplier's fixed shape to the caller; unchanged for the default | Review of each caller's selection against what it reads |
| Enforce each element's access rule in every combination | Introduced for the supplier | Requests for each element, alone and combined, by callers with and without access |
| Keep each offered element selectable and its meaning fixed | Introduced for the supplier | The list of offered elements and their meanings |
| Know the selection before the call | Introduced for each caller that names one | Review of each migrated caller |

**Costs and failure modes.** The supplier implements and tests a family of
selections instead of one response, and each added element widens what it
must keep. A deep template can make one request cost as much as many; the
source warns that such requests "can put a strain on your infrastructure". A
selection that reaches into another endpoint's data makes the supplier depend
on that endpoint. A caller can fetch more in one call than it could before, so
an access rule checked only per operation leaks. A home-grown query language
becomes a product the supplier maintains.

## Check and recovery

Check **preservation** by comparing the response with no selection, before
and after, for today's requests; by comparing each migrated caller's selection
with what its follow-up series assembled from the same state; and by
requesting each element, alone and combined, as callers with and without
access to it. These are proposed checks, not results.

Check **improvement** by counting the follow-up calls left among migrated
callers, which should be none, and the share of each response they discard,
and by counting the supplier's per-caller variants, which should not grow.
Falsifiers are a selection whose element differs from the same element in
another selection, a caller that still follows up the response, a combination
that returns data a caller could not read separately, and a request cost that
grows beyond what the follow-up series cost.

**Inverse/recovery.** Before any caller names a selection, removing the
parameter restores the baseline. A caller moves back to the default response
and its follow-up series at any time. Once callers depend on the parameter,
splitting the operation into one operation per content shape undoes it, which
Stocker & Zimmermann name as the inverse ("Split Operation could be used to
undo this refactoring"); that is a contract change for those callers.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | Callers' needs do not differ, or the follow-up calls and discarded data cost nothing measurable |
| `alternative-to` regroup | Regroup the caller whose content needs differ with the supplier (unlinked) | One caller, or a few under one owner, needs another shape: put that caller's assembly and the supplier under one owner, who shapes the response internally; compare with a published choice |
| `alternative-to` | [Coarsen a chatty interface](entry-coarsen-a-chatty-interface.md) | All callers perform the same task and need the same content: one fixed coarse shape serves them without a published choice |
| `alternative-to` | [Link to related data instead of embedding it](entry-link-to-related-data-instead-of-embedding-it.md) | The related data is owned elsewhere and few callers need it: a link keeps the supplier free of the owner's store, at one exchange for each caller that follows it |
| `alternative-to` | [Open the implementation](entry-open-the-implementation.md) | Callers need the same content obtained differently, a choice of how rather than what |
| `inverse-of` | [Split the operation by content shape](entry-split-an-operation-on-its-dispatch-flag.md) (Stocker & Zimmermann's Split Operation) | Callers' selections settle into a few stable shapes, or the family of selections costs more than separate operations, and that entry's predicate holds for the selection parameter, including a caller that fixes its selection at its call; a contract change once callers name selections |

## Evidence

**Origin.** Adapted from the *Interface Refactoring Catalog*'s Add Wish List
and Add Wish Template, via the catalogue-moves register's CM-40. The routing
predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced, and the
source's wording is not adapted.

| Claim | Support and limits |
|---|---|
| Callers that want different parts of a response are a condition worth changing, by letting each name the elements it wants | Stocker & Zimmermann's before-condition: "Not all API clients are interested in the same Data Elements that can be retrieved, and both clients and providers want to reduce unnecessarily transmitted and processed data.", with the smells over-fetching, under-fetching and "API does not get to the POINT"; mechanism: "Add a set-valued request parameter that allows clients to enumerate the desired Data Elements."; result: "The Wish List in the operation signature lets clients specify certain Data Elements they are interested in. The provider then tailors the response to the client's wishes." (Add Wish List). Via the catalogue-moves register, CM-40 (A: the authors' assertion) |
| The parameter is optional, and no selection keeps the current response | "to preserve the original behavior for clients that omit the Wish List" (Add Wish List). Via the register, CM-40 (A). Supports the preservation precondition and the Transition field |
| The wish template is a later delivery of the same mechanism, and existing query languages are preferred to a home-grown one | "A Wish List can be evolved and graduated into such a Wish Template with the Add Wish Template refactoring."; "do not become a middleware provider/vendor but use existing languages and engines such as GraphQL"; "Complex requests with deep nesting can put a strain on your infrastructure." (Add Wish Template). Via the register, CM-40 (A) |
| A selection reaching into another endpoint creates a dependency, and access rules may need adjusting | "the API implementation is now depending on that other endpoint"; security measures "might have to be adjusted because customers might retrieve more data in a single call than before" (Add Wish List). Via the register, CM-40 (A). Supports the access-rule precondition and the costs |
| Too many optional parameters make an interface hard to learn | "Too many optional parameters can lead to difficult-to-use APIs, impeding learnability" (Add Wish List). Via the register, CM-40 (A). Supports the quality and authority preconditions |
| Splitting the operation undoes the move | "Split Operation could be used to undo this refactoring" (Add Wish List). Via the register, CM-40 and §4 (A). Supports the `inverse-of` row, linked to `split-an-operation-on-its-dispatch-flag`, which admitted Split Operation (the register's CM-11) |
| Reading the follow-up series as a duplicated execution protocol, the predicate's requirement of a caller that follows up, the decided-in-advance and same-meaning conditions, and the distinctions from coarsening and opening the implementation | Our synthesis. The source names under-fetching as a smell, not a caller protocol, and names over-fetching beside it; this entry routes only the first |
| The routing answer, boundary effect and near miss | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Distinctions.** [Coarsen a chatty interface](entry-coarsen-a-chatty-interface.md)
fixes one coarse shape per task, and its contraindication says that shape is
awkward for callers with other tasks; this entry is for exactly those callers,
whose needs differ. [Open the implementation](entry-open-the-implementation.md)
lets a client choose how the supplier computes the same results; this entry
lets a caller choose which results it receives, each with a fixed meaning,
which that entry's near miss sends elsewhere. The over-fetching half of the
source's smell has no vocabulary key (register §3.13, data parsimony); here it
is a force and an added cost in the quality condition, not a route. The
predicate requires a caller that follows up the response, so over-fetching
alone does not select this entry.

**What the source preserves.** Stocker & Zimmermann's API refactorings keep
the "feature set and semantics" but "can affect the API behavior as observed by
clients" (catalogue-moves register §8.1). This entry's preservation conditions
are its own: the default response unchanged, each element's meaning fixed, and
every access rule kept in every combination.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-40, §1 (access and licences), §4
(inverse pairs), §3.13 and §8.1. Access was full for the *Interface
Refactoring Catalog*, through the register; the quotations are the register's,
which it checked against its saved source texts. The source's own aliases
denote the mechanism and are kept as aliases.

**Lifecycle/trial rationale.** Active after mining admission. Untested,
because no actual application of this entry has been recorded. Known uses of
this exact entry: none. The source's sample applications remain source
evidence only.

**Admission record.** Author of revision 1: the commissioned admission
session `caller-obligation-new-moves-k209`. Author and admitter of revision 2:
the integration session `caller-obligation-new-moves-k211`, acting under the
repository owner's commission for the catalogue's admission leaves
(`catalogue-breadth-k20`). Independence: **self-admitted** — the review
`caller-obligation-new-moves-k210` read revision 1, and revision 2 was
authored and admitted by one session, so admission supplies no independent
support. Rationale: the full entry was read against the entry form.
`caller-obligation` answers `either`, because the predicate admits several
callers repeating follow-up series (`yes`) and a single caller making its own
series (`no`). The positive predicate was checked against pure over-fetching:
one operation returning every field, callers reading different subsets, none
following up, fails the at-least-one-caller clause, so the unmapped concern is
not routed. The Boundary effect separates the choice of content, and
the typed regroup alternative is present. No branch drops a published promise,
so no requirement field is declared. The exchange-rate near miss tests the
same-meaning (well-formedness) condition. That is a different fact from the
contrast, which tests whether callers' needs differ at all (quality). The
evidence register holds the record.

**Revision record.** Substantive revision 2. The review
`caller-obligation-new-moves-k210` found that revision 1's predicate admitted
pure over-fetching, since its clause on callers that need more could hold of
no caller and its cost clause accepted discarded data alone, although the entry declared that
concern unmapped (F3). Revision 2 requires at least one caller that follows up
the response, makes discarded data an added cost only, and states the
over-fetching case outside the route. The mechanism, routing answer, near miss
and checks are otherwise unchanged. Revision 1 had no recorded application, so
no exposure is carried. Consumers identify this text by its enclosing VCS
commit or export digest. An editorial change by
`variation-operation-flags-k233` linked the now-admitted
split-an-operation-on-its-dispatch-flag entry (the register's CM-11) as the
`inverse-of` row's target, whose condition now names that entry's predicate,
which linking the row already imports; no claim changed.

**Agent premise.** The human-era premise is that writing a follow-up series
in each caller costs developer effort, and that learning a selection syntax
costs it too. An agent writes either cheaply, but the follow-up exchanges and
the half-done handling remain, and a wide selection syntax leaves an agent
more ways to ask for the wrong thing. Whether a stated selection reduces an
agent's errors in callers is a hypothesis for the trials. The same-meaning
condition is semantic, and does not change with who writes the caller.

## Examples

**Invented positive case.** An invented library-catalogue API returns each
book's bibliographic record. The mobile app shows only the title and cover
and discards the rest; the branch kiosk shows the title and each branch's
copies, which it gets by calling the availability operation once per book and
merging the answers; the reading-list tool wants the record and the reviews.
The catalogue adds an optional field list, with availability and reviews
offered as related elements under the same access rules as their own
operations. A request with no list gets the record as before. The kiosk names
title and availability and drops its per-book series; the app names title and
cover.

**Invented contrast.** An internal inventory report calls a stock operation
whose four fields every caller reads, and no caller makes a follow-up call. A
selection parameter would add a published choice and remove no work. This
tests the quality condition rather than the near miss's same-meaning fact.
Leave it as it is.
