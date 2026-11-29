---
id: fence-a-replaceable-role-with-epochs-and-leases
substantive-revision: 2
title: Fence a replaceable role with epochs and leases
kind: re-conception
entanglements: [split-invariant, missing-decision]
origin: new-synthesis
lifecycle: active
trial: untested
admission: self-admitted
conditional: [transition, requirement]
---

# Fence a replaceable role with epochs and leases

This deliberately combined move is new synthesis from Generation Clock and
Lease in Joshi's *Patterns of Distributed Systems*, as recorded in the Grove
repository's `docs/research/catalogue-coordination-a.md`, CC-09. The register
read summaries, a publisher's sample and an index, not the pattern chapters.
The source supports the primitives, not this combined protocol or its efficacy.
The [guide](guide.md) owns selection and bounded probes. The cases are invented,
unexecuted illustrations; no algorithm or deployment is certified here.

The move replaces an unqualified claim to a role with an issued, expiring grant
bound to a monotonically increasing epoch. Every protected effect is accepted
only under the grant's qualified receiver-side rule. A paused or disconnected
holder may still believe it holds the role. Its belief, and its promise to stop,
are insufficient evidence for a receiver to accept its effects. Lease renewal
and receiver fencing have different jobs; neither substitutes for the other.

## Selection

**Entanglement.** A job coordinator selects a worker, but a paused worker can
resume after replacement and send results or writes. Grant state, worker state
and effect receivers jointly determine whether those effects are allowed.
Waiting forever for the old worker strands the role; replacing it without an
acceptance rule permits stale effects. The concern is this authority invariant,
not merely a slow call or concurrent mutation within one execution context.

### Route: split-invariant

**Choose when:** A named invariant constrains the effects of a replaceable
role across its grant issuer, holders and receivers; pauses, disconnection or
restart can leave an old holder acting after replacement; both bounded tenure
and rejection of stale effects are needed; issued grants can bind a unique
holder and role scope to increasing epochs and finite tenure; every protected
effect can pass a qualified grant-and-epoch acceptance rule at its effect
owner; and the actual protocol preserves the invariant, complete published
outcomes and required progress through renewal, replacement and recovery.
Check [all conditions](#conditions), including the cutover and quality evidence.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
primitive support and authored combined selection; no source states this whole
predicate.

**Routing answer:** either.
**Question revision:** 2.
**Routing rationale:** the predicate does not decide whether one owner can
serialize every invariant-threatening operation within resource bounds. Such
an owner may still need grants for external effects of replaceable workers;
several effect owners may instead enforce the qualified protocol. Both facts
are admitted, so both known streams and their unknown union contain the entry.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: missing-decision

**Choose when:** A necessary rule for accepting effects from a paused,
disconnected or replaced holder is absent from a named role's design; that
omission leaves its holder, grant issuer and effect receivers without a safe
replacement contract; both bounded tenure and stale-effect rejection are
needed; issued grants can bind a unique holder and role scope to increasing
epochs and finite tenure; every protected effect can pass a qualified
grant-and-epoch acceptance rule at its effect owner; and the actual protocol
preserves the authority invariant, complete published outcomes and required
progress through renewal, replacement and recovery. Check
[all conditions](#conditions); a known but defective rule belongs under the
invariant concern rather than this absent-rule route.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
authored omission scenario, with the same limited primitive support.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the omitted rule governs composition between issuer,
holder and receivers, rather than an absent local decision alone.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** parameter-dependent. Compare the actual baseline owners
of grant issue, replacement and effect acceptance with the proposed owners.
Moving an acceptance duty out of one existing coordinator to independent
effect owners separates a responsibility and owes the current-unit regroup.
Adding a grant representation to already separate owners, without separating
any baseline duty, owes none. Unknown ownership or duty movement conservatively
reserves the regroup; merely calling parties issuer and receiver proves no
separation.

<a id="conditions"></a>
### Conditions and route scope

All conditions apply to both routes. A hard-condition unknown prevents use;
quality-only uncertainty can fund a bounded probe under the guide, after the
hard conditions and every exposed transition stage qualify.

**Signals:**

- `split-invariant`: replacement permits both old and new holders to send
  effects, and their receivers cannot establish which effects are allowed.
- `missing-decision`: the design allows role replacement after a pause or
  disconnection but states no rule for accepting the old holder's effects.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Both tenure reclamation and stale-effect rejection serve a named role invariant | Well-formedness | State the invariant, role/resource scope and failure model. If only one job is needed, qualify its separate mechanism instead; this composite is not a mandatory package |
| Every grant issuer, holder, effect owner and bypass path is inventoried | Well-formedness | Trace all effects and dependencies, including downstream effects, queued/in-flight work and recovery paths. Establish the inventory before comparing outcomes; unknown paths prevent qualification |
| Grant issue and renewal have one qualified authority history | Preservation | Name the issuer/protocol, holder binding, scope, durable increasing epoch state and permitted renewals. Establish how concurrent issue, restart, conflicting holders, lost replies and epoch reuse are excluded or handled; a locally incremented number is insufficient |
| Every protected effect checks authority as it takes effect | Preservation | Each effect owner qualifies its atomic check/effect or equivalent exclusion protocol, durable receiver state and outcome on stale/unknown grants. A higher number observed by one receiver does not fence another; a check before a pause does not fence a later effect |
| Expiry and replacement preserve the invariant under the actual timing model | Preservation | Name clock/elapsed-time assumptions, uncertainty bounds, pauses, restart and renewal races. Qualify the actual lease protocol and safe reassignment boundary, including accepted work in flight. A holder's local timeout or an unread index entry supplies no safety proof |
| The actual protocol preserves every affected invariant and required progress | Preservation | For the inventoried scope, give protocol evidence for all permitted histories, including old/new overlap across receivers and permanent failure. Neither monotonically increasing receiver state nor finite fault tests alone establishes global exclusivity or required completion |
| Every affected published outcome is kept or its change has prior contract-owner authorisation | Authority | Inventory operations whose outcomes depend directly or transitively on changed grants, state, checks or protocols, including rejection and already accepted work. Establish publication and effect evidence at every application/recovery stage; fill the requirement record for every change. Unknown publication, effect or necessary owner decision prevents use |
| The complete change improves the named baseline problem within required limits | Quality | Before a probe, record baseline/workload/period/metrics/limits. Compare stale-effect exposure or stranded-role duration and all required latency, availability, throughput and resource limits. Include issue/renewal coordination, receiver checks, retained protocols, migration and recovery costs; no universal lease duration or gain is given |
| Each exposed mixed state and stopping/recovery path qualifies the same duties | Preservation | Account for legacy tokenless effects, persistent state, delayed old messages and irreversible downstream actions. Supply a supported stopping state before exposing it; otherwise return transition enabling work |

**Contraindications and alternatives.** If effect owners cannot enforce the
rule, keep a qualified baseline exclusion protocol where present, otherwise
return the [transition enabling work](#conditions) before exposure;
cooperative holder shutdown alone is inadequate. If expiry assumptions cannot
be established, retain a qualified explicit handoff/exclusion protocol without
lease reclamation, as a named separate alternative. If only local concurrent
mutations are the concern, [single writer](entry-single-writer.md) is a
candidate only under its full invariant/request-form/read/throughput predicate;
it supplies no distributed succession or fencing protocol. If one current
owner can discharge the complete invariant, nominate the regroup below.

**Near miss.** A receiver records the largest epoch it has seen, but lets a
request check that value, pause, and later write without requalification.
Meanwhile it accepts a successor's higher epoch. The resumed write passes its
earlier check yet violates the promised exclusion. The distinguishing fact is
the effect-time condition: a token comparison alone does not satisfy it.

**Forces.** Reclamation bounds how long a role can remain stranded; fencing
puts stale-effect enforcement at effect owners. Issue, renewal and replacement
still need coordination and authority. Source summaries give no measured costs
or complete failure protocol. The claims about this combined balance are ours.

## Application

1. Inventory the role, its invariant, every effect path and affected operation,
   baseline duty owner and complete published outcome before designing the move.
2. Assign the grant authority, holder and effect owners. Specify holder/scope
   binding, persistent epoch history, lease issue/renewal/expiry, unknown outcomes
   and each receiver's acceptance rule with named dischargers.
3. Qualify the actual protocol under the stated failure/timing model, including
   effect-time fencing, global invariant implications, successor cutover and
   old work in flight. Return missing protocol evidence as enabling work.
4. Preserve complete outcomes or obtain the required prior owner decisions;
   qualify transition, stopping/recovery and quality evidence before exposure.
5. Introduce grants and enforcement through qualified mixed states. Retain any
   existing exclusion until every relying effect path qualifies; issuing tokens alone
   permits no removal. Observe the declared checks and stop within funded limits.
6. Retire legacy paths only on evidence that delayed, restarted or unmoved
   holders cannot produce unqualified effects. Record remaining duties/costs.

**Transition (conditional field).** Existing deployments may include tokenless
callers, old grants, receiver watermarks and already admitted work. Retain the
baseline guard where present until every path's handoff and late-effect
exclusion qualify. The baseline protocol owner, or an assigned transition owner
where no guard exists, owns mixed enforcement and establishes the evidence for
retiring legacy exclusion. Without a qualified guard, the
[mixed-state and stopping conditions](#conditions) prevent exposure.
Draining, cancellation or delaying accepted work must preserve its published
outcome or have prior authority. A mixed state is not supported merely because
new clients send tokens. No particular deployment ordering is prescribed as
universally safe.

**Requirement change (conditional field).** Any affected operation whose
complete published outcome changes at any stage requires a record with its
current promise; proposed revision, including timing/order/retry/failure terms;
classification and evidence; affected consumers; authorising contract owner and
prior decision; and alternatives that keep the promise. Stale rejection, renewal
failure, expiration, handoff waits and cancellation are possible triggers, not
an exhaustive list. Record established unchanged/unpublished outcomes instead
where appropriate. A changed outcome is dropped, with no preservation credit;
record existence or invariant safety alone supplies no authority.

## Result

**Contracts.** The issuer owns qualified grant and epoch history; the holder
renews within that protocol and stops relying on unqualified authority; each
effect owner enforces the qualified grant/scope/epoch rule as effects occur.
Actual lease timing, replacement and in-flight protocols discharge the named
invariant and progress. This contract does not promise exactly one believing
holder, eliminate coordination, implement election, or define commit policy.

**Preserved obligations.** Preserve every inventoried invariant and complete
outcome not changed with prior authorisation, including accepted work.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Exclude effects not authorised under the named role invariant | Moved to effect owners' qualified acceptance/exclusion rules; retained protocols remain counted | Old/new overlap, stale/unknown grants, check/effect races and all bypasses |
| Issue, bind and persist role authority without conflicting reuse | Introduced where absent; grant authority discharges it through the named protocol | Concurrent issue, restart, renew/reassign races and scope/holder confusion |
| Renew tenure and safely reclaim it | Introduced where absent; holder renews, authority and effect owners enforce the qualified expiry/cutover protocol | Pause beyond expiry, lost renewal replies and admitted work at replacement |
| Preserve global invariants and required completion across owners | Unchanged; actual protocol's named participants still discharge it | Protocol argument with failure/timing assumptions; finite tests supplement it |
| Detect failure, choose a successor and establish commit semantics | Unchanged where required; named existing owners/protocols retain these jobs | Explicit retained-duty inventory; grants alone discharge none |
| Deliver each affected published outcome | Unchanged where preserved; dropped only on prior owner-authorised change | Complete outcome inventory and requirement decisions at every stage |

**Costs and failure modes.** Authored cost inventory: grant-store dependency,
renewal traffic, persistent state/checks at receivers, expiry-induced loss of
service, stranded or in-flight work, mixed-version enforcement and recovery.
Missed effect paths, lost/rolled-back authority state, unsupported clock bounds,
conflicting renewals or an effect after an earlier check defeat the contract.
The register reports no measurements for this combined move.

## Check and recovery

Check result/preservation with the actual protocol argument and targeted traces:
old holder pause/restart, delayed effects, divergent issue/renewal outcomes,
expiry during admitted work, receiver recovery and old/new overlap across every
effect owner. Compare complete outcomes through transition and recovery.
Falsifiers include a bypass, acceptance outside qualified scope/tenure, epoch
reuse or loss after restart, late work invalidating cutover, an unsupported
global-invariant inference, or required progress not established. Finite tests
observe bounded histories; they do not prove timing assumptions or liveness.

Check improvement against the declared baseline problem and full quality limits,
including retained coordination and one-time transition/recovery. A shorter
nominal lease or more components supplies no benefit evidence.

**Inverse/recovery.** Where a qualified baseline exclusion/handoff exists,
restore it before removing grants or receiver enforcement; otherwise return
the [stopping/recovery enabling work](#conditions). Account for every current/delayed
grant and accepted effect. Preserve epoch history needed to reject old work.
Exposed effects are not undone by deleting a token; irreversible effects require
forward repair under their published contract or escalation. Unsupported
recovery prevents exposure; no unconditional rollback is offered.

## Relations

Named targets without admitted entries are deliberate unlinked alternatives.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | [One consistency unit per invariant](entry-one-consistency-unit-per-invariant.md) | Owed on baseline duty separation or unknown; nominate current units under this target's full predicate: one permanent owner can hold all invariant state and perform every threatening operation within required write-rate/size bounds. If that predicate cannot qualify the grouping, use a scoped local regroup contract under the guide's Counter-moves; a role name alone proves no fit |
| `alternative-to` | Explicit handoff with retained exclusion, without lease reclamation | Tenure timing cannot qualify, but a separately evidenced exclusion/handoff preserves the invariant and required progress; mere holder cooperation does not qualify it |
| `alternative-to` | [Single writer](entry-single-writer.md) | Only for local concurrent mutation satisfying that entry's complete named-invariant, genuine-write, request-form, reader/preservation and rate/latency conditions; role replacement still needs its own qualified policy if present |
| `alternative-to` | Baseline / no change | Grant, effect-time, expiry, outcome, transition or quality qualification fails or remains unfunded; no independent lease/fencing protocol is assumed |
| `inverse-of` | Restore qualified baseline exclusion before retiring grants | Only where that qualified baseline exists and late grants/effects and accepted work are accounted for; otherwise return stopping/recovery enabling work. Preserve necessary authority history; irreversible effects need forward repair |

## Evidence

| Claim | Support and limits |
|---|---|
| Increasing generations distinguish messages from a deposed leader | POSD, Generation Clock via CC-09 (A: Advocacy, textbook assertion, or argument without reported evidence). CC-09 jointly lists summaries and the publisher's sample without mapping sentences to a text. The record's after-state rejects lower generations and mechanics persist the generation beyond reboot in the write-ahead log. This supports the primitive, not effect-time atomicity, globally current knowledge or the combined contract |
| Finite grants expire and may be renewed | POSD, Lease via CC-09 (A, same legend and sentence-attribution limit). The record states expiry and holder renewal. It quotes: "The node can renew the lease before it expires". It supplies no complete clock, effect-exclusion or replacement protocol. Time-measurement dependence is the pass's index reading, not a checked lease-safety theorem |
| Both jobs belong in one qualified role/effect contract | New synthesis. No checked source text states this composite or removes a global single-holder obligation. One receiver noticing a higher epoch supplies no evidence that all effects of every old holder are fenced |
| Predicates, answer implications, boundary effect, conditions, steps, obligation accounting, requirements, checks/recovery and examples | Authored synthesis. Necessary safety/progress/outcome/transition duties are not credited to POSD's unread chapters; the admission read supplies no proof of a proposed implementation |
| Known uses and alternatives | CC-09 names Kafka, ZooKeeper, Cassandra and Raft for Generation Clock, and ZooKeeper, etcd and Chubby for Lease, from index entries only. These are not uses of this composite. Emergent Leader's split-brain price and Gossip/Emergent Leader's lack of a core are register-level alternative notes, not qualified alternatives preserving this entry's invariant |
| Selection, transfer, performance or proof-cost improvement | Hypotheses only; no actual application or comparative result |

**Mining provenance.** Exact material: `docs/research/catalogue-coordination-a.md`
CC-09, CC-10, CC-19, §1 and §5.3; §4.4 supplies CC-19 topology context,
while §4.1 names no CC-09 destination. Access is register-mediated:
Joshi's site summaries, publisher's sample and book index, no pattern chapter
or fresh primary retrieval. POSD is summarise-only; wording is not adapted.
The short quotation is the register's checked quotation, attributed to Lease.
Consistent Core topology belongs to CC-19, not a required topology here; Gossip
and Emergent Leader are not admitted from their names. The inference that the
single-holder obligation disappears is rejected; the invariant remains owed.

**Lifecycle/trial rationale.** Active after editorial admission, untested.
Known uses of this exact combined entry: none. No deployment is qualified by
this admission.

**Admission record.** Author and admitter: commissioned session
`coordination-epochs-and-leases-k479`, under the repository owner's admission
scope for `catalogue-coordination-k38` and `catalogue-breadth-k20`.
Independence: **self-admitted**. The whole form was read, both full predicates
and their necessary-answer implications checked, and the effect-time near miss
distinguished from the positive illustration. The evidence register holds the
record. This integrates review `coordination-epochs-and-leases-k478` of
revision 1; self-admission gives no independent support for revision 2.

**Revision record.** Revision 2 links the qualified admitted regroup target,
names the temporary transition owner and clarifies the absent-baseline stopping
case. Full admission repeats; source-attribution corrections are editorial.
Revision 1 was first admitted by `coordination-epochs-and-leases-k376`.
Consumers identify text by the enclosing VCS commit/export digest; the evidence
register maps its locator. Both revisions remain untested.

**Agent premise.** Agents can propagate token fields and copied prechecks
quickly; that may hide a missing effect-time guard, timing assumption or bypass.
Making these duties explicit may help independent reasoning. This is a trial
hypothesis, not evidence that generation makes a distributed protocol safe.

## Examples

**Invented positive case.** A render coordinator assigns a job to worker A
under an expiring grant at epoch 7. An object-store acceptance transaction
checks the job/holder binding, authoritative grant validity and epoch together
with publication. The actual store/issuer protocol establishes safe expiry,
renewal and successor handoff under its stated timing/failure model, including
accepted publications and all other effect paths. After a qualified handoff,
worker B receives epoch 8; paused A's later publication is rejected at effect
time. Its published outcome permits that rejection and resubmission, and
required completion remains established by the protocol. These are stipulated
qualification premises, not an implemented lease algorithm or an observed gain.

**Invented contrast.** A maintenance worker holds a local expiring grant but
commands a physical actuator that cannot enforce grants. It checks the time,
pauses, and commands the actuator after a successor takes over. Increasing
epochs in the coordinator do not stop that effect. The effect-owner condition
fails: retain a qualified physical interlock/exclusion or redesign the protocol.
The near miss instead has an enforceable receiver with an incorrectly timed
check. Neither case qualifies this move.
