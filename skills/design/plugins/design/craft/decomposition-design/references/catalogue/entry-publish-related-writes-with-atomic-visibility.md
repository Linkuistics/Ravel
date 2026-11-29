---
id: publish-related-writes-with-atomic-visibility
substantive-revision: 16
title: Publish related writes with atomic visibility (within-transaction Read Atomic isolation)
kind: re-conception
entanglements: [split-invariant, step-coordination]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [atomic visibility, read atomic transactions, Read Atomic isolation]
conditional: [transition]
---

# Publish related writes with atomic visibility

Adapted from CC-06 of `docs/research/catalogue-coordination-a.md` in the Grove
repository: Bailis et al., *Coordination Avoidance in Database Systems*
(IC, 2014), Table 2 rows 6, 9 and 10, §5.1 and §6.1. The register read the
extended arXiv paper in full. The selection predicates and application guidance
below are authored synthesis; examples are invented, not results. The
[guide](guide.md) owns the vocabulary, questions and selection procedure.

A transaction writes related records held by different units. Each complete
transaction preserves their invariant, and merging valid transaction results
also preserves it, but readers can observe only part of a transaction's
writes. The current design serialises concurrent transactions to prevent
these fractured observations. The move gives the storage/read path an atomic
visibility contract: a read that observes a transaction's write also obtains
that transaction's related writes in its read scope, or compatible later
versions, under the invariant's stated merge semantics. The read scope must
include the dependencies needed to evaluate the invariant. Concurrent writers
need no agreement with each other for the classified invariant.

Read Atomic isolation names the within-transaction visibility guarantee.
It does not by itself close dependencies on records only read from earlier
transactions. Transaction implementers and the storage/read owner must separately
establish
how the full dependency closure required by each inventoried invariant and read
outcome reaches every relevant result, including chains through earlier records.
The identity discharger must qualify any re-inclusion of immutable records,
including their binding lifetime; the storage/read owner must qualify how those
records map to versions in the later publication.
A valid writer input alone is insufficient. The complete move requires these
guarantees where needed; it does not require unrelated causal history.

Atomic visibility is a logical observation guarantee, not simultaneous physical
installation at every server. IC's RAMP example (official PVLDB paper,
§6.1, p. 192) uses versions and metadata so a reader can fetch missing writes.
Communication to store or fetch a
transaction's writes remains. The move supplies neither serialisability nor a
proof that every operation preserves every invariant. Arbitrary parent deletes,
uniqueness checks and counter bounds need their own argument or coordination.

IC's model assumes atomically visible merges; its existence result does not
derive that assumption or certify the deployed crash/recovery path. The basic
availability model also limits durability; footnote 3 allows communication with
a fixed number of servers, illustrating F+1 servers for F-fault tolerance, without
changing the results
(official PVLDB §3 p. 188). Its committed effects eventually reach transactions that subsequently begin
on the same server; this is not a global completed-operation recency guarantee.
Application failure guarantees need separate implementation qualification.

## Selection

**Entanglement.** An invented scientific sample registry stores specimens and
their observations on different shards. Every observation must name an
existing specimen. The operation inventory includes an intake creating a specimen
and its observation together, and a later attachment of an observation to an
existing specimen. The worked positive case first illustrates the intake subset;
later attachments retain their coordinated path until their separate dependency
duty qualifies. Neither operation may lose its published outcomes. A reader sees
the
observation before the specimen's write is visible and reports a broken
reference, so the system serialises all intake transactions across shards.
Specimens are never deleted; the registry's retained identity authority supplies
unique specimen/observation identities and immutable retry bindings before
transactions merge whole record sets by union. Its own protocol remains owed
outside the agreement removed for visibility. The invariant needs related
visibility, not an order between independent intakes.
Where attachments rely on excluding an in-flight intake of their specimen,
retain the shared protection on both attachment and intake until a qualified
dependency handoff replaces it. An attachment's lock alone cannot protect it
against an intake that no longer participates. The baseline coordination owner,
with intake and attachment implementers, owns the handoff. Removing any
participant's protection requires qualifying every inventoried operation and
duty relying on it, including attachments, intakes, identical re-inclusion,
baseline-supported divergent reuse on its coordinated path and mixed/in-flight
work, with each duty's implementer/discharger and actual exclusion partners.
These are examples, not a closed list: include every relying legacy backfill/
repair, view-publication, deletion/maintenance and collection path from the
complete operation inventory. An intake-only inventory is insufficient.

### Route: split-invariant

**Choose when:** A named invariant relates records held by several units;
each transaction's complete related writes preserve it; independently valid
states remain valid under the defined merge; partial visibility of those writes
is the remaining threat for the selected operation–invariant pairs; and every
reader of those pairs can use an atomic visibility contract without changing
its published outcomes. Check [the preconditions](#conditions), including the
complete-inventory, merge, read-scope and implementation conditions.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
visibility and merge claims adapted from IC through CC-06; the complete
predicate and its preservation scope are authored here.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the `split-invariant` question asks whether one owner
can serialise every threatening operation within the resource bounds. A
visibility invariant can occur whether that owner is feasible or infeasible.
This predicate establishes neither answer; regrouping remains an alternative
where a single owner fits.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: step-coordination

**Choose when:** Concurrent transactions writing related records across units
are ordered or agreed to prevent fractured observations; the external promise
requires invariant-valid reads rather than an order or agreement between those
transactions; each transaction and the merge preserve the selected invariants;
and all affected readers can obtain atomic visibility while keeping every
published outcome. Check [the preconditions](#conditions), including the
complete-inventory, merge, read-scope and implementation conditions.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
visibility and merge claims from IC through CC-06; the explicit restriction on
the external promise is authored synthesis.

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the question asks whether ordering or agreement between
owners is required by the external promise. In this route the agreement being
removed is between concurrent transactions, and the promise is their valid
observable results. Atomic visibility still has a protocol within each
transaction and each read; the route does not remove that protocol or cover an
external promise of a serial order between transactions.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** depends on the baseline observation responsibility and
its obligation boundaries, not only on where records stay or whether a published
read API changes. Name who prevents partial observation before and who
discharges it afterwards, including each reader's protocol participation and
client-library duties. Include construction of dependency-complete groups,
logical binding qualification/retention, legacy binding qualification,
shared protection/handoff and publication/read-closure duties:
compare each one's before/after responsibility boundaries. The transaction,
identity and storage/read roles may share one owner; naming three roles alone
establishes no split. An unchanged API with newly independent reader duties
can still separate the responsibility. In-place replacement separates nothing
only when the observation duty stays within the same responsibility boundaries:
the same owners and responsibility boundaries for every listed duty before and
after. If any listed duty formerly discharged under one owner is separated
across independently responsible owners/interfaces, this delivery separates
that responsibility even with unchanged APIs and records. This includes
construction, identity/binding, custody/retention, legacy qualification, shared
protection/handoff, storage/read and client duties. Moving custody to a newly
independent custodian can separate the baseline duty; an in-place reassignment
within its unchanged boundary does not. Separation across independently
responsible owners/interfaces owes the current-unit regroup; unknown baseline
ownership or an unknown effect on any listed responsibility owes it conservatively.
Compare the existing
invariant-bearing units under one consistency owner using the typed relation
below. A separate state-ownership
split needs its own comparison too.

<a id="conditions"></a>
### Conditions and route scope

All conditions apply to both routes; the external-order condition additionally
scopes `step-coordination`. Result's published-contract definition of a successful
read governs every closure/result check below, including degraded/partial answers
and the applicable invariants and complete contracts of other responses/effects.

**Signals:**

- `split-invariant`: a reader reports a missing related record while the
  transaction log shows both records in one committed transaction.
- `step-coordination`: cross-unit locks serialize concurrent transactions
  that create independent record groups, to prevent readers seeing partial
  groups rather than to arbitrate a conflicting decision.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Every invariant, operation and affected read is inventoried, including old paths, maintenance and deletion | Well-formedness | Write the operation–invariant table and read contracts. Missing or unclassified pairs keep their coordination; do not remove a shared lock until every obligation it discharged has a replacement |
| Each complete transaction preserves the selected invariants, and every merge of independently reachable valid states preserves them | Preservation | State the transaction effects and actual merge, and give the argument for each pair. Where merging relies on identities, name the discharger of unique allocation and immutable identity/payload binding through retries; exclude conflicting reuse from this immutable path before admitting it. Preserve any baseline-supported divergent reuse on its qualified coordinated path; reject the operation only if its published contract already permits rejection. Re-inclusion in a later write group retains the immutable logical record identity/payload binding and its original request association: the identity discharger qualifies repetition without allocating a new logical identity or rebinding the record to the later request, and excludes divergence from that inclusion branch under the same outcome-preservation rule. That discharger retains the binding, or names a custodian qualified to preserve its identity/payload/request evidence through the supported crash, recovery and collection cases and to supply it under the required access/availability outcomes. Retention covers later requests for as long as the record can be selected for repetition, not just the original request's retry window; an undeleted indefinitely selectable record needs indefinite evidence retention or a qualified outcome-preserving alternative. Name any bounds and the supported path beyond them. Collection cannot erase evidence still needed for a permitted operation. Logical record identity is distinct from storage-version timestamps and sibling/publication metadata. The storage/read owner specifies and qualifies their mapping: a later publication may use a new physical version of the identical logical record only where its actual merge and visibility argument permits it. Referencing an old physical version does not by itself include it in the later publication. Neither IC set union nor the RAMP name supplies this mapping. If identical repetition is not permitted, qualify the read-cut branch or retain that operation's coordinated path. Retain any coordination that duty needs. IC's model assumes atomically visible merges and a commutative, associative, idempotent merge; its initial insertion representation uses non-destructive set union of immutable versions. IC does not claim those properties are logically necessary. This entry conservatively restricts inherited IC theorem support to the stated model assumptions; composition with confluence analysis still needs that entry's whole predicate, including its merge condition. Set union is not the only representation. A logical numeric increment is not itself the replicated-state merge. A counter or replacement of a derived total needs its actual merge's closure, retry/deduplication and visibility argument; commutativity alone proves none of those. An argument outside IC's assumptions needs separate support and inherits no IC T grade or confluence classification here. For a worked authored view representation, see Examples; otherwise keep coordination |
| Every relevant reader uses a read scope containing the invariant's dependencies and a protocol that prevents fractured observations in that scope | Preservation | Map writes and dependencies to each public query and internal consumer. Name the dependency closure needed by each inventoried invariant and read outcome, including chains through earlier records. For write-group inclusion, transaction implementers include the closure of immutable logical records, the identity discharger qualifies their original bindings and binding lifetime, and the storage/read owner qualifies the logical-to-storage-version mapping, publication, retries and version retention. Alternatively, that owner qualifies the read-cut path for every permitted state under [Noncompletion evidence rule](#noncompletion-evidence-rule), with closure in every successful result. A completed-operation visibility guarantee covers only its actual post-completion scope. For a dependent publication following a permitted read before the earlier operation completes, including one whose client never receives completion, qualify each selected dependency branch under [Noncompletion evidence rule](#noncompletion-evidence-rule). The completion guarantee alone cannot discharge pre-completion closure; a harness unable to inject the state supplies no exclusion evidence. Credit recency only in a deployment that actually retains it, not an available active-active deployment that gives it up. Merely reading dependencies in the writer's input is insufficient; within-transaction sibling repair supplies no default cross-transaction closure. Exercise partial arrival in both directions, permitted concurrent committed-version reads before the earlier operation completes, reads starting after completion, withheld earlier-client completion under [Noncompletion evidence rule](#noncompletion-evidence-rule), and dependency chains. Finite injection observes only its declared duration; permanent noncompletion and progress need scoped protocol/liveness evidence or derived exclusion. Raw reads bypassing metadata or repair do not satisfy the condition; retain the old path until they migrate |
| The chosen implementation supplies atomic visibility and the stated crash, abort, retry and recovery outcomes without agreement between concurrent transactions for these pairs | Well-formedness | Inspect its actual guarantees, including retention of versions/metadata needed by in-flight reads and any cross-transaction dependency discharger. IC's existence result is within its model, which assumes atomically visible merges; it points to RAMP as an implementation example. Neither that result nor a mechanism's name establishes the deployed failure/recovery contract. Qualify those outcomes from the actual implementation separately |
| Every classified visibility dependency is independent of pending operations on behalf of another transaction | Well-formedness | For every writer and reader, including same-group sibling repair with no earlier-record dependency, qualify the releasing event and its discharger under [Visibility-dependency independence](#visibility-wait-independence). This includes blocking, polling/retry and fail-fast gating of writer publication or a usable read result, including dual-purpose visibility gates. Derive selected-version availability from the actual publication/protocol ordering; fetching an already available version is different from awaiting another transaction's pending delivery. Distinguish retained duties by the rule's obligation scope, not by the response or lock label. Failed or unknown independence prevents applicability and keeps the operation on its supported coordinated path; a permitted timeout/retry outcome or quality probe cannot discharge it |
| Shared protection for all relying operations is retained or replaced by a qualified handoff | Preservation | The baseline coordination owner and each relying operation's implementer/discharger inventory every protection duty and all relying operations, including their exclusion partners, from the complete operation inventory. Examples include attachments, intakes, identical re-inclusion, baseline-supported divergent reuse on its coordinated path and mixed/in-flight work; legacy backfill/repair, view-contribution publication, deletion/maintenance and metadata collection also belong wherever they rely on that protection. This list is not exhaustive. Before any participant leaves protection, establish the replacement's dependency closure and every other discharged duty for all relying operations. Unknown handoff safety or safety-relevant lock granularity prevents applicability and retains the existing protection. Once preservation is qualified, unknown costs or independent-operation overlap are quality-only questions under the Quality row, not permission to bypass this condition. Race relying operations across handoff and client noncompletion under [Noncompletion evidence rule](#noncompletion-evidence-rule), including divergence on its retained path against identical re-inclusion and an intake that has left shared protection; no supported outcome is lost |
| Every published outcome outside atomic visibility is kept, including freshness, read-your-writes, ordering, durability and failure/availability outcomes | Preservation | Compare each consumer's contract with the proposed path. Preserve an incompatible read on a coordinated path or leave the design unchanged. This entry authorises no changed promise, cascading delete or lost update |
| The promise does not require order or agreement between concurrent transactions (`step-coordination` only) | Preservation | Identify the external promise and a failing out-of-order scenario. If a promised global order exists, this route is unavailable; keep coordination for it |
| Complete visibility, retained-duty and transition costs fit the workload and improve the named coordination problem | Quality | Before a bounded probe, name the baseline problem, workload, observation period, improvement metrics and every required cost/service limit. Map every item in Result's Costs and failure modes to its affected latency, wait/overlap, availability, space, recovery or transition budget, stating any justified nonapplicability. Include one-time qualification/handoff and consumer migration as well as recurring commit/recovery, binding, protection and read/write costs; do not amortise one-time work silently. Measure the complete workload, including partial failures, against those limits and baseline metrics. If independent intake overlap is claimed, declare its required metric before the probe; retained global serialization that misses it falsifies improvement even when charged to another duty. Unknown quality alone permits only the owning campaign's bounded probe, not an asserted benefit. Apply the guide's [Bounded probe limits](guide.md#bounded-probe-limits); quality uncertainty grants neither spending nor exposure authority. |
| The owners permit changing transaction construction, identity repetition/custody, shared protection/handoff and storage/read protocols within the retained contracts | Authority | Name the owners and their scope grant; without it this remains a proposal |

**Contraindications and alternatives.** If a parent can be deleted while a
child is inserted, union cannot restore the deleted parent's current existence;
retain [coordination](entry-keep-the-coordination.md) or establish a different
operation and its full contract separately. If one unit can hold and serialise
the state within the bounds, [one consistency unit per
invariant](entry-one-consistency-unit-per-invariant.md) is an alternative. If
the stored answer can instead be computed at the required cost/freshness,
[derive redundant state](entry-derive-redundant-state.md). A numerical bound
is not a visibility-only rule: coordinate it or consider [local
shares](entry-split-a-numeric-bound-into-shares.md) under that entry's conditions.
If any relevant reader cannot use the visibility contract, keep its old path
and the coordination it needs. Leave the design as it is when visibility costs
buy no qualified improvement.

**Near miss.** An invented directory stores accounts and unique display names
on separate shards. Each registration publishes its account and name together.
Two registrations independently claim the same name. Both are individually
valid, but their union is invalid even if each entire registration is visible.
The failing fact is validity under merge: atomic visibility cannot decide which
claim wins. Keep name allocation coordinated or use a separately justified
namespace restriction.

**Forces.** Writer agreement is avoided for the proven visibility pairs while
their invariant stays intact. The price moves to read assembly, versions,
metadata and recovery. An atomically visible batch of incorrect writes is
still incorrect. The complete inventory is a load-bearing assumption, and the
register supplies no isolated cost measurement of this move. A reader may need
additional fetches; a visibility guarantee alone sets no freshness or
availability bound.

## Application

1. Inventory the invariants, writes, reads and coordination paths; specify the
   selected pairs and retain coordination for every other pair that needs it.
2. State each transaction's complete write group and its dependencies. Prove
   validity of each transaction and closure of reachable valid states under
   the actual merge. Where identities carry that argument, name their allocation
   and immutable retry-binding discharger; exclude conflicting reuse from
   immutable inclusion, preserving any supported operation on its qualified
   coordinated path and rejecting only under its existing published contract;
   qualify identical re-inclusion under the original record binding without
   reallocating it to a later request. Name the binding custodian and its lifetime
   for later requests throughout the record's selectable lifetime and every
   supported retry/recovery. Qualify the custodian's failure and access outcomes;
   keep an outcome-preserving path beyond any bound. Distinguish this logical binding from physical version
   identity and sibling metadata; qualify the mapping for each later publication.
   Retain that protocol even if it coordinates.
   For views, include the view's
   merge rather than assuming concurrent overwrites of a computed total are safe.
   Name which primary rows
   contribute to each visible total, how concurrent contributions merge and
   how retries avoid counting one logical contribution twice. Publish related
   rows and contributions under the same visibility/dependency contract.
   Distinguish sibling writes from dependencies read from earlier transactions.
   For the latter, inventory the full closure required by the invariants and
   read outcomes, including chains. Transaction implementers construct its
   inclusion in the write group, the identity discharger qualifies logical
   repetition, original bindings and their lifetime, and the storage/read owner
   qualifies the version mapping, publication, retries and retention.
   Alternatively, that owner qualifies the read-cut path for every permitted
   state under [Noncompletion evidence rule](#noncompletion-evidence-rule), with closure in every successful result. Post-completion recency covers only its actual scope
   in a deployment retaining it; every selected branch and permitted pre-completion
   read-then-publish state qualifies by the
   [Noncompletion evidence rule](#noncompletion-evidence-rule).
   Otherwise keep the operation on its coordinated path with all published
   outcomes; no rejection or weaker promise is authorised by this move.
3. Select and verify a visibility implementation. Map every affected read to
   its dependency scope and version/metadata rules, including aborts, missing
   writes, retries and the lifetime of in-flight reads. Atomic installation or
   read repair are implementation choices subject to the same contract.
   Qualify every classified visibility dependency under
   [Visibility-dependency independence](#visibility-wait-independence), including
   same-group sibling repair; this is a hard implementation condition before
   any quality-only probe.
4. Introduce that path while retaining the baseline's coordination. Repair
   pre-existing inconsistent data and check the mixed composition. A reader
   seeing any related write must use the new contract before writer agreement
   for that pair is removed.
5. Replay partial delivery, concurrency and failure scenarios. Remove only the
   agreement for classified pairs after all its other duties have dischargers.
   The baseline coordination owner with every relying operation's discharger
   qualifies any shared-protection handoff for every relying operation and duty,
   with each implementer/discharger and actual exclusion partners, before any
   participant leaves it. Use the complete Conditions inventory; retained divergent
   reuse, identical re-inclusion and mixed/in-flight work are examples, not its limit.
   Measure the agreed quality dimensions; retain the baseline if they fail.
6. Keep the invariant/operation/read inventory and implementation contract
   current. Reclassify a new operation or merge before allowing it on this path.

**Transition (conditional field).** Existing data is checked and repaired
before switching. The old coordinated path remains a supported stopping state
while the storage/read owner introduces the new protocol with transaction
implementers and the identity discharger, and migrates every
relevant consumer. For legacy records, the identity discharger establishes
their immutable bindings from trusted existing identity/payload evidence before
permitting re-inclusion, with the storage/read owner qualifying their version
mapping. Unknown or conflicting legacy bindings keep the affected operations
on their supported coordinated path; new metadata alone does not resolve them.
Qualify mixed old/new repetitions and retries, including collection, before
switching. Where attachment protection relies on excluding in-flight intakes,
the baseline coordination owner and every relying operation's discharger retain
its required protection until the replacement qualifies for every relying operation and duty
with its implementer/discharger and actual exclusion partners. Use the complete
Conditions inventory, including every relying legacy, view, maintenance/deletion
and collection path; attachment/intake/reuse and mixed/in-flight cases are examples.
Retained protection granularity must be qualified before claiming concurrent independent intake publication.
Old writes must either produce the new visibility metadata
and groups or remain isolated from new reads under a proved mixed contract;
new readers alone do not make old ungrouped writes atomic. Before removing
agreement, all relevant paths must obey the visibility contract and every other
lock duty must be retained. The temporary compatibility path has the
storage/read owner and retires only after this inventory is reconciled,
in-flight operations drain and the preservation/quality checks pass. Published
reads needing a stronger contract keep a path that supplies it. No exposure is
treated as reversible merely because the old implementation is retained.

## Result

**Contracts.** Transactions produce invariant-valid write groups. Their
defined merge preserves the selected invariants. Every successful relevant read obtains
a dependency-complete result with atomic visibility under that merge's version
semantics. A successful result is any answer the published contract permits
the consumer to use as the relevant read, including a usable degraded or
partial answer regardless of its status label. Its required dependency closure
and applicable invariants still hold. Other wait, failure or diagnostic
responses and their effects must preserve every applicable inventoried
invariant and the complete published timing, availability and outcome contract.
A partial diagnostic is permissible only where that existing contract permits
it outside a usable read answer and it violates no applicable invariant;
labelling a dependency-incomplete usable answer a failure supplies no exemption.
This move authorises no new partial/failure outcome or changed promise.
For these pairs the implementation takes no agreement between
concurrent transactions or visibility dependency on their pending operations
under [Visibility-dependency independence](#visibility-wait-independence);
retained protection/identity
duties, other pairs and stronger promises keep their own
dischargers. Ordinary storage communication and read repair remain.
Dependencies outside a transaction's original write group, including chains
required by inventoried invariants and read outcomes, have separately qualified
dischargers. Transaction implementers include their immutable logical records, the
identity discharger qualifies original bindings and their retention lifetime, and
the storage/read owner qualifies version mapping/publication/retry/retention;
alternatively that owner supplies a read-cut path qualified for every permitted state under
[Noncompletion evidence rule](#noncompletion-evidence-rule), with closure in every successful result. A post-completion guarantee alone does not cover a permitted
pre-completion read-then-publish state. Each selected branch qualifies by the
[Noncompletion evidence rule](#noncompletion-evidence-rule).
Credit recency only where the deployment retains it. Within-transaction
visibility alone does not establish that closure in a returned result.

**Preserved obligations.** Keep all inventoried invariants and published
consumer outcomes, including the protocols outside this move's scope.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Order concurrent transactions solely to prevent fractured observations | Removed for the classified pairs; atomic visibility replaces the need for that order | Trace concurrent independent writes and reads, including same-group sibling repair. Confirm no cross-transaction lock/agreement or dependent visibility gate remains for this duty under [Visibility-dependency independence](#visibility-wait-independence): inspect each writer publication and usable read for blocking, polling/retry or fail-fast gating, including dual-purpose locks, even when a permitted timeout/retry/failure response preserves outcomes |
| Prevent partial observation of related writes | Moved to the storage/read protocol and every relevant reader using it | Deliver writes separately and query in both directions; every usable read answer, including degraded/partial answers irrespective of status, has its required dependencies and preserves the applicable invariants. Other responses/effects preserve their applicable invariants and complete published outcome contracts under Result's success definition |
| Include the dependency closure required by inventoried invariants and read outcomes, including earlier-record chains | Unchanged guarantee: transaction implementers construct the included logical-record group, the identity discharger qualifies original bindings and their lifetime, and the storage/read owner qualifies version mapping/publication/retry/retention; alternatively that owner supplies a read-cut path qualified for every permitted state under [Noncompletion evidence rule](#noncompletion-evidence-rule), with closure in every successful result. Post-completion recency alone leaves a permitted pre-completion read-then-publish state uncovered; each selected branch qualifies by the linked rule. Within-transaction visibility alone is insufficient | Use [Noncompletion evidence rule](#noncompletion-evidence-rule) for allowed executions or protocol-derived exclusion; finite fault injection tests only bounded observations. Exercise permitted concurrent committed-version reads, post-completion reads, chains, identical repetition and exclusion of divergence from inclusion without losing supported outcomes; no successful result lacks a required dependency |
| Preserve invariants within each transaction and under merge | Unchanged with transaction implementers and the merge contract | The operation–invariant argument covers all writes, merges and dependencies |
| Preserve every duty of shared protection across all relying operations | Retained with the baseline coordination owner and every relying operation's implementer/discharger until a handoff qualifies each duty for every relying operation and its exclusion partners in the complete Conditions inventory; the listed attachment/intake/reuse, legacy, view, maintenance/deletion, collection and mixed/in-flight paths are non-exhaustive examples | Check every inventoried duty against its actual exclusion partners, including the following example races. Race attachments with in-flight intakes and client noncompletion under [Noncompletion evidence rule](#noncompletion-evidence-rule); race supported divergent reuse on its retained path with identical re-inclusion and an intake that has left protection. Removal of any participant preserves every supported outcome; inspect safety-relevant granularity for preservation and separately measure overlap under the declared quality metric |
| Keep unique allocation and immutable retry binding where the merge relies on identities | Unchanged with the named identity discharger and its retained protocol/binding custodian throughout the record's entire selectable lifetime and supported retry/recovery, with qualified custodian failure/access outcomes, outside the agreement removed for visibility | Concurrent allocation, replay and qualified repetition preserve immutable logical bindings; physical publication metadata follows its qualified mapping. Divergence is excluded from inclusion while supported operations keep their qualified paths; collection retains binding evidence still needed by later permitted requests |
| Maintain the complete inventory and visibility metadata/version lifetime | Introduced with the design maintainer and storage/read owner | New operations are classified; metadata is retained while reads can need it, including after failures |
| Protect non-confluent/unclassified pairs and stronger published outcomes | Unchanged with their existing coordinator or other proved discharger | Replay their scenarios and confirm removal of a shared lock has not removed their protection |

**Costs and failure modes.** Read amplification, dependency-closure write-group
size growing with chain depth, binding qualification (including retained
coordination where needed), indefinite binding evidence where records remain
selectable, custodian access/availability, legacy binding qualification/backfill,
binding/version/metadata retention, retained shared protection, one-time handoff
qualification and implementation,
read-cut closure/assembly costs on that branch, commit/recovery machinery and
consumer migration. A bypass reader, prematurely
collected version or ungrouped legacy write can restore fractured reads. A
destructive merge, conventional lost-update view overwrite or new deletion can
invalidate the argument even with perfect visibility. No guarantee of an
agreed latest snapshot, serial order, or successful read during every failure
is obtained from this mechanism alone.

## Check and recovery

**Preservation check.** Check each invariant and published read/outcome on the
before and after designs. Delay the specimen and observation writes in each
direction, overlap two intakes, crash/abort before and during publication, retry
and exercise metadata collection with an in-flight reader. No successful
public result may contain an observation with a missing specimen. Check every
remaining invariant too: intact references do not establish uniqueness or a
bound. Where identities underpin merge, exercise concurrent allocation and
replay plus attempts to reuse one identity for distinct logical records or
payloads. Accepted conflicting reuse on the immutable path falsifies its identity contract.
Exercise any baseline-supported divergent reuse on its qualified coordinated
path; newly rejecting it falsifies preservation. Retain
the discharger and any coordination it needs. For a view, overlap contributions,
retry their publication and compare the visible total with exactly its
dependency-complete visible primary rows;
a duplicate contribution or mismatch falsifies that representation's argument.
An untested failure mode is an uncovered case, not proof of preservation.

Separately check the hard implementation condition for every classified
visibility dependency under [Visibility-dependency independence](#visibility-wait-independence).
In the same-group intake case, let a reader see an observation while its sibling
specimen has not arrived at its partition. Waiting for the writer's delivery,
even with a published permitted timeout and no partial answer returned, fails
independence. Returning a permitted retryable error and polling until that
same pending writer delivery occurs fails the same check: the usable result
is still gated on it. Contrast fetching that selected sibling when already present.
Missing protocol evidence leaves independence unknown and prevents applicability;
passing invariant/outcome checks alone cannot turn it into a quality-only probe.
Also inspect each classified writer's publication gate under
[Visibility-dependency independence](#visibility-wait-independence).
A dual-purpose lock receives this check as well as the checks for its
retained duty. A lock serving only retained identity or non-confluent protection
does not acquire a visibility duty merely because it delays publication; its
actual discharged obligations decide, and its cost remains in the full workload.

Also let B read an allowed committed, final version from A before A's operation
completes, while other relevant read paths still lag, then publish B's dependent
observation. Let C start after B completes but before A completes; any successful result
must still contain the dependencies its inventoried invariant/read outcome needs.
This is neither a dirty read nor a post-completion visibility state
excluded by the implementation's guarantee. If the concurrent state is impossible
under the actual implementation, establish that scoped fact from the protocol
and its allowed executions; inability of the test harness to inject lag is an
uncovered case, not evidence of exclusion. It does not test other permitted states. Qualify this case and its progress/outcomes
by the [Noncompletion evidence rule](#noncompletion-evidence-rule).

<a id="visibility-wait-independence"></a>
**Visibility-dependency independence.** A visibility dependency is an event a
writer needs to complete invariant-valid publication for a classified pair, or
a reader needs to assemble or make available that pair's invariant-valid usable
read result, to prevent fractured observations. It remains a visibility dependency
when the event also discharges a retained duty. It includes blocking, polling/retry
or fail-fast gating of that publication or usable read result until the event;
returning a permitted error does not make the underlying dependency independent.
The writer's own publication protocol remains required; this test concerns
dependence on pending operations on behalf of another transaction.
For each such dependency, name its releasing event and discharger. If release
depends on another transaction's progress or an operation still needed on its behalf,
the dependency retains the coordination this move removes, even with a permitted
timeout, retry or fail-fast response.
Pending writes, validation, commit, lock release, client return, abort/recovery,
version delivery and transaction-dependent watermark advancement are
non-exhaustive examples; classify the actual dependency, not its name.
Node crash recovery counts as availability-only only when restoring the node's
own service suffices and no pending writer operation is needed. Writer abort/
recovery needed to supply or validate the selected version is transaction-
dependent. For replication or anti-entropy, distinguish fetching an already
available selected version from another accessible copy under the qualified
read contract from awaiting its still-pending installation at a required read
site. Presence on some replica alone proves neither that this read can fetch it
nor independence of a delivery it still requires. Qualify the actual protocol
and service/replication assumptions; an event's name settles none of these cases.
Fetching already available selected versions, or waiting only for the storage
node's own availability, is distinct: establish that no pending operation on behalf of
another transaction must occur to release that wait. For example, transaction A
writes an observation on partition X and its sibling specimen on partition Y.
A different reader sees the observation at X but waits at Y for A's specimen
write to arrive. That wait fails independence; calling Y a partition does not
make it an availability-only wait. Derive selected-version presence from the
actual publication ordering, not from the mechanism's name. Ordinary version
fetches and availability-only waits still owe the complete published contract,
required progress and every other condition. A timeout cannot change the
releasing event. Failed or unknown independence prevents applicability, not
merely a quality verdict. This authored qualification is informed by the
model-scoped arguments in Evidence and applies to same-group sibling repair,
earlier-record dependencies, completion/noncompletion and the visibility duties
of a handoff alike. Retained identity allocation, non-confluent protection and
other stronger promises keep their own dischargers and may coordinate. An
attachment's wait for an intake to release a lock solely protecting one of
those retained duties is charged to that duty, not rejected as a visibility
dependency. If the same lock also prevents fractured observations for a pair
claimed coordination-free, that visibility dependency must qualify; assigning
the lock another duty's name does not remove it. Inventory and check both duties
and include the retained wait in the complete workload/quality verdict.

<a id="noncompletion-evidence-rule"></a>
**Noncompletion evidence rule.** For the allowed case where A's final committed
version is visible to B but A's client never receives completion, qualify each
dependency branch selected for an operation by a scoped protocol argument over
those executions, or establish protocol-derived exclusion of that state under
the actual assumptions. If both branches are used, each qualifies for its own
operation/execution scope; an unselected alternative need not be implemented.
Every successful B/C result, as defined in Result, needs the
closure required by its inventoried invariants and read contract, regardless of
A's return. Every success/progress property required by the published contract in these
executions must hold under its timing, availability and execution assumptions
without A's return. A wait or failure preserves outcomes only where its complete
published timing, availability and outcome contract permits it, with every
applicable invariant and effect preserved; otherwise it falsifies preservation.
That permission is necessary for preservation, not sufficient to qualify this
path. Here client completion means the client's receipt of the operation's
completion response; it is distinct from a server commit or arrival of a write.
Every classified writer-publication or usable-read visibility dependency also
qualifies under [Visibility-dependency independence](#visibility-wait-independence),
including blocking, polling/retry and fail-fast gating; a preserved timeout,
retry or failure outcome alone does not establish that independence.
A finite fault-injection run withholds completion for a declared duration and observes
that bounded prefix only. It cannot establish permanent noncompletion or
unbounded progress. A model's infinite or stuttering wait trace is a scoped
counterexample only if its assumptions permit the execution and the published
progress contract forbids it; report abstraction, fairness and time assumptions.
A finite timeout alone proves neither an infinite wait nor exclusion. Record
protocol/liveness evidence, observed bounds and remaining uncovered states;
unknown preservation/progress prevents applicability, not merely a quality
verdict. This anchored rule applies to every noncompletion check here.

**Completion, chain and binding checks.** Separately start B after A completes and check the actual
completion guarantee at the required read scope. Credit it only where it
establishes the invariant's dependency closure; the name RAMP alone does not.
Exercise retries and collection of earlier versions with the named dischargers.
In a separately inventoried observation-to-observation extension, let C depend
on B's observation, which depends on A's specimen. Returning C and B without A
falsifies the required closure even with intact write groups; include intermediate
observations as well as specimens. This tests the inventoried chain, not an
unrelated causal-history requirement. For inclusion, repeat the identical
logical record under its original identity/payload/request binding; inspect the
physical version and sibling metadata against the qualified publication mapping.
Try a divergent payload with the same logical identity, and collect binding and
version metadata while a later permitted request/retry/recovery can still need
it, including after the original request's retry bound. Exercise custodian
failure and unavailability against its qualified access contract.
Exercise legacy records with established, missing and conflicting bindings;
only qualified records enter the inclusion branch. Rejection of permitted
identical repetition or acceptance of divergence there falsifies that branch's
contract; a new rejection of baseline-supported divergent reuse also fails
outcome preservation.

**Protection-handoff checks.** Race an attachment with its intake before and during
shared-protection handoff, including mixed paths and client noncompletion under
the [Noncompletion evidence rule](#noncompletion-evidence-rule). Also race baseline-supported divergent reuse on its
retained coordinated path against identical re-inclusion and an intake that
has left shared protection. Inspect every inventoried protection duty and its
actual exclusion partners/dischargers from the complete Conditions inventory,
including every relying legacy repair/backfill, view publication, maintenance/
deletion and collection path. The preceding races are examples, not a closed
operation list. Any participant leaving protection before
every relying operation and duty qualifies falsifies the handoff; an attachment-only
lock cannot discharge it.
A successful result missing any required dependency falsifies preservation.
Keep any unqualified operation on its supported coordinated path with its
published outcomes; exclude it only from the proposed coordination-free path,
never from the supported workload merely to make this check pass.

**Improvement check.** For the declared workload and observation period, compare
baseline and proposal on the named coordination-problem metrics and every
required quality limit fixed before the probe. Use the complete cost inventory
in Result and its Quality-row mapping: read amplification, dependency-group size,
binding/legacy qualification and backfill, selectable-lifetime evidence,
custodian access, version/metadata retention, retained identity/protection waits,
one-time handoff qualification/implementation, read-cut assembly, commit/recovery
and consumer migration. Account for one-time transition budgets separately from
recurring latency, waits/overlap, availability, space and recovery; justify any
nonapplicability and any chosen amortisation against the declared period.
Falsifiers include a classified writer publication or usable read retaining a
dependent visibility gate (blocking, polling/retry or fail-fast) under
[Visibility-dependency independence](#visibility-wait-independence), a partial group returned, any required limit
exceeded, or no improvement on the declared baseline problem. A retained serial
identity allocator that leaves the complete workload unimproved fails that
verdict even when visibility waits disappear. If independent intake overlap is
an improvement metric, retained global serialization missing its predeclared
requirement falsifies that claim whatever duty owns the lock. If overlap is not
claimed, assess that lock through the actual problem metrics and required limits;
its existence alone does not fail an unrelated improvement claim. Record the
retained-duty waits and overlap separately while including their costs in the
complete verdict. An unchanged metric outside the improvement claim and within
its required limit does not alone falsify it. Qualified preservation with unknown
quality permits only the campaign's bounded probe; unknown visibility-dependency
independence, handoff safety or required progress cannot be retyped as quality.
These are proposed application checks;
no measurements of this entry have been performed. There is no claimed reduction
in formal proof or reasoning cost.

**Inverse/recovery.** Before exposure, retain or restore the coordinated path.
After exposure, quiesce the affected operations or use a verified handoff,
drain in-flight reads/writes and reconcile data before restoring coordination.
Already returned bad results and external effects need forward repair with
their owners; a lock added afterwards cannot undo them. Metadata cannot be
discarded until no reader or recovery action still relies on it.

## Relations

| Type | Target | Condition and reason |
|---|---|---|
| `composes-with` | [Coordinate only the non-confluent pairs](entry-coordinate-only-the-non-confluent-pairs.md) | Where that entry's complete predicate holds, its table classifies the pairs; this implementation discharges visibility for the selected confluent pairs while its non-confluent/unclassified residue keeps coordination |
| `alternative-to` regroup | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | Compare the current invariant-bearing units under one permanent owner where Boundary effect separates the observation duty or is unknown; no split trigger is needed to consider it as an ordinary alternative. Its whole predicate and retained contracts govern qualification: one owner must hold all related state and serialise every threatening operation within size/write-rate and isolation bounds. Unknown feasibility reserves the owed counter; only qualification establishes fit |
| `alternative-to` | [Derive redundant state](entry-derive-redundant-state.md) | The redundant answer is a function of retained inputs and can be recomputed at the needed cost/freshness; its published override branch, if triggered, remains that entry's duty |
| `alternative-to` | [Keep the coordination](entry-keep-the-coordination.md) | A pair needs agreement, readers need a stronger published result, or preservation/quality evidence for removing agreement is missing |
| `inverse-of` | Restore the prior coordinated protocol (unlinked) | Only after the handoff and reconciliation in Check and recovery; it cannot retract exposed results |
| `alternative-to` | Baseline: leave as is | Coordination fits the requirements and the added visibility/migration costs supply no qualified benefit |

## Evidence

**Origin.** Adapted mechanism, through the catalogue-coordination register's
CC-06. Predicates, routing answers, typed conditions, checks, transition,
relations and invented cases are synthesis. They are not claims that IC's
authors endorsed this entry.

| Claim | Support and limits |
|---|---|
| Non-destructive merge of individually valid states preserves insertion foreign keys; visibility needs no concurrent-operation agreement | IC, Table 2 row 6/Claim 6 and §5.1, via CC-06. The register quotes: visibility restriction "does not require coordination between concurrent operations". This assumes the stated immutable-version/non-destructive merge model with atomically visible merges; its transaction replica includes versions read as well as written. Applying that result to a writes-only publication needs the dependency discharger stated in Conditions; arbitrary parent deletion is the non-confluent row 7, not admitted here |
| Index/view writes need related visibility; IC's view reflects primary data in its model | IC Table 2 rows 9 and 10/Claims 9 and 10 and §5.1, via CC-06. IC assumes atomically visible merges and commutative, associative, idempotent merge but does not claim those properties logically necessary (official PVLDB §3, p. 188; CC-11 excerpts the assumption without that qualification). This entry conservatively inherits T only within that stated model; a different merge inherits neither this T grade nor the confluence entry's classification here without separate support and qualification. This is an authored support restriction, not an IC necessity theorem. Justifying an actual view merge, identity binding and retries is also authored synthesis, not an IC merge prescription or a guarantee for overwriting mutable derived totals |
| RAMP is one implementation of atomic visibility for foreign keys and, with commutative counters, TPC-C views | IC §6.1/Table 3, via CC-06, under IC's model assumptions, not commutativity alone. The register's sentence distinguishes the standard data-item transaction from the commutative-counter case. The [official PVLDB paper](https://www.vldb.org/pvldb/vol8/p185-bailis.pdf), §6.1's RAMP paragraph, p. 192, explicitly describes limited multi-versioning, item metadata and fetching missing writes. Revision 1's spot-read and revision 3's limited recheck support that mechanism summary; protocol suitability, its failure contract and version retention must be established for an application |
| The prototype reports little coordination time | X for IC's §6 case study, via CC-06: less than 0.2% of time coordinating in that prototype. The experiment includes a separate coordinated ID-assignment residue and other design choices; it neither isolates atomic visibility's cost nor validates this entry or every workload. Ten of twelve TPC-C invariants being confluent is the benchmark's scoped classification, not a general rule or an efficacy count |
| Complete invariants and operations are necessary; classification does not make a deployed implementation coordination-free | IC, via the register's CC-11 and §4.1/§8.3, as already recorded in [confluence analysis](entry-coordinate-only-the-non-confluent-pairs.md#evidence). This is the same paper, not corroboration |
| Read Atomic isolation names within-transaction visibility; read atomic transactions is retained as a former descriptive alias | Bailis et al., [Scalable Atomic Visibility with RAMP Transactions](https://www.bailis.org/papers/ramp-sigmod2014.pdf), SIGMOD 2014, abstract and §1 p. 1 for naming; §2 p. 2 for bundling related entities, and appendix Comparison to other isolation levels p. 12 for immediate rather than all transitive read dependencies, per-user ordering, transaction-level regular-register visibility after an operation completes, and the absence of default cross-user happens-before. The completed-operation guarantee can contribute only within a deployment and read scope that retain it; the same appendix paragraph says available active-active replication gives up those recency guarantees. It covers no permitted pre-completion read-then-publish state, which must qualify under the [Noncompletion evidence rule](#noncompletion-evidence-rule) for that case and each selected branch. The foreign-key remark suggests an application-level explicit-causality technique, not a specified dependency protocol. Neither establishes closure for every invariant, chain or deployed implementation. A: naming and scoped guarantees only. Revisions 5 and 6 check those dependency passages; revision 7 reopens them and explicitly records the available-active-active recency limitation; revision 8 re-reads that p. 12 paragraph; earlier naming reads remain limited. RAMP is an implementation family, not an alias for this complete move. The full predicate requires merge validity and qualified closure of any dependencies outside the write group; neither alias implies serialisability or qualifies an arbitrary implementation. Same research group, correlated support, not independent corroboration |
| Coordination-free progress excludes dependence on operations still being performed for another transaction; this motivates the visibility-dependency qualification | A: argument read from retained [PVLDB bytes](https://www.vldb.org/pvldb/vol8/p185-bailis.pdf), printed p. 189 Definition 5, and retained [authors' SIGMOD camera-ready](https://www.bailis.org/papers/ramp-sigmod2014.pdf), file pp. 3 and 12. Definition 5 permits progress to depend on the versions read (the transaction's replica state), while excluding dependence on operations still being performed for other transactions, such as writes, locking or validation. SIGMOD p. 3 states separately that one client's transactions cannot block another client's, and that eventual commit (or voluntary abort) follows if the client can contact each requested item's partition. Contactability qualifies the latter progress conjunct, not the former non-blocking conjunct. On p. 12, Invariant 1 derives sibling-version presence from the writer placing its writes in versions in the PREPARE round before updating lastCommit. Claim 3 gives distinct arguments: PREPARE and COMMIT complete because they access local partition data without blocking on external coordination or other method invocations; first-round GET returns a lastCommit version from a previously completed PREPARE round; second-round GET uses Invariant 1 to establish that its requested sibling is already present. The following sentence on p. 3 expressly excludes one transaction causing another to abort; this motivates distinguishing a forced retry gated on another writer's pending operation from a voluntary abort. That classifier is authored synthesis, not Claim 3's own. Writer-internal protocol ordering remains, rather than a reader waiting for pending sibling delivery. These statements support independence within IC's model and RAMP-F's proof assumptions, with contactability qualifying its eventual-termination guarantee; they do not qualify a deployed protocol, its availability or this entry's releasing-event classifier. That classifier is authored synthesis. Same research group and IC already cited above, correlated support, not corroboration, new theorem support or an evidence-grade upgrade. Access is only these saved pages, not a live retrieval or authenticated publisher copy; lineage is in Mining provenance and the external register |
| The catalogue form improves selection, transfer or design cost | Hypothesis only; no application or comparison result for this entry |

**Mining provenance.** `docs/research/catalogue-coordination-a.md` CC-06,
its IC row in §1, accounting row in §5.3, obligation sections §4.1, §4.2 and
§4.6, and agent lens §8.3. The primary is Bailis et al. 2014, arXiv:1402.2237;
the register read that extended version with its appendix in full. This
admission uses that mediated access. The following are historical access reports;
this revision credits saved-page contents, not independently evidenced first
retrieval or publisher authenticity. Revision 1's producer reported spot-checking §5.1 and
§6.1 of the [official PVLDB paper](https://www.vldb.org/pvldb/vol8/p185-bailis.pdf);
it is the same authors' paper, not independent corroboration or fresh access
to the extended appendix. Revision 3 rechecks only the official PVLDB §3
merge paragraph (p. 188) and §6.1 RAMP paragraph (p. 192), and the SIGMOD
abstract/§1 (p. 1) for naming. These limited correlated reads add explicit
locators; revision 4 re-reads those same paragraphs for the assumption/necessity
distinction and established naming. These are not fresh full-paper access,
extended IC appendix access, new theorem
support, an application or efficacy evidence. The later SIGMOD p. 12 reads below
are limited access to a specific appendix page. The register
records the PVLDB noncommercial
no-derivatives licence and arXiv distribution licence: own-word summaries and
one short checked quotation are used; no source diagram, code or long passage
is reproduced. CC-06's proposed cascading-delete alternative is recorded but
not prescribed; it changes survival of a concurrent insertion (register §4.6).
The accounting row's static-labelling instrument belongs to the table/check,
not a new design move. Revision 2's separate SIGMOD RAMP paper read is limited
to its abstract and §§1–3 for terminology. Its first-page permission permits
abstracting with credit; this entry adds an own-word naming summary only,
with no diagram, code or quotation, and claims no new protocol proof or
benchmark evidence from that read.

Revision 5 rechecks official PVLDB §3 p. 188 (replica-state merge and atomic
visibility assumption, including footnote 3) and SIGMOD §2 p. 2 and Comparison
to other isolation levels p. 12 (bundling and dependency scope). These limited
correlated reads qualify attribution, not a new protocol or theorem result;
the dependency-discharge rule and its falsifier are authored obligations.
Revision 6 freshly rechecks official PVLDB §3 p. 188–189 and SIGMOD §2 p. 2
and appendix p. 12 for identity/merge context and dependency/completion scope.
This includes the named SIGMOD appendix page, not its full appendix or paper
and not the extended IC appendix. Chain, binding and workload checks remain
authored synthesis; no implementation or support grade is upgraded.
Revision 7 reopens official PVLDB §3 p. 188–189 and SIGMOD §2 p. 2/appendix
p. 12, including available-active-active recency limits and the durability
relaxation in PVLDB footnote 3. Revision 8 re-reads PVLDB §3 p. 188–189
and SIGMOD appendix p. 12 for eventual same-server visibility, server-count
illustration and dependency/availability scope. Revision 9 re-extracts
the saved PVLDB-copy pages and authors' camera-ready SIGMOD file page for attribution and chronology. Its live PVLDB
fetch was reported timed out; its live SIGMOD reachability claim has no retained
retrieval/reachability record or comparison with the saved copy and is uncredited
(access reporting corrected at revision 10). Revision 10 re-extracts PVLDB
pp. 188–189 and SIGMOD file page 12 from the same saved bytes, copied from k461/k459;
their SHA-256 equality is recorded in the evidence register, including identical
k451 scratch copies. First acquisition time, person and method are undocumented.
The SIGMOD URL names the authors' camera-ready, not a publisher copy; p. 12 is
its file page. A URL and equal digests do not establish publisher authenticity.
Revision 11 re-extracts only PVLDB printed
pp. 188–189 and SIGMOD file page 12 from them. This is no new retrieval. Revision 12 re-reads only saved PVLDB printed p. 189
Definition 5 and SIGMOD file p. 12 Claim 3 for the progress-independence distinction;
revision 13 re-reads the same two saved pages and records their scoped argument
in Evidence. Revision 14 re-extracts retained PVLDB printed p. 189 and SIGMOD
file pp. 3 and 12 for the performed-operation, contactability and
PREPARE-before-publication premises. No live retrieval or grade upgrade follows.
Revision 15 re-extracts the same retained PVLDB printed p. 189 and SIGMOD file
pp. 3/12, correcting the replica-state and two-conjunct paraphrases only.
Revision 16 re-extracts those same saved pages, separating Claim 3's local-method
argument from its first/second-round GET arguments and using p. 3's voluntary-
abort progress conjunct to motivate the authored retry classifier.
Editorial k477 re-extracts only saved SIGMOD file p. 3 for its direct
transaction-caused-abort motivation; no new retrieval or support follows.
Scratch availability and digest lineage are in the evidence register.
PVLDB fixes
the number of contacted servers, not their membership: F+1 is the example count.
These limited correlated reads add no full-paper/appendix access, new mechanism,
protocol, theorem or efficacy support.

**Lifecycle/trial rationale.** Active after full editorial admission. Untested
because no application of this exact entry is recorded. The source prototype
is source evidence, not exposure of this catalogue entry.

**Admission record.** Revision 16 author and admitter: `coordination-read-only-replica-k475`,
under the repository owner's commission for admission leaves,
`catalogue-breadth-k20`. Independence: **self-admitted**. The full entry was
read against the guide and §Entry contract/§Mining admission of
`docs/specs/decomposition-catalogue.md`. Both positive predicates, their answer
implications and unknown membership were checked; the near miss fails closure
under merge, and the contrast below fails reader participation. Transition is
triggered by existing state/consumers; no replacement, promise-dropping branch,
checkability-saving or subordinate process is prescribed. The evidence
register holds the detailed admission and disposition. Boundary effect compares
obligation boundaries and reader participation even behind unchanged APIs;
unknown reserves regroup. The typed relation keeps the consistency entry's
whole predicate. Identity allocation, immutable retries and conflicting reuse
have explicit dischargers and checks in both examples and the contract.
Cross-transaction dependencies have explicit transaction/identity/storage-read
dischargers, logical-binding/storage-version mapping, binding lifetime and legacy
qualification, required dependency closure and concurrent, completed-operation
and inventoried-chain checks. The read-cut branch qualifies every permitted state
under Result's complete contract and the
[Noncompletion evidence rule](#noncompletion-evidence-rule) where applicable,
requiring both complete wait/failure contracts and visibility-dependency independence
(the former alone is insufficient), with closure in successful results;
post-completion recency alone leaves pre-completion publication uncovered.
The separate well-formedness condition and universal
[Visibility-dependency independence](#visibility-wait-independence) rule qualify
every classified writer-publication or usable-read dependency, including
blocking, polling/retry and fail-fast gating and same-group siblings without an
earlier-record dependency. Result's removal check and Preservation's scenario
check that hard condition directly; a permitted timeout, retry or fail-fast
response is insufficient. Dual-purpose gates qualify for their visibility duty;
gates serving only retained duties keep their own qualification and full costs.
The baseline coordination owner with every relying operation's discharger
qualifies shared protection/handoff, including retained divergent paths and
identical re-inclusion. Noncompletion checks distinguish finite observations
from scoped protocol/liveness arguments and proved exclusion. Custodian/later-request
lifetime and supported divergent-operation outcomes
have explicit proposed checks. Boundary effect includes handoff, legacy
qualification and retention boundaries; quality charges their complete costs.
Read Atomic naming covers within-transaction visibility.
IC support includes the atomic-merge assumption and remains model-scoped by
authored policy; deployed failure outcomes need separate qualification. The dependency
falsifier is visibility-scoped, with retained-duty costs and failure to improve
the declared baseline problem in the full quality verdict. Self-admission
provides no independent support. K476 reviewed revision 16 and CC-07's
revision-8 editorial locator at k475. The editorial k477 locator retains this
substantive admission and its original admitter.
Revision 15 was authored/admitted by `coordination-read-only-replica-k473`
and reviewed with replica revision 8/locator k473 by k474.
Revision 14 was authored/admitted by `coordination-read-only-replica-k471`
and reviewed with replica revision 8/locator k471 by k472. Revision 13 was authored/admitted by `coordination-read-only-replica-k469`
and reviewed by k470. Revision 12 was authored/admitted by `coordination-read-only-replica-k467`
and reviewed by k468. Revision 11 was authored/admitted by `coordination-read-only-replica-k465`
and reviewed by k466. Revision 10 was authored/admitted by `coordination-read-only-replica-k463`
and reviewed by k464. Revision 9 was authored/admitted by `coordination-read-only-replica-k461`
and reviewed by k462. Revision 8 was
authored/admitted by `coordination-read-only-replica-k459` and reviewed by k460.
Revision 7 was authored/admitted by `coordination-read-only-replica-k457`
and reviewed by k458. Revision 6 was authored/admitted by `coordination-read-only-replica-k455`
and reviewed by k456. Revision 5 was authored/admitted by
`coordination-read-only-replica-k453` and reviewed by k454. Revision 4 was
authored/admitted by
`coordination-read-only-replica-k451` and reviewed by k452. Revision 3 was
authored/admitted by
`coordination-read-only-replica-k449` and reviewed by k450. Revision 2 was
authored/admitted by `coordination-read-only-replica-k447` and reviewed by k448;
revision 1 by
`coordination-atomic-visibility-k372`, reviewed by k446. All are historical,
superseded by this substantive admission.

**Revision record.** Current editorial locator at
`coordination-read-only-replica-k477` after k476 retains revision 16 and its
original k475 admission/admitter. Delete an orphaned coordinated-path sentence
and point the writer scenario at the canonical independence rule. Its universal
scope, protocol evidence, failed/unknown consequence and retained-duty checks
already bind; no applicability or check changes. The Evidence row substitutes
p. 3's direct transaction-caused-abort motivation for the indirect progress
conjunct, retaining authored-synthesis and saved-source limits. No source grade,
protocol, exposure or substantive re-admission follows.
Substantive revision 16 repeats full admission after k474.
Explicit writer-publication scope and dual-purpose visibility gates materially
repair the hard definition's reader-only/sole-purpose ambiguity. Blocking,
polling/retry and fail-fast shapes retain the same releasing-event test;
current checks and the replica composition pointer state that scope consistently.
Retained-only duties and the writer's own protocol still qualify separately;
no changed promise or protocol is introduced. Claim 3's locality versus version-
presence arguments and voluntary-abort motivation are editorial source precision,
not a grade upgrade or deployed qualification. Historical guide-restoration
records now distinguish restoration of the declaration obligation from exact
wording. The guide itself and its dependent predicates are unchanged here.
Historical substantive revision 15 repeats full admission after k472.
Making the hard visibility-dependency check explicit for polling/retry and
fail-fast gated usable results materially repairs an outcome-shape ambiguity;
a permitted response alone cannot qualify coordination removal. Blocking waits
retain the same releasing-event test. Recovery/delivery cases and the explicit
visibility-versus-retained-duty boundary clarify that existing test editorially,
including dual-purpose locks. Source conjunct/state precision and admission
history are editorial; no protocol or grade is upgraded. The guide restores
its general pre-probe declaration for every entry, omitted at k471. This is an
editorial restoration of the pre-k471 declaration obligation, not a byte-for-byte
restoration: k471's entry-quality/process-spending ownership split is retained,
with a comparison-record locator and explicit every-entry scope. It adds no new
per-entry quality predicate or question; the k471 omission itself was a real issue.
Its earlier unchanged-duty rationale proved only these two entries, not the
other entries that defer to the guide. No entry needs to duplicate the restored
guide-owned declaration. Both entries remain self-admitted and untested.
Historical substantive revision 14 repeats full admission after k470.
Making visibility-wait independence explicit as an all-route well-formedness
condition and extending Result/Preservation's direct checks to same-group waits
is material: the prior universal prose left those typed/check paths ambiguous.
The canonical independence rule now sits outside the noncompletion-only rule.
Its general pending-operation test already existed; non-exhaustive examples,
defined reader/partitions, linked summaries/falsifier and the precise performed-
operation/PREPARE/contactability source paraphrase are editorial clarifications.
The guide's entry-quality versus process-spending/exposure ownership repair
was labelled editorial: these two entries retain their own pre-probe declarations, and catalogue
Entry contract already binds all probes to process judge/spending limits and
live states to conditional transition duties. K473 corrects that historical scope:
the deleted general declaration was not proved redundant for other entries
and is restored in the guide. No routing question, replica
predicate, protocol, source grade or exposure changes.
Historical substantive revision 13 repeats full admission after k468.
The visibility-wait qualification identifies the releasing event, including
another transaction's pending write, validation, commit, lock release or client
return; unknown independence prevents applicability. This materially repairs the
completion-only condition. The aligned improvement falsifier and admission
summary have the same scope. The A support row is editorial: it makes the
existing saved-page argument and its model/protocol/access limits loadable,
without upgrading support. One guide pointer repairs duplicated probe text and
locators editorially. Revision 12 added no probe duty: the catalogue Entry
contract already binds quality-only probes to process judge/spending limits and
live-exposure conditional fields. This entry already had preservation/authority
conditions and Transition. Their full qualification at every exposed stage still
holds; the guide pointer waives none of it. No route/question, protocol, grade or
exposure change. Historical substantive revision 12 repeats full admission after k466.
The canonical noncompletion rule distinguishes preservation of permitted wait/
failure outcomes from qualification for visibility agreement removal. Waiting
on another transaction's completion stays coordinated even with a permitted
timeout; storage/partition waits still owe the complete contract. This is a
material applicability repair to the ambiguous qualifying-wait clause. Linking
local summaries to one rule, identifying published-contract progress, pointing
Quality to process-owned probe limits and moving scratch availability outside
loadable references are editorial. No route/question, protocol, grade or exposure
changes. Historical substantive revision 11 repeats full admission after k464.
Uniform positive success/progress obligations and complete wait/failure terms
repair the weaker summary branches materially. The published-contract definition
of success includes usable degraded/partial answers irrespective of status;
other responses/effects retain every applicable invariant and complete outcome
contract. This materially resolves the explicit closure/check-scope ambiguity
without authorising a changed promise. The bounded, anchored Noncompletion
evidence rule applies to each selected branch; completion/chain/binding and
handoff checks are separate paragraphs. Those locator/choice clarifications,
historical labels and saved-copy access/provenance corrections are editorial.
No route/question, protocol, support grade or exposure changes.
Historical substantive revision 10 repeats full admission after k462:
Conditions, Application, Result, Check and Example share one noncompletion
outcome rule. Successful results require closure; required success/progress
cannot rely on the earlier client's return; wait/failure needs the complete
published contract; protocol-derived exclusion is the alternative. This is a
material preservation/applicability repair. Revision 9's changed Check branch
was also material, correcting its editorial label without renumbering that
admission. Naming the regroup antecedent, making the already universal protection
inventory's example lists non-exhaustive, pointing every noncompletion summary
to the existing evidence rule and correcting retained-byte access reporting are
editorial. k464 found weaker restatements still present; revision 11 above
supersedes the uniformity claim. No route/question, protocol, source grade or exposure changes.
Substantive revision 9 repeats full admission after k460:
all listed responsibility boundaries now govern separation and conservative
regroup reservation; handoff scope/checks include every relying duty and retained
divergent-path race; the complete cost inventory reaches pre-probe limits and
improvement verdicts; noncompletion evidence distinguishes finite observations,
protocol/liveness arguments and exclusion. These are material reservation/check/
quality repairs. Changing the allowed wait/failure/noncompletion Check branch
is material (classification corrected at revision 10); server-count attribution
and chronological provenance are editorial, with unevidenced live SIGMOD access
uncredited at revision 10. The revision-7 bilateral
shared-protection retention/check and revision-8 supported-divergence rejection
falsifier are reclassified material; both already advanced their revisions.
Original editorial labels remain historical in the evidence register. Replica
revision 4/k451 and editorial k459 locator remain unchanged: its committed contrast
already qualified the atomic whole predicate. That replica classification is
historical: revision 5/k463 records that requiring satisfied quality at k457 was
a material relation restriction, retained at k459. No route/question, protocol,
source grade or exposure changes.
Substantive revision 8 repeats full admission after k458:
shared-protection handoff/dischargers across every relying attachment and intake,
qualified concurrency, permanent-noncompletion checks, selectable-lifetime
binding custody and complete dependency Boundary effect repair material gaps.
The explicit rejection falsifier for supported divergent-operation outcomes
is material (classification corrected at revision 9). Protocol-derived exclusion,
eventual same-server/source limits and access lineage, cost/quality summaries
and replica selected-predicate wording clarify existing rules editorially.
k457's expansion of dependency-boundary/unknown reservations was
material, correcting its editorial classification below without changing its
already advanced revision 7. Replica retains revision 4/k451 with an editorial
k459 locator. No protocol, application or new source grade is supplied.
Substantive revision 7 repeats full admission after k456:
pre-completion read-cut qualification, the logical-binding/storage-version mapping,
binding custody/lifetime and legacy binding qualification repair material
discharger, condition, transition and check gaps. Bilateral shared attachment/intake
retention and its explicit handoff check are
material (classification corrected at revision 9). Source limits, declared-metric
improvement scope, inventoried chain/cost summaries and whole-contract replica
composition clarify existing rules editorially. Replica retains revision 4/k451
with an editorial k457 locator. No protocol is prescribed and no exposure carries.
The dependency-owner Boundary-effect expansion and unknown reservation are
material (classification corrected at revision 8), consistently with revisions
3/4. Substantive revision 6 repeats full admission after k454:
original-binding identical re-inclusion and divergent-payload rejection, required
dependency closure through chains, cooperative construction/publication duties
and the no-improvement falsifier extend preservation/discharger/check scope
materially. Permitted concurrent versus completed-operation states, fallback to
the supported coordinated path, explicit illustration/workload scope and limited
SIGMOD appendix-page provenance clarify existing contracts editorially. Replica
stays revision 4 and already requires the complete atomic contract. No exposure
carries. Substantive revision 5 repeats full admission after k452:
cross-transaction dependency closure has an explicit storage/read discharger
and earlier-intake failure check; the positive example qualifies only same-group
specimens until that additional duty is discharged. These are material
preservation/check repairs. Read Atomic naming is scoped to within-transaction
visibility. Adding IC's atomic-merge assumption and separating its model-level
existence from deployed failure outcomes corrects attribution editorially.
Scoping the wait falsifier and separately measuring retained duties clarifies
the existing visibility-only removal and complete quality verdict. Replica's
revision-4 composition already requires the full predicate and stays unchanged.
No exposure is carried. Substantive revision 4 repeats full admission after k450:
the explicit responsibility-boundary trigger closes the unchanged-API reservation
ambiguity, and identity allocation/conflicting-reuse checks extend the explicit
preservation scope. These are material. The established name/former alias and
IC assumption-versus-necessity distinction are editorial; they change neither
route nor the conservative merge qualification. Substantive revision 3 repeats
full admission after k448:
the owner/interface-sensitive Boundary effect and typed current-unit regroup
repair campaign reservations. Naming the example's retained identity authority,
IC's model scope and exact mechanism/alias locators is editorial: existing
fresh-identity and whole-predicate conditions are clarified, not removed.
Substantive revision 2 repeated full admission after k446:
actual view merges need closure and retry/visibility qualification, illustrated
by identified contributions rather than unqualified counter increments. The
IC attribution and established-alias evidence are editorial corrections.
Routes and questions remain unchanged; revision 16 supersedes revision 15;
revision 15 supersedes revision 14;
revision 14 supersedes revision 13;
revision 13 supersedes revision 12;
revision 12 supersedes revision 11;
revision 11 supersedes revision 10;
revision 10 supersedes revision 9;
revision 9 supersedes revision 8;
revision 8 supersedes revision 7;
revision 7 supersedes revision 6;
revision 6 supersedes revision 5;
revision 5 supersedes revision 4;
revision 4 supersedes revision 3;
revision 3 supersedes revision 2's
blanket protocol-only Boundary effect.
Consumers bind the text to its enclosing VCS commit or exported content digest;
the evidence register maps the source locator. No prior exposure is carried.

**Agent premise.** IC's condition depends on transactions, invariants and
merge, not whether humans or agents write the system (T, register §8.3).
Complete inventories and a correct visibility implementation remain necessary.
Hypothesis: cheap agents can explore more protocol/representation alternatives
and can still miss implicit read contracts; no trial establishes a cost or
completeness advantage.

## Examples

**Invented positive case.** The sample registry's retained identity authority
allocates globally unique specimen/observation identities, binds each logical
intake to immutable identities/payloads for retries and excludes conflicting
reuse from this immutable path before publication; any baseline-supported
divergent operation keeps its qualified coordinated path and outcomes. Identical re-inclusion of an existing immutable
logical record, if qualified by this authority, preserves its original
identity/payload/request binding and allocates no new logical identity;
divergent payloads cannot enter this inclusion branch. The authority retains
that evidence throughout the record's selectable lifetime, including later
requests/retries/recovery, or qualifies a custodian's retention and failure/access
outcomes. The original retry bound alone cannot limit later selectable reuse.
The storage/read owner separately qualifies each publication's physical version
identity and sibling metadata; a new timestamp does not rebind the logical record.
The identity authority's protocol may coordinate and remains outside the
agreement removed for reference visibility. Transactions use those identities.
In the illustrated create-with-observation intake subset, every created
observation names a specimen published in
the same transaction's write group. There are
no deletions or overwrites. Whole valid states merge by set union, so an
observation's specimen cannot disappear. The reader follows the specimen
dependency and the visibility protocol assembles the related versions before
returning. That same-group repair must independently qualify
[Visibility-dependency independence](#visibility-wait-independence): blocking,
polling/retry or fail-fast gating of a usable read on another transaction's
still-pending sibling delivery does not qualify even with a permitted timeout,
retry or failure response. Classified writer publication receives the same
dependency test, including a gate also serving a retained duty.
Availability of the selected versions needs actual
protocol evidence; this illustration supplies none.
Intake A and intake B can publish concurrently only if retained
protection's qualified granularity or handoff allows their overlap; until that
qualifies this is a merge/visibility argument, not a concurrency claim. Returning a group
from either, or both after union, preserves the reference rule. Agreement is
retained for any separately inventoried non-confluent duty. This illustration
shows the argument only; it executes no protocol and measures no improvement.
The inventory also includes attaching an observation to an earlier specimen;
that operation remains supported on its coordinated path until it qualifies.
Attachments needing exclusion of in-flight intakes retain both sides of that
shared protection until the baseline coordination owner and every relying operation's discharger
qualify its replacement for every relying operation and duty, including
identical re-inclusion, supported divergent reuse and mixed/in-flight work; keeping only the attachment lock is insufficient. To extend the illustration, B's transaction
implementer includes the identical immutable specimen under its original logical
binding with B's new observation. The identity authority qualifies repetition and
binding lifetime; the storage/read owner qualifies the physical-version/group
mapping, publication, retry and retention. Old physical metadata is not assumed
to place the record in B's group. Alternatively that owner qualifies the read-cut path
for every permitted state under [Noncompletion evidence rule](#noncompletion-evidence-rule), with closure in every
successful result; a post-completion guarantee
alone leaves pre-completion and client-noncompletion cases uncovered. Each selected
branch qualifies by the [Noncompletion evidence rule](#noncompletion-evidence-rule).
Either branch still needs all
conditions and
workload checks; neither a writer's valid input nor the same-group illustration
discharges it. A separately inventoried observation-to-observation extension
must include all
required intermediate observations and specimens through the chain, not only the
immediately named observation.
The permitted concurrent, post-completion, binding and chain cases are proposed
preservation checks, not executed protocol evidence.

**Invented view qualification.** In an append-only measurement ledger, a
transaction publishes a fresh immutable primary row `(row-id, value)` and one
view contribution keyed by that same row identity with that value. Retries
reuse the identity and payload. A retained ledger identity authority allocates
globally unique fresh row identities and binds each logical request to its
immutable identity/payload before this path; conflicting reuse cannot enter
this immutable path. Any supported divergent operation retains its qualified
coordinated outcomes; rejection needs its existing published contract.
Its own allocation/retry protocol may coordinate and remains outside the
agreement removed for visibility. Thus two writers cannot independently
admit different values as r7: that violates the identity authority's contract,
not a case union repairs. No allocator implementation is prescribed.
A complete state has exactly one matching
contribution per primary row. Merge unions rows and contributions by identity,
and the total is the sum of those distinct contributions at the same visible
cut. Thus overlapping valid states do not double-count shared rows, disjoint
additions contribute once each, and their union keeps total equal to the sum
of its primary rows. The visibility protocol supplies dependency-complete
rows and contributions together; reading a total from a different cut fails.
This is authored synthesis using an idempotent representation, not IC's
commutative-counter implementation. Raw numeric increments are not idempotent:
another counter representation must separately establish merge closure,
once-per-logical-row contribution through retries and matching visible cuts.
Deletes, amendments, mutable total overwrites and bounds are outside this
illustration and need their own argument or coordination. No protocol is
executed and no source theorem or measured benefit is claimed.

**Invented contrast.** The same registry has a public export that reads shard
files directly and ignores transaction metadata. Its records still merge by
union, so the near miss's closure failure is absent. During partial arrival the
export can return an observation without its new specimen. Reader
participation fails: migrate the export to the visibility contract or keep its
coordinated path and the coordination it needs. Naming the writer protocol
RAMP does not repair a bypassing reader.
