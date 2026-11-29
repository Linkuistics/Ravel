---
id: confine-agreement-to-a-small-consistent-core
substantive-revision: 2
title: Confine agreement to a small consistent core
kind: redraw
entanglements: [step-coordination]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [consistent core]
conditional: [transition]
---

# Confine agreement to a small consistent core

Adapted from Consistent Core in Joshi's *Patterns of Distributed Systems*,
through the Grove repository's `docs/research/catalogue-coordination-a.md`,
CC-19. That register read summaries, a publisher's sample and an index, not
chapter 25. Its CRDT report records a related commitment-core structure.
The sources support the topology; the complete selection, client contract,
failure qualifications and checks below are authored synthesis. The
[guide](guide.md) owns selection and comparison bounds. Cases are invented
illustrations, not deployments or protocol results.

Selected cluster-wide decisions move from agreement among data nodes to a
separate, small replicated owner. Data nodes request those decisions and
consume their committed outcomes. The core's own agreement remains, as do
the data nodes' duties when acting on its decisions. This changes who
participates in agreement; it does not make an arbitrary data operation
atomic, durable or coordination-free.

## Selection

**Entanglement.** An invented distributed image archive makes every storage
node join agreement on membership and assignment of new image partitions.
Adding storage capacity enlarges that agreement even though the published
metadata contract requires one authoritative assignment, rather than every
storage node voting. Metadata changes stall behind unrelated storage peers;
data replication has its own separately specified protocol.

### Route: step-coordination

**Choose when:** Selected cluster-wide decisions currently require agreement
between data-node owners; their external promise requires authoritative,
linearizable decisions, but not participation by every data node; those
decisions and their state can be isolated behind a small replicated core's
interface; every issuer of a selected decision uses that core's authority
with conflicting bypass issuers excluded; every relying client and effect
path can use committed decisions under a qualified freshness, failure and
recovery protocol; all data-level
invariants and published outcomes remain preserved; and the complete change
addresses a named cost of that decision agreement within the required bounds.
Check [all conditions](#conditions), including core qualification and client effects.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
adapted topology and authored qualification. The source's scale motivation
does not itself establish this complete entanglement predicate. Throughput may
be that agreement's cost; scale alone without this decision-agreement
entanglement remains unmapped.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** agreement on the selected decisions is required by
the external promise. The move retains it inside the core and changes its
participants; the answer concerns that decision agreement, not every data
operation or the incidental requirement that every node vote.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** depends on the baseline and delivery. Extracting metadata
decision-making from a unit that also owns data handling separates a current
responsibility. Gathering decisions already under distinct owners may instead
change only their agreement topology. Inventory the before/after duties,
including new client duties; unknown separation conservatively owes the
current-unit regroup in Relations. A newly named core alone settles nothing.

<a id="conditions"></a>
### Conditions and route scope

Every condition applies to this one route. Well-formedness, preservation and
authority unknowns prevent applicability. A quality-only unknown can qualify
for the guide's funded bounded probe after the other conditions qualify.

**Signals:**

- `step-coordination`: adding a data node changes the agreement participant
  set for metadata decisions that need no vote from that node.
- `step-coordination`: membership or placement changes wait for data nodes
  whose own data need not change with the decision.
- `step-coordination`: data-node code repeats the cluster-decision agreement
  protocol as well as its separate data-serving protocol.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The selected decision set, state, operations and relying parties are defined | Well-formedness | State the sequential decision specification, current agreement participants, every issuer and reader/effect path and each published promise. Include administrative, legacy and local-election issuers. Identify cross-decision invariants and whether one core operation must keep them together; unknown issuer scope or an unspecified control plane needs contract discovery first |
| Decisions can move without moving arbitrary data effects into their commit | Well-formedness | Write the core requests and responses. If a decision must atomically commit data at independently failing owners, metadata agreement alone cannot discharge it; retain the spanning commit or return redesign work |
| The actual core supplies its promised decision and recovery contract | Preservation | Name and qualify the implementation, consistency scope, durable commit/response point, failure model, membership changes and recovery. Node count alone proves no guarantee; distinguish a committed decision from a leader's tentative answer. A lost reply may leave an unknown outcome, which clients must resolve without a conflicting second effect |
| Every issuer of a selected decision uses the same qualified authority | Preservation | At each exposed application, migration and recovery stage, qualify the current authority and issuer use or exclusion of every conflicting bypass path. The qualified baseline remains authoritative until handoff to the core. A local election, administrative write or legacy path cannot issue a conflicting selected decision. Unknown exclusion returns enabling work before exposure |
| Every client acts on decisions safely through change and failure | Preservation | Qualify distribution, observation freshness, stale cached decisions, delayed/duplicate requests, client restart and unavailable-core outcomes at each effect owner. A committed assignment does not exclude effects from a previous assignee; name the actual authority/handoff protocol if exclusivity is required. State which activities may safely continue without contacting the core |
| Data behaviour and every affected published outcome are preserved | Preservation | Check data durability/replication, multi-owner atomicity, freshness, accepted-work completion, errors, latency and availability against the baseline promises. Retain all protocols that keep those outcomes; removing data nodes from selected metadata agreement does not remove their unrelated quorums. Unknown preservation returns enabling work |
| The complete topology addresses a named baseline problem within required limits | Quality | Name the coordination cost that fails a need; compare participant coupling, request/propagation load, latency, availability, storage, operational work and client/recovery costs. Core size and request capacity depend on the workload and fault contract. Fewer participants alone proves no improvement; apply the guide's probe declaration when quality is unknown |
| Decision, data, client and transition owners authorise their changed duties | Authority | Record the relevant ownership and scope decisions. The core is an additional dependency for selected decisions, not an implied availability waiver. Missing authority leaves a proposal; an authority decision cannot establish preservation |

**Contraindications and alternatives.** If the external promise needs a data
transaction to commit across independently failing owners, retain that
protocol. [Keep the coordination](entry-keep-the-coordination.md) is an
alternative only where avoidance has been tried or considered and fails a
promise or costs more developer effort than coordination costs in latency,
every owner can participate in one commit protocol and its latency/blocking
fit the promised bounds. If selected decisions cannot safely
wait for the core, retain the baseline or return design/requirement work.
Gossip and emergent leaders are source-named alternatives, not substitutes
for a required linearizable outcome without a separate preservation argument.
If clients cannot safely act on stale decisions, establish their observation
and effect protocol before changing topology. If the baseline already fits
every need and the core adds greater total burden, leave it as it is.

Any proposal that stops delivering a published availability, freshness,
timing, completion or atomic-result outcome is outside this preserving route.
Return a separate requirement record naming the dropped outcome, proposed
revision, classification, affected consumers, contract-owner decision and
preserving alternatives. Publication triggers that accounting even with no
known relying consumer. No preservation credit follows from that proposal.

**Near miss.** An invented payment system proposes a core that decides that a
transfer is committed, while two account owners debit and credit later.
Its promise requires those effects to commit together. Linearizable metadata
does not implement that outcome. The distinguishing fact is an atomic data
effect spanning owners, not the ability to appoint a metadata leader; keep
the existing transaction or qualify a separate spanning protocol.

**Forces.** Concentrating decision state limits the participants in its
agreement, but increases dependence on the core and its client interface.
The core can bottleneck or become unavailable; caching shifts freshness and
effect-safety work to clients. POSD's summaries advocate a three-to-five-node
core; that is a reported example, not a sizing rule. The record holds no
measured cost for this entry, and chapter-level failure handling was unread.

## Application

1. Name the selected decisions, current participants, promises and the
   coordination problem. Inventory every decision issuer and all dependent
   data effects, caches and recovery paths; retain the baseline for comparison.
2. Define the core's decision specification and commit/observation interface.
   Keep any coupled metadata change in the required atomic operation; define
   indeterminate-outcome resolution rather than equating a timeout with failure.
3. Qualify the core implementation and client effect protocol against the
   actual fault, timing and recovery assumptions. Include membership change,
   old decisions in flight, paused clients and downstream effects; qualify
   every issuer under the same authority or exclude its conflicting path.
4. Qualify the complete preservation, quality and authority conditions,
   including every data protocol that remains. Do not treat core consensus as
   proof of safe lease expiry, data durability or an exclusive resource grant.
5. Move decision state and consumers under the transition contract. Remove
   only the old participation in selected decision agreement after all its
   relying parties are safely migrated or isolated. Keep other protections.

**Transition (conditional field).** The temporary migration owner inventories
decision state, versions, in-flight requests and every old decision/effect
path. Establish a qualified handoff of the authoritative history, with no
overlap of conflicting old/new issuers or loss of acknowledged decisions.
New clients consume that history; old clients retain their supported protocol
until migrated or safely isolated. A mere copy or two simultaneous quorums
is not a handoff. Check state, authority and client effects at every exposed
stage before retiring old participation. Keep the qualified baseline as the
stopping state until cutover; if it cannot safely coexist or be restored,
return stopping/recovery enabling work before exposure. After cutover the
owner keeps the core/client composition recoverable until retirement is safe.

## Result

**Contracts.** The core owns the selected decision history and returns only
outcomes permitted by its qualified consistency/commit contract. Every
selected-decision issuer uses that authority, with conflicting bypass issuers
excluded. Clients handle stale, unavailable and indeterminate observations
under the qualified effect protocol. Data owners keep their durability, replication, atomicity
and required progress contracts. Core membership is a separate protocol
scope from the data-node participant set.

**Preserved obligations.** Every inventoried invariant and published outcome
remains. No behaviour is dropped by this entry, and no generic progress or
availability guarantee is supplied merely by installing a core.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Agree on the selected cluster-wide decisions | Moved from data-node participants to the core's qualified replicated protocol | Concurrent histories, commit responses, crash/recovery and membership changes against the decision specification |
| Join the selected decision agreement as a voting data node | Removed for migrated/isolated data nodes only; agreement itself still lives in the core | Inventory remaining voters and every bypass issuer after handoff |
| Observe and act on authoritative decisions | Moved to core-interface and client/effect owners; distribution and indeterminate-outcome handling introduced where absent | Stale/lost replies, repeated requests, paused former holders and delayed propagation at actual effects |
| Keep data durability, atomicity and other replication guarantees | Unchanged with data/protocol owners, including any remaining data quorums | Replay data failure and cross-owner scenarios under their own contracts |
| Meet required availability, timing and completion outcomes | Unchanged with core, client and data owners jointly | Unavailable core, slow member, client restart and accepted work in flight against every bound |
| Maintain and recover the new core/client composition | Introduced with operations and temporary migration owners | Capacity, membership, restoration and authority-handoff evidence |

**Costs and failure modes.** Core consensus, persistence, deployment and
membership management; request and decision propagation; client caching,
retries/outcome discovery and effect qualification; retained data protocols;
and migration/recovery work. The core can bottleneck or lose decision
availability. Conflicting issuers, tentative replies, stale assignments and
unsafe client effects defeat the composition even if core consensus is sound.

## Check and recovery

Check **preservation** against the declared decision specification and all
dependent outcomes. Exercise competing decisions, a committed update with a
lost response, core partition/recovery, reconfiguration, delayed propagation,
client restart and old work arriving after reassignment. Check actual effects
and data protocols, not only core replies. Finite fault tests cover their
tested histories; they do not prove every history or timing assumption.

Check **improvement** by comparing the baseline decision participant/change
surface with the proposed core and client surface for a named data-node
addition or metadata-policy change. Measure complete request/propagation and
recovery costs against the declared workload/bounds; record setup and
reasoning burden separately for core, clients and their joint. Falsifiers
include a changed acknowledged decision, unsafe stale effects, hidden data
agreement that was removed, a lost published outcome, or a core/client cost
that defeats the named need. No check proposed here has run for this entry.

**Inverse/recovery.** Before exposure, retain the qualified baseline. After
the core has issued decisions or clients have acted, restoration needs a
qualified transfer of the authoritative history and reconciliation of every
escaped effect; restarting the old voters from an earlier snapshot is unsafe.
If that transfer is unqualified, recover forward under the current authority
or return recovery work. An availability failure alone authorises no second
issuer or rollback of acknowledged decisions.

## Relations

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Keep the coordination](entry-keep-the-coordination.md) | The promise requires an atomic outcome across data owners, avoidance has been tried or considered and fails it or costs more developer effort than coordination costs in latency, all owners can join one commit protocol and its latency/blocking fit the bounds; metadata authority alone does not commit their effects |
| `alternative-to` regroup | Current decision and data responsibilities under one owner | If a current duty is separated or separation is unknown, compare regrouping the current units under a local contract that preserves every decision/data outcome and fits the bounds. Reserve it while feasibility is unknown; this is a scoped local candidate, not an assumed admitted predicate |
| `inverse-of` | Restore the prior decision agreement participants | Only after authoritative history, clients and escaped effects have a qualified handoff/reconciliation; not a rollback to an obsolete snapshot |
| `alternative-to` | Gossip or emergent leadership without a separate core | Source-named alternatives only where their separately qualified contracts preserve the selected outcomes; they establish no substitute for required linearizability by their names |
| `alternative-to` | Baseline: leave as is | The baseline fails no named need, core/client bounds fail, or preservation/authority remains unresolved |

The four unlinked targets are intentional local regroup, qualified recovery,
source-named alternatives without an admitted entry, and no change.

## Evidence

**Origin.** Adapted Consistent Core topology. Predicate, necessary answer,
boundary-effect classification, typed conditions, client/recovery duties,
transition and checks are authored synthesis. No complete algorithm, source
code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| A separate small consistent cluster owns cluster-wide metadata decisions for a larger data cluster | Joshi, Consistent Core, via CC-19 (A). The record's summary advocates linearizability and fault tolerance; it does not qualify this entry's actual implementation, fault model or client protocol |
| Commitment can use a stable replica subset with others reconciling asynchronously | Shapiro et al., RR-7506 §4.2, via CC-19 (reported structure, not a theorem for this entry). Its checked phrase is "a small, stable subset of replicas, called the core". The report attributes it to Leţia et al.; that cited paper was not read by the register or this session. Safe collection still needs the report's complete commitment/reconciliation conditions; this is supporting topology evidence, not a universally admitted GC variant |
| A separate core adds a dependency; bottlenecks and availability alternatives matter | POSD index/summary access via CC-19 and register §4.4 (A). The bottleneck pointer is index-level, without measured rates or chapter text. Emergent Leader's summary motivates avoiding a separate core for availability; it establishes no preservation of a required linearizable contract |
| Data nodes need no quorum protocol at all | The register reports this removal inference. Only voting in the selected decision agreement is removed here. Unrelated data durability/replication protocols and stale-effect protection remain; the universal claim is not adopted |
| Complete selection, preservation, topology/client costs and checks improve decomposability | Authored conditional proposal, without protocol proof, benchmark or application evidence. No narrower verification claim or `joint-verification` route is admitted merely because consensus has a separate owner |
| This entry improves agent selection, reasoning or transfer | Hypothesis only; no comparative application result |

**Mining provenance.** Grove repository register CC-19; §1 POSD/CRDT access
and summarise-only reuse; §4.1/§4.4 core obligation/bottleneck accounting;
§5.3 POSD Consistent Core and CRDT commitment referrals; CC-U1's placement
pointer; and §8.3's standing agent lens. POSD's Lease/State Watch primitives
are named dependencies, not qualified implementation steps here. The record's
Before and After summary sentences support the topology only. POSD chapter
25 and the report's cited Leţia paper remain unread. This session used the
register, with no fresh primary retrieval or evidence-grade upgrade.

**Lifecycle/trial rationale.** Active after admission; untested because no
actual application of revision 2 is recorded. Known uses of this exact entry:
none.

**Admission record.** Author and admitter: commissioned session
`coordination-consistent-core-k496`, under the repository owner's scope grant
for `catalogue-coordination-k38` / `catalogue-breadth-k20`.
Independence: **self-admitted**, supplying no independent support. The whole
entry is read against schema, predicate/necessary-answer implication,
conditional fields, typed targets, near miss and contrast. The durable
`docs/catalogue-evidence/README.md` in the Grove repository holds that read,
source accounting and immutable locator mapping. k496's record scopes its
narrow editorial challenge.

**Revision record.** Revision 2 qualifies every selected-decision issuer and
restores the linked alternative's full comparison, with repeated full
self-admission by k496. The register maps revision 1/k378 to this text at the
commit recording k496 and preserves its historical evidence. The generated
input digest identifies projection inputs separately. No exposure carries
forward.

**Agent premise.** Human-era advice makes an explicit agreement owner
available to many clients. An agent may benefit from implementing a client
against that contract, but still owes propagation, failure, effect-safety
and recovery reasoning. Reduced total burden is an untested hypothesis;
core capacity and availability remain costs regardless of who writes code.

## Examples

**Invented positive case.** The image archive promises one committed
membership/placement history and allows a partition-assignment request to
wait within a stated bound for metadata agreement. A qualified core owns
that history; storage nodes obtain committed assignments and use a separately
qualified handoff that excludes effects by former assignees. Existing data
replication/durability remains. A lost response is resolved against the same
request's committed outcome. Migration transfers the history and isolates old
issuers before new assignments escape. Compare metadata participant coupling
and complete costs against the baseline. These are stipulated conditions,
not a demonstrated protocol or improvement.

**Invented contrast.** Another archive has the same separable decision and
safe client contracts, but rare metadata changes already meet every need
under its existing agreement. A separate core deployment, propagation and
recovery regime exceed its operations budget. Unlike the near miss, the
failing fact is total cost, not a missing atomic data effect. Retain the
baseline; a smaller voting set alone supplies no useful decomposition result.
