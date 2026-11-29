---
id: coarsen-a-chatty-interface
substantive-revision: 4
title: Coarsen a chatty interface (coarse operation, remote facade, batch)
kind: redraw
entanglements: [caller-obligation]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [remote facade, session facade, batch the calls, bundle requests, inline information holder, inline resource representation, embed entity]
conditional: [requirement, transition]
---

# Coarsen a chatty interface

Adapted from row C49 of the combined decomposition-moves survey (DM:
`docs/research/decomposition-moves.md` in the Grove repository), which the
synthesis carries as row EK5.7. The cases below are invented. They are not
executions or results. Selection comes first: read the route for your tag, its
preconditions and the near miss before the application. The [guide](guide.md)
owns the vocabulary, questions and counter-move rules that this entry answers
to.

The mechanism has two deliveries. **A coarse operation** (or a remote facade in
front of fine-grained parts) completes a caller's whole task in one call, so
the supplier sequences the steps and holds their intermediate state. **A
batch** carries many items of the same operation in one call, so the caller
still decides what to do but pays for one exchange. Both let one interaction
carry what a caller-sequenced series of interactions carried.

Where the fine-grained operations stay available and the states they expose
stay observable, the move keeps every promise. Where a published fine-grained
operation is to be retired, or an intermediate state a published series exposed
stops being observable, the promise to consumers is dropped, whoever currently
calls the operation or observes the state. That branch earns no preservation
credit, and its [requirement change](#requirement-change) record must be
complete before the move is applied there.

## Selection

**Entanglement.** A supplier offers only small operations, so a caller
completes one task through a series of calls: fetch this, then that, then
update, then confirm. The caller sequences the steps, holds the intermediate
state between them, and handles a failure partway through. Several callers
that perform the same task each do this, in slightly different ways. Across a
network, each step also costs a round trip. Checking any caller means checking
its sequence and its handling of a series left half done.

### Route: caller-obligation

**Choose when:** Named callers complete one task through a series of calls to
one supplier, sequencing the steps and holding intermediate state between them;
the caller's decisions between the calls can be made from what it knows before
the first call, so the supplier could make them; the exchanges are caused by
sequencing or per-call overhead rather than by a decision or invariant shared
between units; and the exchanges cost something, in round trips or in
sequencing code repeated across callers. Check [the preconditions](#conditions),
especially the decided-in-advance condition and the cause-of-exchanges
condition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), mechanism
claim. The chatty interface and the coarse facade are Lewis & Fowler's and the
Core J2EE Patterns' via DM C49. The transfer of sequencing and intermediate
state to the caller, and the cause-of-exchanges condition, are DM-B's
deduction, which DM §4.7 upgrades for machine cost only.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the `caller-obligation` question asks whether callers
duplicate an execution or recovery protocol. When several callers each
sequence the same series and recover from it half done, they duplicate an
execution protocol, which gives `yes`. A single caller that pays round trips for
a series pays the cost without duplicating anything, which can give `no`. The
move applies in both cases.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. Each caller currently owns its copy of the
sequence and its intermediate state. Afterwards, the supplier's coarse
operation or facade owns the sequence for that task, and each fine-grained
part keeps its own responsibility. A responsibility that several callers held
separately comes under one owner, and nothing now under one owner is
separated, so the current-unit regroup counter-move is not owed. Regrouping
remains the alternative when the exchanges come from a shared decision or
invariant (see [Relations](#relations)).

<a id="conditions"></a>
### Conditions and route scope

Conditions below apply to the one route.

**Signals:**

- `caller-obligation`: several callers contain the same series of calls to one
  supplier, each holding the same intermediate values between calls and each
  with its own handling of a series that fails partway.
- `caller-obligation`: a trace of one user request shows many small calls to
  one remote supplier, and their round trips dominate the request's time.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The caller's decisions between the calls can be made from what it knows before the first call | Well-formedness | For each decision between calls, name the information it uses. If a decision needs something the caller learns only between calls, such as a person's choice or another service's answer, the series is a protocol the caller must drive; state its order instead ([State environment assumptions](entry-state-environment-assumptions.md)) |
| The exchanges are caused by sequencing or per-call overhead, not by a decision or invariant that the units share | Well-formedness | Name the obligation that causes each exchange (DM-B). If units exchange because one invariant or decision spans them, a coarser call hides the symptom; regroup them instead |
| The coarse operation or batch has the series' result and effect, and a defined outcome when a step fails | Preservation | Compare the result and state after the coarse call with those after the series, for the orders callers used. State whether a failure leaves nothing done or reports each item's result, and compare with what callers did with a series left half done |
| The exchanges cost something: round trips that matter, or sequencing code repeated across callers | Quality | Measure the round trips' share of the task's time, or count the callers repeating the series. An unsupported prediction makes this a probe candidate |
| Retiring published fine-grained operations, or hiding intermediate states they exposed, is authorised | Authority | Where an operation or an observable intermediate state was published, the supplier's owner decides, and the [requirement change record](#requirement-change) is completed first, even when every known caller is inside the change, has moved to the coarse call or none is known. Publish test: the supplier's own contract or interface statement offers the operation, or the states between the series' calls, to parties outside the change. An element never published needs only the finding that it was not |

**Contraindications and alternatives.** A coarse operation fits one task's
shape and is "awkward to use" for others (DM's row), so keep the fine-grained
operations beside it for callers with other tasks. If the caller must decide
between calls with information it gets only then, keep the series and state
its order. If the exchanges come from a decision or invariant that spans the
units, compare regrouping those units with hiding their exchanges behind a
facade (the regroup in Relations). A decision or invariant that spans the
units is a signal, and merging's whole predicate decides: at least one of its
two-sided tests met by a recorded observation or a stated scenario, the reason
the units were separated no longer holding, with no isolation, trust, scaling
or independent-ownership need keeping them apart, no other consumer depending
on them staying apart, and a merged unit that joins no larger coupled cluster.
That the exchanges come from a shared decision is none of those tests, and it
does not show that nothing keeps the units apart. If the caller fetches data only to compute over it, move the computation to
the data instead (DM-B's candidate). If the calls are local and cheap and one
caller makes them, leave the design as it is.

**Near miss.** A shop's checkout page calls its order service for the
delivery address, then for the delivery options at that address, then to
record the customer's choice, then to pay. It looks like a chatty series that
one coarse call could replace. But the customer chooses an option after seeing
the list, so the caller cannot know the choice before the first call. That
fails the decided-in-advance condition. Keep the series, and state its order
as the order service's protocol.

**Forces.** A coarse call removes round trips and moves a repeated sequence into
one owner that can make it atomic or report per-item results. It fits the task
it was made for and is awkward for other tasks, so fine-grained operations
often stay beside it. A facade that hides exchanges caused by a shared
invariant hides a design problem rather than solving it. (DM C49, DM §4.7)

## Application

1. The designer lists the callers that perform the task, the series each
   makes, the decisions each takes between calls and the information each
   decision uses.
2. The designer confirms that every decision can be taken before the first
   call, and names the obligation causing each exchange.
3. The supplier adds a coarse operation for the task, or a batch form of the
   operation, with a stated outcome when a step or an item fails.
4. The designer compares the coarse call's result and effect with the series',
   for the orders callers used.
5. Callers move one at a time: each replaces its series with the coarse call
   and drops its sequencing and half-done handling.
6. Fine-grained operations stay for callers with other tasks. Where one was
   never published, it may be removed once the designer's inventory shows no
   caller still needs it. Where it is published, it stays until the requirement
   change record authorises its retirement, even when the inventory shows no
   consumer that needs it. Where the coarse operation makes the series atomic,
   so that states between the calls stop being observable, a published state is
   dropped at that point and needs the same record.

**Transition (conditional field).** Consumers outside the change may call the
fine-grained operations, and some may observe the intermediate states between
them. Publish the coarse operation or batch beside them and change nothing
else. Both the fine-grained interface alone and the two together are supported
stopping states. Consumers migrate one at a time. The end condition says when
the supplier's owner may retire a fine-grained operation, or make an
intermediate state unobservable, never whether a record is owed: the owner does
so only after the requirement change record is complete, the retirement or
hiding is authorised, and the consumer inventory shows no consumer that still
needs it. The retirement drops the published form whoever has moved, and an
empty inventory does not authorise it.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Mandatory where a published
fine-grained operation is to be retired, or an intermediate state that the
supplier's published contract offers to parties outside the change is to become
unobservable, for example because the coarse operation makes the series atomic.
It is mandatory even when every known caller is inside the change, has moved to
the coarse call or none is known, since the promise was published whoever
currently uses it. Where an operation or state was never published, record that
finding instead and leave the rest empty. An operation that stays offered
unchanged, with the states between its calls still observable, exempts only
itself: each retired operation and each hidden state is judged on its own.
Keep the record with the campaign's requirement record, apart from the
decomposition work, so that dropping an operation does not pass for a
simplification.

- **Current promise:** each fine-grained operation's published contract, and
  any intermediate states the contract offers, or consumers observe or rely
  on, between calls.
- **Proposed revision:** the coarse operation's or batch's contract, with each
  retired published operation and each hidden published intermediate state
  named as dropped, though the coarse call delivers the same task.
- **Classification:** whether each fine-grained operation, and each observable
  intermediate state, is a required user outcome, an external compatibility
  constraint, an incidental choice or a proposed revision (DM C58), and the
  evidence. A still-published operation or state needs its contract owner's
  decision even if labelled an incidental choice. Only an evidenced
  never-published incidental choice, or an authorised revision, lets this
  branch proceed. A never-published outcome the series was owed to deliver
  still needs its accounting and its owner's approval for a drop.
- **Affected consumers:** each inventoried consumer of the fine-grained
  operations, the task it performs, and whether the coarse call meets that
  need; also any consumer whose use the inventory cannot see, or the finding
  that none is known, which does not retract the promise. A consumer whose task
  has another shape is affected by any retirement.
- **Authorising owner:** the party who owns the supplier's published contract,
  and the recorded decision. The branch stays a proposal until that decision
  exists, whatever the inventory shows.
- **Alternatives that keep the promise:** keep the fine-grained operations
  beside the coarse one, with the states between their calls still
  observable; offer the coarse operation beside them and retire nothing that
  was published and hide no published state, the states between the
  fine-grained calls staying observable; or leave the design as it is. Register these as alternatives
  before the revision is chosen.

## Result

**Contracts.** The coarse operation completes the task in one call, with the
series' result and effect, and a stated outcome when a step fails. A batch
applies the operation to each item and reports each item's result, or nothing,
as stated. The caller supplies everything the task needs in one request and
no longer sequences the steps. Fine-grained operations keep their contracts
while they exist. Where a published one was retired, or a published state
hidden, the requirement record names it as dropped and who authorised it,
although no known consumer still used it.

**Preserved obligations.** Preserve the task's result and effect, the outcome
callers saw for a series that failed partway, and every fine-grained contract
while it exists.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Sequence the steps and hold intermediate state | Moved from each migrated caller into the coarse operation or facade, once. For a batch, the caller still decides and the call carries the items together | The coarse call and the series agree on result and effect |
| Handle a series that fails partway | Moved from each migrated caller into the coarse operation's stated failure outcome | Failure injected at each step, before and after |
| Define the outcome when a step or item fails | Introduced for the supplier | The stated outcome, checked by the failure injection above |
| Supply the whole task in one request | Introduced for each migrated caller | Review of each migrated caller's request |
| Fine-grained operations and observable intermediate states | Unchanged while they exist. Where a published operation is retired or a published state hidden, dropped whoever currently uses it, on the owner's recorded authorisation, with no preservation credit. An element never published needs only the finding | The requirement record and the owner's decision; the consumer inventory says when the owner may retire, not whether a record is owed |

**Costs and failure modes.** The supplier carries an operation per task shape,
and a task whose shape changes needs a new one. Retiring a fine-grained
operation after the last known caller has moved still drops a published
promise, and an unrecorded retirement leaves the owner's decision missing. A coarse operation that runs
long holds resources, or a lock, for longer than any single step did. A facade
over units that share an invariant leaves the invariant split and hides the
exchanges that showed it. Cheaper exchanges do not reduce the caller's
reasoning burden unless the sequencing actually moves.

## Check and recovery

Check **preservation** by running each caller's series and the coarse call
from the same prior state and comparing results and effects; then inject a
failure at each step and compare what is left. These are proposed checks, not
results.

Check **improvement** by counting round trips per task and the sequencing and
half-done handling left among the migrated callers, which should be none, and
by measuring the task's time. DM §4.7 supports the machine cost of chattiness,
not the reasoning burden, so a reduced count of calls is not by itself
evidence that callers became simpler. Falsifiers are a coarse call that
differs from the series, a caller that still sequences around it, exchanges
that persist because units share an invariant, and a published operation
retired or a published state hidden with no requirement record because no
consumer outside the change was known.

**Inverse/recovery.** While the fine-grained operations exist, callers move
back to them and nothing else changes. After a published one is retired, restoring it is a
contract change and follows the transition in reverse, with its own record.

<a id="relations"></a>
## Relations

Targets without admitted entries are deliberately named, unlinked
alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | The calls are local and cheap and one caller makes them, or no caller repeats the series |
| `alternative-to` regroup | [Regroup the units whose exchanges discharge one shared decision or invariant](entry-merge-units-that-change-together.md) | The exchanges come from a decision or invariant spanning current units: compare putting it under one owner with hiding the exchanges behind a facade (DM-B). That entry's whole predicate decides, and the shared decision is a signal, not one of its tests |
| `alternative-to` | Move the computation to the data (unlinked) | The caller fetches data only to compute over it; ship the computation instead (DM-B's candidate, a deduction) |
| `alternative-to` | [State environment assumptions](entry-state-environment-assumptions.md) | The caller must decide between calls with information it learns only then: keep the series and state its legal order |
| `alternative-to` | [Let the caller name the response content](entry-let-the-caller-name-the-response-content.md) | Callers' tasks need different content from the same data, so one coarse shape fits some and is awkward for others (the contraindication): each caller names the content in its request |
| `inverse-of` | Split the coarse operation back into its steps (unlinked) | Callers need the intermediate states or other task shapes; a contract change once fine-grained operations are retired |

## Evidence

**Origin.** Adapted from DM's C49 transformation. The routing predicate,
preconditions, near miss, cases and field structure are our synthesis. They are
not quotations or claims that the cited authors endorsed this entry. No source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Naive conversion of fine-grained calls to remote calls produces chatty interfaces, and a coarse facade reduces round trips | DM C49 reports Lewis & Fowler 2014 ("A naive conversion from in-memory method calls to RPC leads to chatty communications which don't perform well", quoted in DM-A §4.2) and the Core J2EE Patterns' Session Facade (A). One survey for the sources (DM-A row 44) |
| Exchanges carry a measured machine cost | DM §4.7: Gan et al. 2019 (M, lab benchmark: RPC "5-75% of execution time … caused by several microservices being too simple") and Dean & Barroso 2013 on fan-out (M), both via DM-A §4.2 |
| Chatty decompositions transfer sequencing and intermediate state to the caller, and the right response depends on which obligation causes the exchanges | DM-B's chattiness paragraph, offered as a deduction, "not a measured outcome". DM §4.7 upgrades it for machine cost only; the claim about the caller's reasoning burden remains a deduction |
| A coarse operation is "awkward to use" | DM C49's and DM-A row 44's cost cell. The cell does not say which cited work the quoted phrase comes from, so it is attributed to DM's row here, not to a named author |
| Coarse operation and batch are one mechanism with two deliveries; moving computation to the data is a separate alternative | Survey and synthesis inference. DM's row lists all three; moving computation has only DM-B's deduction as support, so it is kept as a named alternative |
| The decided-in-advance and preservation conditions, and the retired-operation and hidden-published-state branches, which keeping the fine-grained operations does not settle | New synthesis, applying DM C58's classification and the requirement-field pattern settled by `seed-contract-weakening-k142` |
| The routing answer, boundary effect and near miss | New synthesis |
| The batch delivery is catalogued at the API scale, driven by the cost condition | Stocker & Zimmermann's Bundle Requests (full access). Before: "API clients make many small requests (in terms of request message size) in quick succession", with the smells "High latency/poor response time" and "Atomicity and consistency management issues". Mechanics: "Define a Request Bundle as a data container that assembles multiple independent requests in a single request message." Via the catalogue-moves register, CM-41 (A). Supports the batch delivery and the cost precondition |
| A batch needs a stated outcome when one item fails, and a whole-batch retry against a per-item outcome repeats the items that succeeded | Stocker & Zimmermann ask "If one of the requests in the bundle fails, how should the provider respond?", and warn that retrying a whole bundle "can lead to unintended consequences, such as duplicate processing" (Bundle Requests). Via the catalogue-moves register, CM-41 (A). Supports the defined-outcome precondition and the failure-injection check. **Recorded, not adopted:** their mitigation, an idempotent receiver, is one way a supplier can make a whole-batch retry safe; this entry prescribes no retry discipline, and by our reading that belongs with [put distribution in the interface](entry-put-distribution-in-the-interface.md) |
| Coarsening is worth undoing when the new design is hard to teach | Stocker & Zimmermann: "Do the performance gains justify the extra effort and complexity? Be willing to undo if the new design turns out to be difficult to teach and maintain" (Bundle Requests). Via the catalogue-moves register, CM-41 (A). Supports the cost precondition and the recovery |
| Parameter objects and a remote facade are named as architectural refactorings for the same cost | Zimmermann's "Replace scalar parameters with data transfer object in service interface contract", glossed "(to reduce number of remote calls)", and "Expose Component Interface as Remote Service", glossed "introduce remote façade with Data Transfer Object" (2015 papers; name and gloss only). Via the catalogue-moves register, CM-41 (A). Names only; "remote facade" was already an alias |
| The coarse delivery is catalogued at the representation scale: a response embeds the related data callers otherwise fetched by following a link | Stocker & Zimmermann's Inline Information Holder: a relational database "exposed via an API with an endpoint for each table" leaves each client to resolve the relationships itself, with the smells "Leaky encapsulation" and "Underfetching"; "After the refactoring, the linked information is included in the initial response, saving the client an additional request." Via the catalogue-moves register, CM-43 (A). By our reading, the enlarged response is this entry's coarse operation for the follow-the-link task, delivered in place, and under-fetching is the route's cost condition. Its transition keeps the link so "old clients can still follow the link", which is this entry's transition with the fine-grained operation kept |
| Most callers following the link is a reason to consider embedding | Stocker & Zimmermann's trade-off on the opposite move: "If most or all client calls follow the given Linked Information Holder, consider embedding the target element in the original representation again" (Extract Information Holder). Via the catalogue-moves register, CM-43 (A). Bears on the cost precondition as a reason to measure the exchanges, not as a verdict that embedding pays. **Recorded, not adopted:** their warning on embedding, "The referenced information holder should be part of the same API endpoint. Otherwise, performing the refactoring might introduce undesired dependencies between backend services." This entry states no such cost; by our reading it is the embedding operation's share of the related representation, which [link to related data instead of embedding it](entry-link-to-related-data-instead-of-embedding-it.md) removes while callers that read the data keep theirs, and that entry's `inverse-of` row names this one |
| The reverse direction has an admitted entry where the coarse operation is one caller's task | [Generalising an interface shaped by one caller](entry-generalise-an-interface-shaped-by-one-caller.md) (catalogue-forces register, CF-06) moves such a task out of the provider into its one caller, as calls to operations stated in the provider's own terms, and names this entry as its inverse where this entry's whole predicate holds. The `inverse-of` row here stays unlinked: its condition, callers that need the intermediate states or other task shapes, is wider than that entry's predicate, which asks for one caller and a named change to its tasks. No source is added |
| A task that callers assemble from small operations is catalogued as a smell at the API and service scales | Stocker & Zimmermann's smell index (full access): "Two or more operations perform narrowly focused, rather low-level activities. Clients have to understand and combine all of these activities to achieve higher goals, leading to a degraded developer experience and coordination needs." Bogner et al.'s service-based antipattern repository: "A high number of operations is required to complete one abstraction. Such operations are typically attribute-level setters or getters." The record lists two of the repository's entries, Chatty Service and CRUDy Interface, and does not say which holds the sentence. Via the catalogue-smells register, CS-37 (A, both), whose record says that no false-positive rate was measured. Our reading: each is consistent with the Entanglement and the first signal, and no more. Neither says that several callers repeat one series, that a caller holds state between calls or handles a series left half done, or what causes the exchanges, so neither shows the decided-in-advance or the cause-of-exchanges clause. Attribute getters that are local and cheap are this entry's contrast. Stocker & Zimmermann's sentence is as consistent with the first signal of [letting the caller name the response content](entry-let-the-caller-name-the-response-content.md), callers that follow one response with further calls, and with a boundary between the operations that imposes more than it hides, the before-state of [merging units that change together](entry-merge-units-that-change-together.md). Nothing in the record says which holds. It is cited in one entry, the one the register names first for the candidate |
| A coarse facade can retain fine-grained internal objects while reducing network calls | Catalogue-solutions CS-17: Martin Fowler, [Remote Facade](https://martinfowler.com/eaaCatalog/remoteFacade.html), public intent and motivation (fresh primary read; A). Consistency evidence for the existing coarse-call rationale only. The source leaves domain logic in the underlying objects; it establishes neither this entry’s decided-in-advance/cause-of-exchanges conjunction nor old result, failure, intermediate-state or published-operation preservation. Multi-backend Gateway Aggregation is recorded in the external disposition, not admitted as this one-supplier move. No field or alias changes |
| This catalogue form improves selection or transfer | Hypothesis only; no application or comparative result for this entry |

**What each source preserves.** Lewis & Fowler and the Session Facade are
reported for machine cost and state no preserved invariant. Stocker &
Zimmermann's API refactorings keep the "feature set and semantics" but "can
affect the API behavior as observed by clients"; they apply Bundle Requests in
place, a breaking change, or to a copied operation, which is this entry's
transition. They apply Inline Information Holder in place and keep the link. This entry's preservation preconditions are its own
(catalogue-moves register §8.1). The catalogue-smells register's record for
CS-37 states no preserved property.

**Mining provenance.** Exact material used: the repository survey
`docs/research/decomposition-moves.md`, §8.6 row C49 and §4.7. Also used: the
underlying `docs/research/decomposition-moves-a.md`, row 44 and §4.2's cost
table, its bibliography entry for the Session Facade, and
`docs/research/decomposition-moves-b.md`'s chattiness paragraph. Access here is
survey-mediated, with no fresh read of any of these sources. No primary text is
quoted beyond the surveys' short quotations.

The catalogue-moves merge used `docs/research/catalogue-moves-a.md` CM-41, §1
(access and licences), §4 (inverse pairs) and §8.1. Its access was full for
the *Interface Refactoring Catalog* and name-and-gloss for Zimmermann's 2015
papers. The quotations are the register's, which it checked against its saved
source texts. The *Interface Refactoring Catalog* is CC BY-ND, so it is
summarised and briefly quoted, never adapted. It states that it has no Unbundle
Requests refactoring, so this entry's inverse row stays unlinked.

The catalogue-moves admission of CM-43 used the same register's CM-43 and §4,
with the same access and licence. Stocker & Zimmermann's Inline Information
Holder gave three aliases. Its stated inverse, Extract Information Holder, is
admitted as its own entry, whose predicate (a shared representation that
callers can consult at its owner) differs from this entry's inverse row
(callers needing intermediate states or other task shapes), so that row stays
unlinked and unchanged. The alternative row to letting the caller name the
content (CM-40) names an admitted alternative for the condition this entry's
contraindication already states.

The catalogue-smells merge used `docs/research/catalogue-smells-a.md` CS-37,
§1 and §5.3. Its access was full for the *Interface Refactoring Catalog*'s
smell index, from the text the catalogue-moves leaf saved, and the
service-based antipattern repository's entry files, with the paper that
describes the repository not read. The quotations are the register's, which
it checked against its saved source texts. The *Interface Refactoring
Catalog* is CC BY-ND, so it is briefly quoted and never adapted; the
repository is MIT, and its sentence is quoted and not adapted here. The
record does not say which of the smell index's rows the quoted sentence
belongs to. Chatty Service and the index's smell names name a situation, not
this entry's mechanism, so none gives an alias. The record's other sources
are listed in the evidence register's disposition for CS-37.

The editorial `solutions-interface-and-retrieval-k534` contribution is mapped
in `docs/catalogue-evidence/solutions-interface-and-retrieval-k534.md` in the Grove repository.
Martin Fowler’s Remote Facade public intent and complete motivation, through the chapter-continuation link, were read afresh for catalogue-solutions CS-17. The copyrighted page is summarised only; the linked chapter and full PoEAA book remain unread. Azure’s distinct aggregation branch and SOAD’s register-mediated drivers receive no field credit here.

**Lifecycle/trial rationale.** Active after seed admission. Untested, because
no actual application of this entry has been recorded. Known uses of this
exact entry: none. The source-reported cases remain source evidence only.

**Admission record.** Author: the commissioned seed session
`seed-interface-granularity-k140`. Admitter: the same session, acting under the
repository owner's scope grant for the seed catalogue (`strategy-catalogue-k29`).
Independence: **self-admitted**. The author and the admitter are one session, so
admission supplies no independent support. Rationale: the full entry was read
against the entry form. `caller-obligation` answers `either`, because the
predicate admits several callers repeating one series and a single caller
paying round trips. The `requirement` field is triggered on the branch that
retires published fine-grained operations or hides observable intermediate
states, and is present, scoped to that branch. The checkout near miss tests the
decided-in-advance (well-formedness) condition. That is a different fact from
the contrast, which tests whether the exchanges cost anything (quality). The
evidence register holds the record. Author and admitter of revision 4: the maintenance session `merge-contraindications-k580`, a child of `merge-inverse-whole-predicate-k242`, acting under the repository owner's commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`), with no review leaf, self-admitted in the same way.

**Revision record.** Substantive revision 1, the first admitted text. Consumers
identify this text by its enclosing VCS commit or export digest. An editorial change by `seed-merge-moves-k166` linked the now-admitted merge-units-that-change-together (DM C66) regroup alternative in Relations; no claim changed. An editorial change by `caller-obligation-merges-k208` merged the
catalogue-moves register's CM-41: one alias for an established name and the
catalogue's evidence, recording one mitigation without adopting it and stating
what each source preserves. No claim changed. An editorial change by
`caller-obligation-new-moves-k209` merged the inline direction of the register's
CM-43: three aliases for established names and the catalogue's evidence,
recording one cost without adopting it; and named the now-admitted
let-the-caller-name-the-response-content entry (CM-40) as an alternative for
the condition the contraindication states. No claim changed. An editorial
change by `caller-obligation-new-moves-k211`, integrating the review
`caller-obligation-new-moves-k210`, narrowed the CM-43 evidence row: most
callers following the link is a reason to consider embedding, not a verdict
that it pays, and the extract entry removes only the embedding operation's
share of the representation. The cost precondition never depended on that
row's verdict, so no claim changed. An editorial change by
`forces-general-mechanism-k272` added an evidence row that names the
now-admitted generalise-an-interface-shaped-by-one-caller entry (CF-06) for
the reverse direction, and says why the `inverse-of` row stays unlinked. No
relation row was edited. No claim changed. An editorial change by
`smells-caller-obligation-k318` merged the catalogue-smells register's CS-37
as evidence: two statements of the smell, each consistent with the
Entanglement and the first signal and no more. No alias, signal, route or
relation was added. No claim changed.

An editorial change by `solutions-interface-and-retrieval-k534` adds the
solutions register’s scoped consistency evidence only. Substantive revision
1, its original admission and untested exposure remain. No semantic field,
alias, route, relation, obligation, check or example changes; the external
record maps old/new locators and unsupported contracts.

Substantive revision 2 is material: the `requirement` field is keyed on
publication, not on the consumer inventory, and holds even when every known
caller is inside the change, has moved to the coarse call or none is known; an
operation or state never published, or one that stays offered, exempts only
itself. Its Classification states that a still-published operation or state
needs its contract owner's decision whatever its label. The introduction, the
Authority precondition, Application step 6, the Transition's end condition,
Contracts, the obligation row, costs, falsifiers, recovery, the alternatives
and the positive case agree. Route, question revision, aliases and relations
are unchanged, and no source support changes.

Substantive revision 3 is material (review
`publication-scoping-interface-elements-a-review-k561`, F3): the positive case
no longer infers that no record is owed from the fine-grained operations
staying offered. It states that the interface offers no state between the
calls and no outcome for a failed series, so none is hidden, and says that
keeping the operations would not settle it; the second alternative that keeps
the promise now also hides no published state. The Authority precondition,
Application step 6, the Transition and the obligation row already required the
record for a hidden published state. Route, question revision, aliases and
relations are unchanged, and no source support changes.

Substantive revision 4, by `merge-contraindications-k580` under `merge-inverse-whole-predicate-k242` (classification record `docs/catalogue-evidence/merge-inverse-whole-predicate-k242.md`), is material: the contraindication said that if the exchanges come from a decision or invariant that spans the units, those units are to be regrouped rather than their exchanges hidden behind a facade, and the regroup row said to put the decision under one owner instead of hiding the exchanges, on a shared decision that is none of merging's tests, with no hand-over. The contraindication now compares regrouping with the facade, lists that entry's whole predicate and says that a shared decision is none of its tests and does not show that nothing keeps the units apart; the row names the shared decision as the signal for the comparison and hands the choice to that predicate. The precondition cell that names the regroup at the point where this entry's own condition fails and the Boundary effect's pointer to Relations name no condition for the merge, and were read and left. The routes, preconditions, near miss and other relations were read and left, and no quotation was added. Revision 3 had no recorded application, so no exposure is carried.

**Agent premise.** The human-era premise is that writing and maintaining a
series of calls in each caller costs developer effort. DM-B notes that "Cheap
agent-written orchestration can reduce authoring effort without reducing those
interactions": an agent can write the series cheaply, but the round trips, the
intermediate state and the half-done handling remain. Whether a stated coarse
operation reduces an agent's errors in a caller is a hypothesis for the trials.

## Examples

**Invented positive case.** An invented library-lending service offers
`find_member`, `check_limit`, `reserve_copy` and `record_loan` over the network.
Three front ends each call all four in order to lend a book, hold the member
and copy between calls, and each handles a loan left half recorded in its own
way. None of them decides anything between calls that it did not know at the
start. The service's interface statement offers the four as independent
operations and says nothing about a lending series: it offers no state between
the calls and no outcome for a series that fails partway, so a half-recorded
loan is an accident of the sequencing, never published, and that is recorded as
the finding. The service adds `lend(member, title)`, which does all four steps
and records nothing if any step fails, the stated outcome that replaces each
front end's own handling of a half-recorded loan. The front ends move one at a
time. The fine-grained operations stay for the stocktaking tool, whose task has
another shape, so nothing is retired and, on that finding, no requirement
record is owed. Keeping the four operations is not the reason: had the
statement offered the reservation that a failed series leaves, `lend` would
hide a published state, and the record would be owed although all four stay.
Had the service retired `check_limit` once the three front ends moved, that
published operation would be dropped though no known caller remained, and the
record would be owed.

**Invented contrast.** A report function reads five fields of an in-memory
configuration object through five getters. The calls are local and cheap,
only this function makes them, and it holds no state between them. A coarse
"get all five" operation would remove no cost and no repeated sequence. This
tests the quality condition rather than the near miss's decided-in-advance
fact. Leave it as it is.
