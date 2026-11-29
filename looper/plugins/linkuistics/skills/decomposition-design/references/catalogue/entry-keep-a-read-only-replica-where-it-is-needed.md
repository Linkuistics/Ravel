---
id: keep-a-read-only-replica-where-it-is-needed
substantive-revision: 8
title: Keep a read-only replica where it is needed (command-side replica)
kind: re-conception
entanglements: [shared-decision, split-invariant]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [command-side replica, local read-only replica]
conditional: [requirement, transition]
---

# Keep a read-only replica where it is needed

Adapted from CC-07 of `docs/research/catalogue-coordination-a.md` in the Grove
repository: Richardson's Command-side Replica and CQRS pages (MIO), Ford et
al.'s data-access techniques (SAHP, workbook summaries), and Helland's alternate
indices (HEL07 §2). The [guide](guide.md) owns selection and questions.
Predicates, operational conditions and checks below are authored synthesis;
the cases are invented, not applications or measured results.

Contents: [Selection](#selection), [Application](#application),
[Result](#result), [Check and recovery](#check-and-recovery),
[Relations](#relations), [Evidence](#evidence), [Examples](#examples).

A consumer needs another owner's data during an operation. Instead of asking
that owner on every request, a named replica holder maintains a local read-only
projection from the owner's changes. Authoritative writes and their invariants
stay with the original owner. The holder owns replication and serving the copy;
consumers cannot edit the copied facts. A command can write its own state using
the copy only where an argument covers all inventoried invariants through the
effects of every permitted stale reading. A replica is neither a second
authoritative writer nor permission to use old data for a rule that requires
current data.

The trade is request-time independence for retained knowledge of the source's
representation, update machinery and possibly weaker freshness. During an
outage a bounded-age copy eventually becomes too old: a continuing successful
read then needs another justified contract. Independence covers only requests
the local contract can serve, not indefinite successful operation without the
source. Freshness and coherent visibility are separate obligations.

## Selection

**Entanglement.** An invented print-preview service needs page dimensions and
safe margins from a template owner. It knows that owner's representation and
calls it for every preview; the exchange breaks the preview's latency bound.
A template's dimensions and margins must come from one committed edition.
Editions are immutable and remain valid for previews after newer editions
appear. A local projection can supply a complete identified edition within
the preview's already published freshness contract. The template owner still
alone creates editions; it need not be redrawn around the preview service.

### Route: shared-decision

**Choose when:** A named consumer and source owner must know the same
changeable data representation; the consumer currently obtains that data from
the source during each affected operation, and source consultation cannot meet
the required latency or availability bounds; a named holder can maintain and
serve a read-only local projection without moving authoritative writes; all
affected outcomes can be supplied under a specified freshness, visibility and
failure contract, every permitted local reading and resulting effect preserves
the inventoried invariants, and there is prior contract-owner authorisation for every changed
published outcome; and removing those request-time calls has a qualified
benefit after replication and evolution costs. Check [the conditions](#conditions),
including the inventory, replication, outcome and quality conditions.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence), MIO's
mechanism and trade-offs motivate this predicate but establish neither its
bound test nor its preservation/authority conditions.

**Routing answer:** no.
**Question revision:** 2.
**Routing rationale:** the shared-decision question asks whether all affected
parties can consult one runtime decision owner within their required bounds.
The predicate explicitly requires that the affected source consultations
cannot. Local holders serve copies rather than consulting that owner during
those operations; update communication remains outside that request path.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing synthesis.

### Route: split-invariant

**Choose when:** A named invariant relates source-owned data to another
owner's read or command effects; checking it currently needs source data
acquired during the operation; authoritative writes stay with their source
owners; a named holder can maintain a read-only projection with specified
freshness, visibility and failure outcomes; an argument establishes that every
permitted replica reading and its resulting effects preserve every inventoried
invariant, including concurrent source changes, absence and deletion; every other affected
published outcome is kept or its change has prior contract-owner authorisation;
and the local path supplies a qualified benefit after replication and evolution
costs. Check [the conditions](#conditions), especially stale-safe effects;
authorising lag alone does not discharge an invariant.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence), CC-07's
proposed tag is narrowed here by an authored stale-safe argument.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** a stale-safe replica reading says nothing about whether
one owner could serialize all invariant-threatening operations within the
resource bounds. It may be feasible but unnecessarily expensive for these
reads, or infeasible for the complete invariant. The move changes read access;
it supplies no general write-serialization result.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing synthesis.

**Boundary effect:** separates serving the selected data from its original
source owner. Before, that owner supplies it on each affected request;
afterwards, a local holder supplies the projection and owns keeping it current.
The source still owns authoritative changes. A delivery responsibility is
separated, so the current-unit regroup counter is owed: compare combining the
existing consumer and source under one data owner, subject to their other
isolation and resource contracts. Retiring the future replica is recovery,
not that current-unit regroup.

<a id="conditions"></a>
### Conditions and route scope

All conditions apply to both routes. The split-invariant route additionally
requires a named invariant spanning source data and another owner's read/effects;
the shared-decision route still owes safety for every affected read and command.

**Signals:**

- `shared-decision`: a source schema change reaches the consumer, and a trace
  shows each request also waiting for that source outside its required bounds.
- `split-invariant`: a command needs another owner's facts to check a named
  rule, while the proposed local copy can lag changes that affect the rule.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Sources, copied facts, writers, readers, affected operations and all affected invariants with their dischargers are inventoried | Well-formedness | Start from baseline dependencies and extend as replication, mixed operation and recovery are specified. Include invariants over every affected read and command effect on either route, not only the named spanning invariant. Complete the inventory before comparing outcomes or executing a stage, and reopen it on protocol changes. Include indirect effects, absence, deletion, revocation and bypass paths. Unknown dependency or invariant scope prevents applicability |
| Each copied fact has one authoritative source and a specified identity/representation mapping; consumers do not write it | Well-formedness | Map facts to writers and projections. Replica maintenance is not authoritative editing. Resolve competing writers/meanings before copying; otherwise retain source access or choose a separate multi-writer design |
| The update and rebuild protocol supplies the declared local contents | Preservation | Specify source commit/publication coupling, snapshot-to-stream handoff, retained replay/rebuild data, missing/duplicate/out-of-order changes, schema evolution and deletion. Exercise these cases. A lost update, ambiguous snapshot boundary or resurrected deleted record fails; establish a suitable protocol before switching |
| Every served operation meets its specified freshness, visibility and failure contract | Preservation | Name age/version evidence, allowed source cuts, dependencies and missing/too-old behaviour for each operation. A recent delivery timestamp alone proves no source freshness. Preserve read-your-writes or cross-record visibility where promised; stop, fail, wait or use an authorised fallback only within that operation's contract |
| Every allowed replica reading and resulting effect preserves the inventoried invariants | Preservation | Argue over concurrent source changes, all permitted lag and failure cases, including stale absence/deletion and effects made using old facts. This applies to commands on either route, as well as the named spanning invariant on split-invariant. Complete/coherent versions alone prove no stale-safe decision. If a current allocation, revocation or limit check is needed, keep that check with its authority or retain coordination |
| Changed outcomes over application, mixed operation and recovery are authorised before exposure | Authority | Compare complete published outcomes for every inventoried operation, including freshness, success/failure, timing, ordering and retry behaviour. Any change needs its contract owner's prior decision in the [requirement record](#requirement-change). Unknown publication, effect or owner decision prevents applicability; caller readiness or no known external caller supplies no authority. Name the source/holder owners' permission to publish and store the data too |
| The local path improves the named problem within every required cost and service bound | Quality | Declare and compare per-operation/workload latency, availability, update lag, storage, update volume, rebuild and schema-change costs. Include outages long enough to exhaust bounded freshness. A cache hit rate alone proves neither preservation nor improvement. Unknown quality permits only a campaign-funded bounded probe under guide Selection step 6, with no asserted benefit or general-use verdict. Declare its baseline, workload, observation period, metrics and required limits before it runs. Apply the guide's [Bounded probe limits](guide.md#bounded-probe-limits); quality uncertainty grants neither spending nor exposure authority. |

**Contraindications and alternatives.** If a command must decide from current
capacity, consent or revocation, read/check at the authority with a protocol
that keeps the rule through the effect; a fresh-looking copy is insufficient.
Keep [coordination](entry-keep-the-coordination.md) for the required promise.
If ownership was drawn for reads and must change, consider [separating reads
from mutation ownership](entry-separate-reads-from-mutation-ownership.md)
under its full predicate. If source calls fit the bounds and replication buys
no qualified benefit, keep them. If several stores are directly dual-written
by the application, [one authoritative log with derived
views](entry-one-authoritative-log-with-derived-views.md) is a different move.
Multiple authoritative writers need an independently justified merge or
coordination contract; this entry supplies neither. A quality goal alone,
without either route's entanglement, remains unmapped.

**Near miss.** An invented ticket office copies remaining seat counts from a
venue and confirms seats locally. Each copy is internally coherent and only
the venue updates capacity, but two offices sell the last seat before receiving
the next update. Stale-safe command effects fail. Serve the capacity decision
at its authority, or establish [local rights](entry-split-a-numeric-bound-into-shares.md)
under that entry's full allocation and outcome contract. Copying a number does
not allocate rights to spend it.

**Forces.** Request paths can avoid the source; replication, source lifecycle
knowledge and coordinated schema evolution remain. Freshness can weaken and
the copy can become unusable during a source outage. Large data volume or high
update rate can outweigh saved calls. No source measures this entry's lag,
cost or effectiveness. The freshness contract must describe which operations
remain independent and for how long, rather than promising general availability.

## Application

1. Inventory sources, facts, writers, reads, command effects and all affected
   invariants with their dischargers across all stages;
   compare complete outcomes and obtain any required authorisation first.
2. Define the minimal projection, source identity/version mapping and every
   operation's freshness, coherent-read and failure contract. Supply the
   stale-safe argument for commands and every inventoried invariant; keep stronger reads
   and authoritative decisions on a path that discharges them.
3. Choose and verify the source publication, snapshot, update and rebuild
   protocol against [the conditions](#conditions). Name the source publisher,
   holder and schema/evolution owners, plus compatibility retirement criteria.
4. Build the replica beside the existing path. Compare equal identified source
   versions, not two latest readings taken at different times. Replay faults
   and verify the proposed lag/outage behaviour without exposing new effects.
5. Switch qualified operations in declared batches. Check mixed compositions
   and effects before each switch. Qualify each stopping state against current
   requirements and load, including unswitched source reads. A source path
   that misses a bound is supported only for a stated period under the contract
   owner's prior authorisation of its complete temporary outcomes. If no
   stopping state qualifies, leave the proposal unresolved before exposure;
   after exposure use the recovery rule below, including when temporary
   acceptance ends before all readers have switched.
6. Remove only the calls that the replica now discharges. Continue monitoring,
   repair/rebuild and contract-evolution checks; a new reader or source change
   reopens qualification before it is admitted to the local path.

**Transition (conditional field).** The source stays authoritative throughout;
retaining its old request path does not establish a supported stopping state.
Qualify that path and each mixed stage against the current per-operation
requirements and load; obtain prior contract-owner authorisation for any
temporary bound miss, with its period and end condition in the requirement
record. Before that period ends or its end condition occurs, qualify the
remaining readers' onward paths, or obtain a new prior contract-owner decision
for complete temporary outcomes and a new period/end condition. At the end,
the expired acceptance no longer authorises unswitched source reads. Apply
the failed-qualification rule in Check and recovery to each remaining reader;
switching a different reader does not resolve this one's missing path.
The shared-decision route's source consultations already miss a bound
in the selection frame, so they supply no unchanged supported fallback there.
Shadow replicas serve no new authoritative effects. A snapshot and stream
must cover each change once
in the resulting projection, including changes during backfill. Before each
reader switches, its content, lag, dependency and outage checks pass and any
changed published outcome is authorised. Stronger readers retain their old
path. Mixed consumers may base effects on different source versions; establish
their combined invariants and outcomes, not only per-reader catch-up. The
source and holder own the temporary compatibility path; retire it only after
all dependent readers/writes, in-flight work and replay/schema obligations are
reconciled. Retaining the old implementation does not undo exposed commands.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Required whenever any published
outcome changes at any application, migration or recovery stage. Record the
current complete promise, proposed outcome with freshness/visibility, failure,
timing, ordering and retry terms, all affected consumers, its classification
and supporting evidence, and the contract owner's prior decision. For each
temporary acceptance, also record its period/end condition, affected readers
and complete outcomes during that period. Name each reader's outcome at expiry
and the evidence qualifying its onward path, including any authorised
failure/wait path, or explicitly record that no path qualifies and the recovery
decision is unresolved. Resolve that gap before exposure of a new outcome;
recording it supplies no authority to continue after expiry. A renewal records
the owner's new decision before expiry, its complete temporary outcomes and
new period/end condition; a later decision does not retrospectively authorise
reads under an expired grant. Lists of
freshness or outage cases are examples, not an exhaustive trigger. Where
publication and effects are known and no promise changes, record that finding
instead. Unknown is not unchanged. A dropped guarantee earns no preservation
credit. Alternatives preserving the promise include the original source path
with its decision protocol, replication that actually supplies the stronger
contract, regrouping where feasible, or leaving the design unchanged. An
authorised weaker promise still needs an invariant/behaviour argument against
that revised requirement; authorisation is not such an argument. On the
shared-decision route, the original source path is a promise-preserving
alternative only after evidence requalifies it against the applicable bounds;
leaving a failing baseline unchanged records an unresolved problem, not
preservation of a bound it already misses.

## Result

**Contracts.** The source alone owns authoritative facts. The holder serves a
read-only projection with declared source versions/cuts, freshness, visibility
and failure outcomes, maintained by the specified update/rebuild protocol.
Only qualified operations lose their request-time source calls. Commands own
their effects and keep all inventoried invariants for every permitted reading.
Other operations retain the stronger path their outcomes need.

**Preserved obligations.** All inventoried invariants and unchanged published
outcomes remain owed throughout transition and recovery. Authorised drops
are separately accounted, never counted as preserved.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Supply data during a qualified request by consulting the source | Removed as a request-time dependency only for that scope; holder serves the local copy | Trace the full request, including fallback and indirect calls; distinguish local successes from too-old/missing outcomes |
| Keep authoritative facts and their write rules | Unchanged with source owners | Consumers cannot edit replicas or bypass authoritative checks |
| Publish changes and maintain/rebuild the projection | Introduced with source publisher and replica holder; existing equivalent duties move where present | Snapshot boundary, replay, duplicates/order, deletion and schema-change checks |
| Know the source representation and lifecycle | Unchanged at the consumer boundary or moved to a holder/adapter; not removed globally | A source change is mapped to affected projection and consumer versions |
| Keep invariants and the local read contract | Unchanged guarantees discharged by command/read owners with the stale-safe argument and holder protocol | Every permitted version/cut, outage, absence and resulting effect stays within the specified rule/outcome |
| Keep any published freshness or other outcome the local path changes | Dropped only on the authorised branch; contract owner decides, with no preservation credit | Requirement record covers each changed operation at every stage, including temporary periods/end conditions and per-reader expiry/renewal outcomes; stronger paths keep their promises |

**Costs and failure modes.** Storage and network amplification, publication
work, lag tracking, rebuilds, deletion propagation and schema compatibility.
Partial updates fracture a view; missed updates make it permanently wrong;
old updates can resurrect deleted facts. A replica can be coherent yet too
old for a decision. Fallback can recreate the request dependency, exceed a
bound or change a refusal into success; its complete contract needs checking.

## Check and recovery

**Preservation check.** At matching identified source versions/cuts, compare
projected contents. Then exercise the actual permitted local reads/effects
during delayed, missing, duplicate and out-of-order changes, snapshot races,
deletion, schema changes and rebuilds. Test source outage beyond the permitted
age, concurrent source changes, old/new consumers and every stronger retained
promise. Exercise temporary-acceptance expiry/end conditions with unswitched
readers: an unqualified onward replica, a source still missing its bound, no
authorised failure/wait path, and renewal obtained only after expiry. Verify
each reader's outcome against the recorded current authority; continuing under
an expired grant or exposing an unapproved outcome falsifies preservation.
An unresolved recovery decision supplies no continued authority or guaranteed
safe path. A successful stale decision violating any inventoried invariant, a
fractured result or an unauthorised changed outcome falsifies preservation. Equality
after eventual catch-up alone does not check these cases. Unexecuted checks
remain uncovered; this entry reports no executed protocol experiment.

**Improvement check.** Compare the declared workload with the baseline against
the prior quality bounds, including local service during short and prolonged
outages, lag, space, update/rebuild work and evolution costs. A qualified
request still waiting for the source, an exceeded bound or maintenance costs
that erase the named benefit falsifies the improvement. Measure local successes
and refusal/wait/fallback outcomes separately. No proof-cost saving is claimed.

**Inverse/recovery.** Before exposure, the shadow copy can be discarded while
the baseline remains available, but a source path that misses a bound leaves
that problem unresolved. Calling it a supported recovery state requires the
same current-contract/load qualification or prior contract-owner acceptance
of complete temporary outcomes for a stated period. After exposure, requalify
the source path against current requirements and load before switching.
The same qualification rule applies when a mixed stage's temporary acceptance
expires or its end condition occurs, including unswitched readers. If it
fails, keep serving the qualified replica where possible; otherwise use only
an already authorised failure/wait path and return the unresolved recovery
decision to the source, holder and affected contract owners before exposing
a new outcome. Retaining an implementation supplies no authority for a bound
violation, and this entry supplies no guaranteed safe recovery when no path
qualifies. Drain in-flight work or prove a mixed handoff, reconcile command
effects and retain all versions/update state needed
by active readers and recovery. Already exposed wrong results/effects need
forward repair with their owners. Retire the holder only after no consumer,
schema adapter, replay or recovery path depends on it. Any changed published
outcome during this recovery needs the same prior authority rule.

## Relations

For the alternatives and compositions below, qualify the named target route
and applicable typed conditions by guide Selection step 6: satisfied quality
supports qualified use; quality-only unknown can support only the owning
campaign's funded bounded probe after well-formedness, preservation and
authority qualify. This
qualification pointer does not waive a relation's distinguishing facts or
require executing unrelated target alternatives. For owed regroup, unknown
feasibility retains nomination/reservation; it is neither a fit nor a probe
verdict while preservation, authority or well-formedness remain unknown.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Link to related data instead of embedding it](entry-link-to-related-data-instead-of-embedding-it.md) | In the same comparison frame this can apply to split-invariant, not shared-decision, whose source consultation misses a bound. Only where its whole predicate holds: an embedded response carries independently identified related data, no invariant requires one consistent reading with that response, owner fetches now fit every caller's bounds, and embedding has a cost. Later source requalification opens a new comparison. It changes response delivery, not persistent replica storage; it is not this move's universal inverse |
| `alternative-to` | [Separate reads from mutation ownership](entry-separate-reads-from-mutation-ownership.md) | Ownership follows read/navigation shapes, can be redrawn around the invariant, and an ordinary query over the redrawn owners cannot serve the read. Here writes need not be redrawn; sharing a replica mechanism does not establish that predicate |
| `alternative-to` regroup | [Merge units that change together](entry-merge-units-that-change-together.md) | Current source and consumer share the changeable decision and combining them under one owner satisfies that entry's whole predicate and retained isolation/resource contracts; this is a current-unit regroup for that shared decision, not a condition required of every split-invariant instance |
| `alternative-to` regroup | [Put each invariant's state in one consistency unit](entry-one-consistency-unit-per-invariant.md) | Where a named invariant spans current source and consumer state/effects, compare combining its state and every threatening operation under one permanent owner. Its whole predicate and retained isolation/resource contracts govern qualification, including required size/write-rate bounds. This covers invariant regroup without requiring a co-changing representation decision; unknown feasibility retains the nomination/reservation, not a fit verdict. Retiring a future replica is different |
| `composes-with` | [Publish related writes with atomic visibility](entry-publish-related-writes-with-atomic-visibility.md) | Qualify the selected route's complete predicate and applicable typed preconditions under guide Selection step 6. Well-formedness, preservation and authority must be satisfied, including dependency and identity/binding dischargers, implementation/failure/retention duties and retained published outcomes. Quality must be satisfied for qualified use; if quality alone is unknown, composition is only a candidate for the owning campaign's funded bounded probe under both entries' Quality conditions, with no asserted benefit or general-use verdict. Probe spending/exposure follows the guide's [Bounded probe limits](guide.md#bounded-probe-limits). Declare the deployment comparison record before qualification: a common complete source/update/replica/read workload, observation period and required limits, with two explicitly named comparators and separate problem metrics. Compare the replica against existing source access. Compare atomic visibility against an owned coordinated replica publication/read design that prevents the same fractured observations, naming its agreement/wait, dischargers and supported contracts/costs. That comparator may be an evidenced design alternative rather than a deployed state; do not invent coordination or omit a qualified simpler alternative to manufacture a gain. Source serialisation counts only if the proposal actually removes it with source-owner authority and all its duties qualified; unchanged source coordination earns no atomic removal credit. Both entries retain their own quality conditions and falsifiers against their named comparators; no verdict is replaced by the other entry's gain. Source-access latency gain alone establishes no atomic coordination gain. If atomic's preservation or visibility-dependency independence fails/is unknown, this composition is unavailable. Replica's permitted stop/fail/wait/fallback responses preserve outcomes only within their contract; that permission cannot discharge this additional atomic condition. See atomic's [Visibility-dependency independence](entry-publish-related-writes-with-atomic-visibility.md#visibility-wait-independence). If only atomic quality is unknown, it is only a bounded-probe candidate. If atomic quality fails, the complete atomic move does not qualify. The replica may still qualify through a separately qualified visibility protocol satisfying its own complete conditions, with no claim to this composition. Charge the complete costs and retained duties of each compared design under the common workload/limits, including visibility construction/closure, binding, publication/read repair, failure/recovery, replication, lag, rebuild, evolution and transition; report which comparator each verdict uses. Atomic's evidenced coordination improvement must survive that whole-design accounting, not import the illustrative intake workload or borrow the replica's source-access benefit. These mechanism comparisons do not replace the process's campaign/migration baseline or earn campaign improvement for removing self-created scaffolding; retain atomic's [Improvement check](entry-publish-related-writes-with-atomic-visibility.md#check-and-recovery) and [Visibility-dependency independence](entry-publish-related-writes-with-atomic-visibility.md#visibility-wait-independence). The replica's publication and every relevant read actually participate in the qualified visibility/dependency protocol. An atomic source commit alone does not make separately delivered replica updates atomic; coherent visibility alone supplies neither freshness nor stale-safe commands |
| `inverse-of` | Retire the local replica and restore qualified source access (unlinked) | Only under Check and recovery's handoff, load, dependency and complete-outcome checks; not a rollback of exposed effects |
| `alternative-to` | Baseline: leave as is | Source access meets the contracts and replication adds no qualified benefit; or leave the proposal unresolved when preservation/authority is unknown, recording any existing bound miss rather than calling it a supported outcome |

## Evidence

**Origin.** Adapted replica mechanism via CC-07; predicates, necessary answers,
typed conditions, requirement/transition records, relations and checks are
synthesis. No source endorses this complete entry or its effectiveness.

| Claim | Support and limits |
|---|---|
| A command can read a local copy maintained from the provider's events, avoiding its request-time call | MIO Command-side Replica, via CC-07 and a fresh [official-page read](https://microservices.io/patterns/data/command-side-replica.html). A: argument and author's example, not a measured bound or this entry's application |
| This trades runtime calls for update/representation knowledge and potential staleness | Same MIO page, same source, not corroboration. The printed placement of staleness among benefits is a source inconsistency retained in the register; this entry treats it as a limit |
| Query-specific read-only views can be maintained from source events and can lag | MIO [CQRS page](https://microservices.io/patterns/data/cqrs.html), fresh official read plus CC-07. A, not an alias for this entry or evidence that all CQRS designs meet these predicates |
| Data-access choices depend on volume, responsiveness and update rate | SAHP chapter 10, via CC-07: Column Schema Replication and Replicated Caching, versus Interservice Communication and Data Domain. A: fictional case/workbook summaries only; no book chapter read here, no measured threshold |
| Alternate indices can lag the primary entity | HEL07 §2, via CC-07. A: argument, not a bounded-staleness protocol or proof of command safety |
| Local reads preserve a specific invariant and complete published outcomes under the stated conditions | Authored contract and proposed checks, not a source theorem or executed result. Single authority, correct replication, stale-safe effects and consumer qualification remain application obligations |
| These routes, conditions or agent use improve design/selection cost | Hypothesis only; no trial or comparison of this entry |

**Mining provenance.** CC-07, the MIO/SAHP/HEL07 access/licence rows in register
§1, their accounting in §5.3, §4.6's freshness drop, §8.1's grouped-review rule
and §8.3's agent lens. The register read MIO's pattern pages and HEL07 in full;
SAHP access was summary only. Revision 1's producer freshly read the two official MIO
pages named above, not the example's code or a production implementation.
Revisions 2 through 8 add no primary read for this entry. HEL07 and SAHP remain
register-mediated access. Source copyright/licence limits
are retained there; this entry uses own-word summaries, no source diagram,
code or quotation. Correlated pages are not independent support. POSD's follower
reads in §4.6/CC-U1 are a lead, not another read or an evidence upgrade here.

**Lifecycle/trial rationale.** Active after full editorial admission;
untested because this substantive revision has no recorded actual application.
Known uses of this exact entry: none. Source illustrations are evidence for
the mechanism, not exposure of the authored entry.

**Admission record.** Revision 8 author/admitter: `coordination-read-only-replica-k469`,
under the repository owner's `catalogue-breadth-k20` admission commission.
Independence: **self-admitted**. Full entry read against the guide and
`docs/specs/decomposition-catalogue.md` §Entry contract/§Mining admission,
including both complete predicates, necessary-answer implications, unknown
membership and the stale-effect near miss. Requirement and transition fields
apply; no replacement, narrower-proof claim or subordinate process is prescribed.
The evidence register holds its record and locator. Both predicates explicitly
cover every inventoried invariant. Requirement records carry temporary periods,
end conditions, per-reader expiry outcomes and renewal authority; preservation
checks exercise failed qualification and absent authorised paths at expiry.
The same failed-qualification rule applies to unswitched readers. Decision
and invariant regroup relations each retain their target's whole predicate.
Atomic composition qualifies the selected predicate and typed conditions under
guide step 6, retaining well-formedness, preservation, authority and actual
participation before a quality-only-unknown bounded probe; qualified
use also requires satisfied quality. The contrast uses the same rule.
Revision 8 was reviewed with atomic revision 13 by k470; its editorial k471
locator was reviewed with atomic revision 14 by k472. The editorial k473 locator was reviewed with atomic revision 15 by k474.
K476 reviewed the k475 locator with atomic revision 16. The editorial k477
locator replaces its gate restatements with the target's canonical rule;
the complete-target qualification remains unchanged.
Self-admission is not independent support. Revision 7 was authored/admitted by
`coordination-read-only-replica-k467` and reviewed by k468. Revision 6 was authored/admitted by
`coordination-read-only-replica-k465` and reviewed by k466. Revision 5 was authored/admitted by
`coordination-read-only-replica-k463` and reviewed by k464. Revision 4 was authored/admitted by
`coordination-read-only-replica-k451`; k457/k459 changed its composition wording
and k462 reviewed the retained k459 text. Revision 3 was authored/admitted by
`coordination-read-only-replica-k449` and reviewed by k450. Revision 2 was
authored/admitted by `coordination-read-only-replica-k447` and reviewed by k448;
revision 1 by
`coordination-read-only-replica-k373`, reviewed by k446. All are historical,
superseded by this substantive admission.

**Revision record.** Substantive revision 8 repeats full admission after k468.
Current editorial locator at `coordination-read-only-replica-k477` after k476
retains the original k469 admission/admitter. Composition points to atomic's
canonical independence and improvement rules instead of restating gate shapes
without their obligation scope. Complete-target qualification already includes
those rules, with retained-only duties and freshness accounted separately;
no relation predicate, condition, falsifier, grade or exposure changes.
Historical editorial locator at `coordination-read-only-replica-k475` after k474
retains the original k469 admission/admitter. The composition already qualifies
the complete atomic target. Its pointer now names writer-publication and usable-
read dependency independence for blocking, polling/retry and fail-fast gating,
including dual-purpose gates; permitted replica responses do not override it.
No replica predicate or condition changes, and no substantive re-admission,
source read, protocol or exposure follows. K473 and earlier locators are historical.
Historical editorial locator at `coordination-read-only-replica-k473` after k472
retains the original k469 admission/admitter. Composition already requires the
atomic target's complete predicate and hard dependency qualification; atomic
revision 15 makes polling/retry and fail-fast gated success explicit. No replica
condition changes. The restored guide declaration governs every entry's probe;
this entry already declares all its fields. Admission history now names k470
and k472 and the scheduled review of this locator. These are editorial repairs,
with no source read, protocol, exposure or substantive replica re-admission.
The k471 locator below is historical.
Editorial locator at `coordination-read-only-replica-k471` after k470 retains
revision 8 and its original k469 admission. Composition already qualifies the
atomic target's complete predicate and typed conditions, including failed/
unknown wait independence; atomic revision 14 makes those typed/check paths
explicit without adding a replica condition. The shared guide now identifies
entry-owned quality limits separately from process-owned spending/exposure
limits and removed the pre-probe declaration as purported duplication. K473
restores that shared declaration: its redundancy was established for these two
entries only, not every entry depending on the guide. This entry's own
declaration and all existing stage duties remain. Historical-label corrections
now also annotate k465's log and name both revision-6 material components in
the k467 mapping. These are editorial locator/ownership/record repairs, not
changed replica applicability, source support or exposure.
Composition names separate source-access and coordinated-replica comparators in
one deployment record, keeps both complete verdicts/cost accounts and states the
replica's separate qualification when this atomic move does not qualify. The
coordinated design need not have been deployed, but needs supported contracts,
coordination and costs; unchanged source coordination earns no removal credit.
This materially repairs the relation condition without redesigning either route.
Revision 6's corrected material scope includes both problem/frame designation
and joint cost/retained-duty accounting: both change replica relation-verdict
inputs. Atomic already required all actual-workload costs, so naming replica
costs did not add an atomic quality duty. These historical-label repairs are
editorial; no retroactive admission is invented. Revision 7's probe pointers
were editorial: process limits already bind through catalogue Entry contract,
and revision 6 explicitly required preservation/authority/transition
qualification at every stage. The shared guide pointer retains those duties and
separates Kept states from Cutover and exposure locators; it grants no live
exposure/funding exception. No route/question, grade, protocol or exposure change.
Historical substantive revision 7 repeats full admission after k466.
Composition retains both independent quality verdicts within one actual deployment
frame. Atomic's visibility-coordination gain and falsifiers are explicit; the
replica's source-access gain cannot replace them. This materially resolves the
relation-condition ambiguity. Revision 6's problem/frame and joint cost/retained-duty accounting change is
reclassified material for replica: both change relation-verdict inputs. Its existing revision already advanced; no retroactive admission
or exposure is invented. Process-owned spending/exposure pointers and removing
replica exposure conditions from target alternatives are editorial ownership
repairs. Live-exposure/funding policy remains unsettled; this entry grants no
permission. No route/question, grade, protocol or exposure changes.
Historical substantive revision 6 repeats full admission after k464.
Removing the extra isolation-only restriction in Quality and composition is
material: a campaign-funded bounded probe can carry live traffic only under
prior authority for that bounded exposure and full preservation/transition
qualification. Quality unknown certifies no benefit or general-use verdict.
The common replica-baseline/workload/cost frame was labelled editorial here;
revision 7 corrects that classification to material, with revision 8 making its
full problem/frame and joint cost/retained-duty accounting scope explicit: both
change relation-verdict inputs. Scoped step-6 qualification pointers clarify
existing duties editorially; revision 7 removes their replica-exposure extension. Historical labels
and the k457 classification discriminator are corrected editorially. No
route/question, source grade, protocol or exposure changes.
Historical substantive revision 5 repeats full admission after k462:
the atomic composition condition distinguishes qualified use with satisfied
quality from a quality-only-unknown candidate for a funded bounded isolated
probe under both entries' conditions. Revision 6 above removes that extra
isolation-only restriction materially. Preservation, well-formedness, authority
and actual publication/read participation still qualify first. This materially repairs the relation's
condition. The comparison baseline is the committed k451 cell together with guide step 6,
not its cell in isolation. That cell's complete transaction/merge/inventory/
reader predicates and participation already owed their dischargers and retained
outcomes; unknown well-formedness/preservation/authority already prevented
applicability under the guide. Naming those duties is editorial. k457's
unconditional satisfied-quality requirement materially restricted the guide's
quality-only-unknown probe route, retained at k459. k451's cell was silent about
that route; its intended reading is not independently established. Revision 5
resolved that ambiguity with a new admission, not a proof that every k457
addition newly narrowed k451. Their editorial labels below
are historical, corrected here; revision 5 is the new admission, without
invented retroactive admissions or carried exposure. The contrast now points
to guide step 6 and this relation for the same typed qualification rule.
No route/question, source grade, protocol or exposure changes.
Substantive revision 4 repeats full admission after k450:
expiry inputs, per-reader outcomes and renewal authority enter the requirement
record and explicit preservation checks. These are material record/check repairs;
split-invariant's complete invariant quantifier is editorial because the existing
shared conditions already required it. Substantive revision 3 repeats full
admission after k448:
the complete invariant/discharger inventory closes an applicability gap,
current-unit invariant regroup supplements decision regroup, and the end of
temporary acceptance explicitly triggers failed-path qualification. These
are material condition/alternative/transition repairs. Substantive revision 2
repeated full admission after k446:
source and mixed stopping/recovery paths require qualification, and failed
requalification has an explicit unresolved outcome. The regroup role,
inventoried-invariant summary, link-route scope and freshness illustration
correct existing records editorially. Historically k457 labelled its atomic
composition clarification editorial; revision 5 corrects that label for the
unconditional satisfied-quality restriction. k459 corrected its guide attribution
but retained that restriction and the historical revision-4 admission. At k459: guide Selection step 6 requires
the selected complete predicate and typed preconditions, and this entry's
contrast already requires the atomic target's whole predicate. The guide does
not state a universal whole-target rule for relations. The composition cell
names the selected predicate and applicable conditions, with actual protocol
participation; it neither drops a qualification nor requires executing every
alternative or recovery paragraph of the target. Revision 4
and its k451 substantive admission were retained at k459; the evidence register
records that historical locator. The satisfied-quality restriction is classified
material at revision 5/k463, superseding that retention judgment; no exposure or
support-grade change follows.
Consumers bind this text to the enclosing
VCS commit or export digest. No previous exposure carried.

**Agent premise.** Hypothesis: agents may make maintaining projections and
schema mappings cheaper. They can still overlook stale decisions, missing
events or published failure outcomes. Data volume, lag and source availability
do not depend on who writes the implementation. No trial establishes savings.

## Examples

**Invented positive case.** The preview service holds complete immutable
template editions `(template-id, edition, dimensions, margins)`. Its published
read permits a complete source cut whose age is established as at most ten
minutes, including the latest edition or absence at that cut. This bounds the
holder's source-age evidence, not an edition's creation time: an unchanged
edition committed last year can still be served after a recent source check.
An edition remains valid for preview use after a new one appears or its
listing is removed; removal is not revocation of previously published edition
data. The holder's specified snapshot/update protocol publishes complete cuts
with source-age evidence and includes listing additions and tombstones.
A preview pins one edition and uses both fields from it. A still-qualified
older cut can report absence for a newly listed template or still serve a
removed listing; both outcomes are explicitly permitted within the ten-minute
source-age bound. An update in flight leaves the prior complete cut usable
while its source-age evidence qualifies. Unknown or excessive source age gives
the published temporary-unavailability outcome, with no hidden fallback or
new successful result. This preserves the edition rule without
redrawing ownership. It illustrates duties, executes no protocol and measures
no latency benefit. The ten-minute bound is invented, not a source recommendation.

**Invented contrast.** The same preview service accepts old immutable editions,
so the near miss's stale-effect failure is absent. But its replica updater
overwrites dimensions and margins in separate visible steps. A request reads
new dimensions with old margins and produces an invalid preview. The failure
is coherent visibility, not freshness. Publish/pin complete editions under
a separately qualified local contract satisfying all replica conditions, or
qualify the complete visibility move under this entry's composition relation,
including its evidenced coordinated-replica comparator and independent quality
verdict, or retain the source path where requalified. Correctness-only visibility
can support a qualified replica without qualifying the complete atomic move. The composition relation owns its quality/probe qualification and comparison
frame; it supplies no freshness or stale-effect argument.
A subscriber's name alone supplies
no atomic-read guarantee.
