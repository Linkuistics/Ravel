---
id: link-to-related-data-instead-of-embedding-it
substantive-revision: 5
title: Link to related data instead of embedding it (extract information holder)
kind: redraw
entanglements: [shared-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [extract information holder, extract resource representation, provide information holder link]
conditional: [requirement, transition]
---

# Link to related data instead of embedding it

Adapted from candidate CM-43 of the catalogue-moves mining register
(`docs/research/catalogue-moves-a.md` in the Grove repository), which read
Stocker & Zimmermann's *Interface Refactoring Catalog* in full. That catalogue
is CC BY-ND, so this entry summarises it and quotes it briefly; it adapts none
of its wording. The cases below are invented. They are not executions or
results. Selection comes first: read the route, its preconditions and the near
miss before the application. The [guide](guide.md) owns the vocabulary,
questions and counter-move rules that this entry answers to.

An operation's response carries a copy of related data that another party
owns: a nested record of another entity, assembled from that entity's store.
The move gives the related data an address of its own, served by its owner,
and replaces the embedded copy with a link to it: an identifier or a locator
the caller can follow. The embedding operation stops knowing the related
data's representation; callers that need the data ask its owner, and still
read that representation, now as the owner publishes it.

Where the embedded copy stays in the response beside the link, the move keeps
every promise but has not yet removed the shared representation. Where the
embedded copy is removed from a response that was published, whoever read it
loses an outcome the contract promised, even when every known consumer is
inside the change, has moved to the link or none is known: the promise was
published whoever currently uses it. That branch proceeds only once its
[requirement change](#requirement-change) record is complete and carries the
owner's decision, and it earns no preservation credit even then: the removed
copy is a dropped outcome, and the callers who now read it from the owner are
served by a different element.

## Selection

**Entanglement.** A response embeds another entity's data, perhaps several
levels deep, so that callers get a rich result in one exchange. The embedding
operation reads the related entity's store and copies its representation into
its own. Every change to that representation, or to where it is stored,
changes the embedding operation and its published response, and the callers
that parse the embedded copy. Data that changes at different rates travels
together, so the response is as fresh, and as cacheable, as its most volatile
part. Callers that never use the related data receive it anyway.

### Route: shared-decision

**Choose when:** A named operation's response embeds data owned by another
party, so the embedding operation and its callers must know that data's
representation, and a change to it changes them; the embedded data has an
identity of its own, outside any invariant it must share with the embedding
response in one reading; the callers that need the related data can fetch it
from its owner within their latency and availability bounds; and the embedding
costs something, in reads of other stores, in releases forced by the related
data's changes, or in data most callers discard. Check
[the preconditions](#conditions), especially the own-identity condition and
the consult-the-owner condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The before-condition, the smells and the result are Stocker &
Zimmermann's Extract Information Holder, via the catalogue-moves register
(CM-43). Reading the embedded copy as a shared representation, and the
own-identity and consult-the-owner conditions, are our synthesis.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the `shared-decision` question asks whether all
affected parties can consult one runtime decision owner within the required
latency and availability bounds. The affected parties are the callers that
need the related data, and following the link is that consultation. The move
exists to make them consult the owner instead of reading a copy, so it needs
`yes`. Where the extra exchange breaks a caller's bound, the answer is `no`,
and the copy stays: keep the data embedded, or let each caller ask for it
(see [Relations](#relations)).
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** separates the delivery of the related data from the
embedding operation. Before, that operation owns delivering both its own data
and the copy of the related data. Afterwards, the related data's owner
delivers it at its own address, the embedding operation delivers only the
link, and each caller that needs the data owns following the link. A
responsibility under one owner is separated across parties, so the
current-unit regroup alternative is owed (see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `shared-decision`: a change to one entity's representation, or to where it
  is stored, forces a release of another operation whose response embeds a
  copy of it.
- `shared-decision`: one response carries data with different rates of
  change, so the whole response is regenerated or expires at the rate of its
  most volatile part.
- `shared-decision`: one operation reads the stores of several entities only
  to copy them into its response, and most of its callers use a few of the
  copied fields.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The embedded data has an identity of its own, and no invariant requires callers to read it together with the embedding response in one consistent state | Well-formedness | Name the related entity, its identifier and its owner. Name every rule that relates the embedded data to the rest of the response, such as a total over its parts. If callers need the two read at one instant, the data belongs to the embedding response; keep it embedded |
| The related data has, or can be given, an address served by its owner, returning the data the embedded copy carried | Well-formedness | Name the operation that returns the related data by its identifier. If none exists, creating it is enabling work before the link is published |
| The callers that need the related data can fetch it from its owner within their latency and availability bounds | Well-formedness | For each caller that reads the embedded copy, state its bound and the cost of one more exchange with the owner, and whether the owner's availability matches the embedding operation's. This is the route's `yes` answer; where a bound fails, the copy stays |
| Each caller that read the embedded copy gets from the owner data that is at least as fresh, and loses no consistency it relied on | Preservation | Compare what each caller read in the embedded copy with what it reads by following the link, including whether it relied on the copy being taken at the same moment as the rest of the response. This checks the callers known today; a same-moment consistency that the response's contract states is a published promise, dropped whoever has moved, and is recorded under the [requirement change](#requirement-change) |
| The embedding costs something: reads of other stores, releases forced by the related data's changes, freshness limited by its most volatile part, or data most callers discard | Quality | Count the releases caused by the related data's changes, the stores the embedding operation reads, and the share of callers that follow the link or read the copy. Where most or all callers need the related data, weigh the extra exchanges against what the link saves: the payload, reuse of a cached copy across responses, the embedding operation's assembly and the releases it is spared. The follow rate alone does not settle which costs more. An unsupported prediction makes this a probe candidate |
| Removing the embedded copy from a published response is authorised | Authority | Test the copy for publication from the response's own contract, not from the list of consumers known today. Where it was published and is to be removed, the operation's owner decides, even if every known consumer is inside the change, has moved to the link or none is known, and the [requirement change record](#requirement-change) is completed first. A copy never published needs only the finding |

**Contraindications and alternatives.** If most or all callers follow the
link, consider embedding the related data again (Stocker & Zimmermann's own
trade-off), and do so where the measured exchanges cost more than the caching
and assembly the link saves: that is the coarse delivery of
[coarsen a chatty interface](entry-coarsen-a-chatty-interface.md). This is a
quality comparison. A caller whose latency or availability bound the extra
exchange breaks is a different fact, the route's `no` answer. If callers
differ in whether they need the related data, let each caller ask for it in
its request instead of fixing the choice for all:
[let the caller name the response content](entry-let-the-caller-name-the-response-content.md).
If callers must read the related data consistently with the rest of the
response, keep it embedded. If the embedding operation and the related data's
owner change together for one reason and nothing else uses the owner, compare
regrouping them under one owner (the regroup in Relations). Those facts are
signals, and merging's whole predicate decides: at least one of its two-sided
tests met by a recorded observation or a stated scenario, the reason the units
were separated no longer holding, with no isolation, trust, scaling or
independent-ownership need keeping them apart, no other consumer depending on
them staying apart, and a merged unit that joins no larger coupled cluster.
That nothing else uses the owner bears on the consumer condition for the owner
alone, and changing together is one of those tests, not the reason. If the
embedding costs nothing measurable, leave
the design as it is.

**Near miss.** An invented invoicing API returns each invoice with its line
items nested inside it. The line items look like related data to move behind a
link, and several callers ignore them. But the invoice's total is the sum of
its lines, and callers check the two against each other. A caller that fetched
the lines after reading the total could see lines that no longer add up to it.
The lines share the invoice's invariant, so they fail the own-identity
condition. Keep them embedded; a caller that does not need them is a case for
letting each caller name the content it wants.

**Forces.** A link gives the related data one publisher of its
representation, removes the embedding operation from the parties that know it,
lets each part change, and be cached, at its own rate, and spares callers that
do not need it. Callers that read the related data still know its
representation. It costs every caller that does need it another exchange, a
dependency on the owner's availability, and a read that may see a newer state
than the embedding response. The embedding operation reads fewer stores. A
high share of callers following the link weighs toward embedding, against the
caching and assembly the link saves; it does not decide alone. (Stocker &
Zimmermann, Extract Information Holder, via the register's CM-43)

## Application

1. The designer lists the operation's callers, which of them read the embedded
   data, what each reads, and each one's latency and availability bound.
2. The designer names the related entity, its owner and its identifier, and
   confirms that no invariant ties it to the embedding response in one reading.
3. The owner serves the related data at its own address, if it does not
   already, returning what the embedded copy carried.
4. The embedding operation adds the link beside the embedded copy.
5. Callers that need the related data move one at a time to following the
   link; callers that do not need it drop their reading of the copy.
6. Where the copy was never published and no consumer still reads it, it is
   removed. Where the response was published, the copy stays until the
   requirement change record authorises its removal, even when every consumer
   is inside the change, has moved to the link or none is known; the inventory
   then says only when removal may happen.

**Transition (conditional field).** Consumers outside the change, known or
not, may read the embedded copy of a published response. Publish the link
beside it and change nothing else; Stocker &
Zimmermann mark the embedded data deprecated and remove it at an announced
time, under the lifetime guarantee given to clients. The response without the
link, and the response with both the copy and the link, are supported stopping
states, but only the removal of the copy separates the representation; while
the copy stays, the embedding operation still knows it. Consumers migrate one
at a time. The operation's owner removes the copy only after the requirement
change record is complete with the owner's decision and the consumer inventory
shows no consumer that still reads it. That condition says when the owner may remove the copy, never
whether a record is owed: removing a published element is a drop whoever has
moved. [Expand, migrate, contract](entry-expand-migrate-contract.md) owns that
sequence and its gate.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory when the embedded
copy was published and is to be removed from the response, or when a
consistency between the copy and the rest of the response, which the
response's contract states or a consumer outside the change relied on, is no
longer delivered. It is mandatory even when every known consumer is inside the
change, has moved to the link or none is known, since the promise was
published whoever currently uses it. Where the copy was never published, or it
stays offered, record that finding instead and leave the rest empty, element
by element: a retained copy exempts only what it still delivers, so a copy that
stays but loses a field, or its consistency with the rest of the response,
records that loss. Keep the record with the campaign's requirement record,
apart from the decomposition work, so that dropping data from a response does
not pass for a simplification.

- **Current promise:** the response's published contract, including the
  embedded data, its fields, and any consistency between it and the rest of
  the response that consumers observe or rely on.
- **Proposed revision:** the response with the link and without the copy,
  with the owner's operation named as where the data is now obtained, and the
  embedded copy and any same-reading consistency named as dropped.
- **Classification:** whether the embedded copy, and its consistency with the
  rest of the response, is a required user outcome, an external compatibility
  constraint, an incidental choice or a proposed revision, and the evidence.
  Calling a published copy incidental does not bypass its contract owner: any
  still-published element needs that owner's decision. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. An owed outcome that was never published still needs its
  accounting and its owner's approval for a drop.
- **Affected consumers:** each known consumer that reads the embedded copy,
  what it reads, and whether following the link within its bound meets that
  need; or the finding that none is known, which does not retract the promise.
- **Authorising owner:** the party who owns the embedding operation's
  published contract, and the recorded decision. The branch stays a proposal
  until that decision exists, whatever the inventory shows.
- **Alternatives that keep the promise:** keep the copy beside the link; let
  each caller ask for the related data in its request; or leave the design as
  it is. Register these as alternatives before the revision is chosen.

## Result

**Contracts.** The embedding operation returns its own data and a link to the
related data. The owner's operation returns the related data by its
identifier, under its own freshness and availability, and its representation
is now that operation's published contract. A caller that needs the
related data follows the link, and owns handling the owner being unavailable
or the data having changed since the embedding response. While the copy stays,
the embedding operation keeps its published contract. Where the copy was
removed, the requirement record names it and who authorised it.

**Preserved obligations.** Preserve the embedding operation's own data and
contract, the related data's content as its owner serves it, and every
published element it still offers.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Know the related data's representation | Removed from the embedding operation once the copy is removed. The owner publishes the representation as its operation's contract. Each caller that reads the related data keeps knowing it, now against the owner's contract rather than the copy | A change to the related representation, released without changing the embedding operation; the callers that read the changed fields still change, and are counted, not credited as isolated |
| Read the related data's store | Moved from the embedding operation to the owner's operation | The embedding operation's reads, before and after |
| Deliver the related data | Moved from the embedding operation to the owner's operation, for the data itself; the embedding response's own delivery of the copy is the last row's element, dropped where the copy was published | Each migrated caller reads, by following the link, what it read in the copy |
| Follow the link, and handle the owner's absence or a newer state | Introduced for each caller that needs the related data | Review of each migrated caller, with the owner unavailable and with the data changed between the two reads |
| Serve the related data at its own address | Introduced for the owner, where it had no such operation | The owner's operation, returning what the copy carried |
| The embedded copy, and its consistency with the rest of the response | Unchanged while the copy stays, and only the elements it still delivers. Where removed from a published response, dropped, on the owner's recorded authorisation, with no preservation credit, whoever has moved to the link | The requirement record and the owner's decision, taken from the response's publication and not from the consumer inventory; the inventory says only when removal may happen |

**Costs and failure modes.** Every caller that needs the related data pays
another exchange, and depends on the owner being available when it follows
the link. A caller can see related data newer than the response that linked
to it. A caller that reads the related data still changes when its
representation does; the move spares only the embedding operation and the
callers that never read it. If most callers follow the link, the move can
multiply exchanges to save a copy that nearly everyone wanted, unless caching
and the spared assembly repay them. A link to data that shares an invariant
with the response lets callers read the two out of step.

## Check and recovery

Check **preservation** by having each migrated caller read the related data
through the link and comparing it with the embedded copy taken at the same
moment; then make the owner unavailable, and change the data between the two
reads, and compare what each caller does. These are proposed checks, not
results.

Check **improvement** by releasing a change to the related data's
representation after the copy is removed, and confirming that the embedding
operation did not change, while listing the callers that read the changed
fields and did change; by counting the stores the embedding operation reads;
and by measuring the share of callers that follow the link together with the
exchanges' cost, net of cache reuse, against the assembly and transfer the
embedding cost. In the parcel case, a carrier-terms field renamed after the
copy is removed leaves the shipment operation unchanged and changes the
callers that show the terms; that is the expected result, not a falsifier.
Falsifiers are a change to the related representation that still changes the
embedding operation, a caller that relied on the copy's same-moment
consistency, a published copy removed on an empty or fully migrated inventory
without the record and the owner's decision, and measured exchanges that cost
more than the embedding did. A
high follow rate alone, with every caller within its bound and a cached
profile reused across many responses, falsifies nothing.

**Inverse/recovery.** While the copy stays, callers move back to it and
nothing else changes. After it is removed, embedding the related data again is
the inverse, and is a contract change for consumers that were told to follow
the link; Stocker & Zimmermann keep the link when they embed again, so callers
that follow it still work.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The embedding costs nothing measurable, or no caller can afford the extra exchange |
| `alternative-to` regroup | [Regroup the embedding operation with the related data's owner](entry-merge-units-that-change-together.md) | The two change together for one reason and nothing else uses the owner, which nominate the regroup for comparison; where that entry's whole predicate holds for them, both representations sit under one owner, which discharges the shared representation without a link, and these facts do not settle its reason, consumer or cluster conditions |
| `alternative-to` | [Let the caller name the response content](entry-let-the-caller-name-the-response-content.md) | Callers differ in whether they need the related data: each asks for it in its request, and the embedding operation keeps the dependency on the owner |
| `inverse-of` | [Embed the linked data again: coarsen a chatty interface](entry-coarsen-a-chatty-interface.md) | Most or all callers follow the link, which Stocker & Zimmermann's trade-off offers as a reason to consider embedding, and the measured exchanges cost more than the caching and assembly the link saves; a contract change for consumers that were told to follow it |
| `composes-with` | [Expand, migrate, contract](entry-expand-migrate-contract.md) | The copy is published, so consumers outside the change may read it, known or not: the link is the expand step, and removing the copy is the contract step, with its owner and gate |

## Evidence

**Origin.** Adapted from the *Interface Refactoring Catalog*'s Extract
Information Holder, via the catalogue-moves register's CM-43. The routing
predicate, preconditions, near miss, cases and field structure are our
synthesis. They are not quotations or claims that the cited authors endorsed
this entry. No source code, diagram or long passage is reproduced, and the
source's wording is not adapted.

| Claim | Support and limits |
|---|---|
| A response that embeds related, nested data is a condition worth changing, by moving the related data behind a link | Stocker & Zimmermann's before-condition: "An API operation returns multiple related, possibly deeply nested data structures to provide clients with a rich dataset in a single response.", with the smells "Data lifetime mismatches", "God endpoint" and "Overfetching" (Extract Information Holder). Via the catalogue-moves register, CM-43 (A: the authors' assertion) |
| The embedding operation reads fewer stores afterwards | Stocker & Zimmermann's result: "the first resource now accesses fewer repositories to assemble the response message." Via the register, CM-43 (A) |
| Embedding again is the stated inverse, and is to be considered when most callers follow the link | "The inverse API refactoring is Inline Information Holder."; and the trade-off "If most or all client calls follow the given Linked Information Holder, consider embedding the target element in the original representation again". Via the register, CM-43 (A). Supports the quality precondition, the contraindication and the `inverse-of` row as a reason to weigh embedding, not as a cost verdict: the source says "consider", and the weighing by payload, cache reuse and assembly is our synthesis |
| The embedded element is deprecated and removed at an announced time | Stocker & Zimmermann's transition, which the register summarises (CM-43); no quotation. Supports the Transition field |
| Reading the embedded copy as a representation that several parties must know, and the consult-the-owner condition | Our synthesis. The source's smells name lifetime, size and over-fetching, not a shared representation. The move removes the embedding operation from those parties; callers that read the data remain, against the owner's contract. The source's result supports only fewer repository reads, not isolation of every consumer |
| What makes data costly to expose across a boundary is named as its size, how often it is read, and whether it changes | Service Cutter's two communication criteria. CC-13 Network Traffic Similarity: "Small and less frequently accessed nanoentities are better suited to be shared between services." CC-10 Mutability: "Immutable information is much simpler to manage in a distributed system than mutable objects." (thesis §4.2, §9.4.2; full access). Via the catalogue-forces register, CF-42 (A; the register reports that the tool never implemented these two: "we only implemented 14 out of 16 identified coupling criteria"). Supports two terms of the quality precondition's cost: the payload, by CC-13's size, and freshness limited by the response's most volatile part, by CC-10, where the embedded related data is the part that changes. Our reading, for which cases: the criteria speak of any data in a published language, and bear on this entry only where a response embeds data another party owns. Where the related data is the stable part, as in this entry's positive case, CC-10 gives no reason to move it, though the second signal's differing rates still hold. CC-13's access frequency is a rate of reading; it is not the precondition's share of callers that read the copy, and it supports nothing there. **Recorded, not adopted:** size and access frequency as the observation that decides between embedding and linking, which the register proposes. The criteria rank data for exposure at all: "Both criteria of type communication do not describe which nanoentities should or should not be modeled in the same service, but which nanoentities are more suitable for being exposed as published language". They do not say how exposed data is delivered, and they state no threshold. Read against this entry, a high share of callers reading the data weighs toward embedding, where CC-13 counts frequent access against sharing at all; so the criterion cannot settle the choice, and the precondition's measured comparison stays |
| The own-identity condition, the same-moment consistency in the preservation condition, and the requirement branch, keyed on publication of the copy and not on the consumer inventory | New synthesis, applying the requirement-field pattern settled by `seed-contract-weakening-k142`, and the guide's Conditional fields rule that an outcome a provider stops delivering is dropped even when every known consumer's need survives |
| The routing answer, boundary effect and near miss | New synthesis |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**Kinds considered.** The register proposed `dependency-tangle` as primary,
since the embedding operation depends on the stores of the data it embeds, and
`shared-decision` as secondary. This entry routes only `shared-decision`. The
dependency on other stores is fan-out, not a cycle, and it follows from the
embedded representation; the `dependency-tangle` question would not
discriminate between the move and its inverse, while the `shared-decision`
question does. A reader who classifies the instance as `dependency-tangle`
keeps that rationale and reaches this entry by key. Over-fetching, the third
smell, has no vocabulary key (the register's §3.13); here it is a force and a
signal's example, not a route.

**What the source preserves.** Stocker & Zimmermann's API refactorings keep
the "feature set and semantics" but "can affect the API behavior as observed by
clients" (catalogue-moves register §8.1). This entry's preservation condition
is its own, and is narrower: a caller that relied on the copy's consistency
with the rest of the response loses it, which the requirement branch records.
Service Cutter's communication criteria judge what suits exposure and preserve
nothing.

**Mining provenance.** Exact material used: the catalogue-moves register
`docs/research/catalogue-moves-a.md`, CM-43, §1 (access and licences), §4
(inverse pairs) and §8.1. Access was full for the *Interface Refactoring
Catalog*, through the register; the quotations are the register's, which it
checked against its saved source texts. The catalogue's aliases Share Load and
Split Load name the move by load, a driver this entry does not route on, and
stay evidence. Stocker & Zimmermann name Context Mapper's AR-1 and AR-6 as
the model-level counterparts of the extract and inline pair (register CM-43).
Those are evidence in
[shrink a unit to its true invariants](entry-shrink-a-unit-to-its-true-invariants.md)
and [one consistency unit per invariant](entry-one-consistency-unit-per-invariant.md),
whose split and merge are driven by an invariant, not by a representation.

The catalogue-forces merge used `docs/research/catalogue-forces-a.md` CF-42
and §1 (access and licences). Its access was full for the Service Cutter
thesis. The quotations are the register's, which it checked against its saved
source texts. The thesis is summarise-only and the tool's criteria data is
Apache 2.0; nothing here adapts either wording. The register files CF-42
under `caller-obligation`, secondary `over-split`; no route is added, and the
source itself says the criteria do not decide what belongs in one service. The
criterion names gave no alias: they name what suits data for exposure, not
this move.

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
`shared-decision` answers `yes`, because the move makes the callers consult
the related data's owner, which needs that fact; a caller whose bound fails is
outside the route. The obligation to know the representation leaves the
embedding operation only, and stays with each caller that reads the data. The
follow rate is a quality consideration, kept apart from the bound.
The Boundary effect separates the delivery of the related data, and the typed
regroup alternative is present. The `requirement` field is triggered on the
branch that removes the copy from a published response, and is present,
scoped to that branch. The invoice near miss tests the own-identity
(well-formedness) condition. That is a different fact from the contrast, which
tests whether the embedding costs anything (quality). The evidence register
holds the record. Author and admitter of revision 5: the maintenance session `merge-imperative-b-k579`, a child of `merge-inverse-whole-predicate-k242`, acting under the repository owner's commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf, self-admitted in the same way.

**Revision record.** Substantive revision 2. The review
`caller-obligation-new-moves-k210` found that revision 1 credited knowledge of
the related representation to its owner alone, though callers that read the
data still know it (F1), and that it turned the source's advice to consider
embedding when most callers follow the link into a cost verdict (F4).
Revision 2 keeps the consuming callers in the obligation accounting and the
improvement check, and makes the follow rate a reason to weigh embedding by
measured cost, apart from the consult-the-owner bound. The mechanism, route,
routing answer and near miss are unchanged. Revision 1 had no recorded
application, so no exposure is carried. Consumers identify this text by its
enclosing VCS commit or export digest. An editorial change by
`forces-caller-obligation-k266` merged the catalogue-forces register's CF-42
as evidence for two terms of the quality precondition's cost, the payload
and freshness, with no alias or route, recording size and access frequency as a deciding
observation not adopted. No claim changed.

**Revision 3.** Substantive revision 3, by `publication-scoping-interface-elements-b-k549`, keys the requirement change on publication of the embedded copy, not on whether every consumer is inside the change; it holds even when every known consumer has moved to the link or none is known. The incidental-label sentence is replaced by the contract owner's decision for any still-published element, and the introduction, the preservation and Authority preconditions, Application step 6, the Transition, the obligation rows, a falsifier, an Expand, migrate, contract condition and the positive case state the same test. Routes, aliases, relation targets and sources are unchanged; no quotation was added.

**Revision 4.** Substantive revision 4, by `publication-scoping-interface-elements-b-k564`, integrating review `publication-scoping-interface-elements-b-k563` (F1): the introduction no longer says the removed copy earns no preservation credit only until its record is complete. The branch proceeds only on the completed record and the owner's decision, and the removed copy is a dropped outcome with no preservation credit even then, as the obligation row already said. Routes, aliases, relation targets and sources are unchanged; no quotation was added.

**Revision 5.** Substantive revision 5, by `merge-imperative-b-k579` under `merge-inverse-whole-predicate-k242` (classification record `docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material: the contraindication said that where the embedding operation and the related data's owner change together for one reason and nothing else uses the owner, the answer is to regroup them under one owner, and the typed regroup row said to put both representations under one owner, each on two facts with no hand-over. The contraindication now compares the regroup, takes those facts as signals, lists that entry's whole predicate and says that nothing else using the owner bears on the consumer condition for the owner alone and that changing together is one of its tests, not the reason; the row keeps its nominating facts and hands the choice to that predicate. The Boundary effect's owed regroup was read and left. The routes, preconditions, near miss and other relations were read and left, and no quotation was added. Revision 4 had no recorded application, so no exposure is carried.

**Agent premise.** The human-era premise is that following a link costs a
client's developer code and the user a round trip, which argues for
embedding. An agent writes the link-following code cheaply, but the exchange,
the owner's availability and the newer state remain. An agent reading a
response may also rely on the embedded copy's details more readily, which
would make the shared representation costlier to change. Both are hypotheses
for the trials. The own-identity condition is semantic, and does not change
with who writes the caller.

## Examples

**Invented positive case.** An invented parcel-tracking API returns each
shipment with the carrier's full profile nested inside it: contact details,
service levels and terms, copied from the carrier registry. The profile
changes a few times a year; shipments change by the minute. Each change to the
profile's format has forced a release of the shipment operation, and most
callers read only the carrier's name. The registry serves each carrier at its
own address; the shipment response adds a link beside the profile, marks the
profile deprecated and announces its removal. Callers that show the terms move
to the link and cache the carrier by its own rate of change. When the
inventory shows no reader of the copy and the requirement record carries the
owner's decision to drop the published profile, the owner removes it. An empty
inventory alone would not authorise it: the profile was published to whoever
uses it.

**Invented contrast.** A thermostat's status response embeds the name of the
room it is in, copied from the building registry. Every caller shows that name
beside the temperature, the name is two words, and its format has not changed
in years. A link would add an exchange to every call and spare nothing. This tests the quality condition
rather than the near miss's own-identity fact. Leave it as it is.
