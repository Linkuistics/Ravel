---
id: let-the-provider-refuse-work
substantive-revision: 2
title: Let the provider refuse work (handshaking)
kind: re-conception
entanglements: [missing-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [handshaking]
conditional: [requirement, transition]
---

# Let the provider refuse work

Adapted from CC-36 in `docs/research/catalogue-coordination-a.md` in the
Grove repository. The register read Nygard's first-edition Handshaking extract
in full and the Shared Queue contract in the authors' PLoP 2002 paper;
neither full book was read. Both are summarise-only. This entry summarises
them and quotes the register, with access and claim limits in
[Evidence](#evidence). Examples are invented, not applications or results.
The [guide](guide.md) owns vocabulary, questions and counter-move rules.

The provider decides, before accepting an attempt, whether it can take its
work on under a stated admission rule. It either accepts under the work's
completion contract or explicitly refuses without taking that work on.
The caller treats refusal as a distinct outcome and follows a stated policy
for it. Acceptance is the point at which the provider becomes responsible
for the work; it is not necessarily a separate acknowledgement or pending
interface. This move does not introduce either of those interfaces.

## Selection

**Entanglement.** A provider and its caller have no decision about when the
provider may refuse incoming work or what the caller then does. Demand can
outstrip what the provider can serve, and requests consume capacity before
anyone decides whether to take them on. A provider's own load becomes an
unstated assumption of the caller's use of its interface. Choosing a policy
inside the caller cannot establish the provider's capacity at admission.

### Route: missing-decision

**Choose when:** A named provider receives work from a distinct caller;
no admission rule deciding when it may refuse that work has been chosen in
the interface, implementation, configuration in force or design record;
a concrete excess-demand scenario leaves provider admission and the caller's
response to refusal undecided; the provider can enforce an admission rule
and report refusal before taking responsibility for the attempt or applying
its operation's effects; every caller can distinguish that refusal from
acceptance, completion failure and indeterminate delivery and follow an
explicit policy for it; all retained invariants and outcomes are preserved,
with prior contract-owner authority for every changed published outcome; and
the complete protocol addresses a named service/capacity problem within its
required bounds. Check [all conditions](#conditions), including concurrent
admission, failure semantics, caller readiness, quality and transition.

**Predicate origin:** adapted. **Evidence:** [Evidence](#evidence), source
mechanism and authored qualifications. CC-36 supplies provider throttling
and a protocol on both sides. Absence, acceptance/effect ordering, race and
failure semantics, full outcome authority and quality bounds are synthesis.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the missing decision concerns how the provider admits
the caller's work and how that caller responds when it cannot. The route
requires these distinct parties and their undecided admission interaction,
so the omission concerns composition. A purely local absent resource rule
without a caller is outside this route. The necessary answer establishes
neither safe refusal nor a benefit; the full predicate does that. Unknown
question evidence retains this entry in the union stream.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** none. The provider already owns its work and resources,
and the caller already submits work through its interface. The move adds an
admission decision and a refusal protocol at that existing boundary. It
separates no responsibility currently under one owner, so no current-unit
regroup is owed. Extracting a new gate, queue or completion owner would be
a separately qualified transformation, with its own boundary effect.

<a id="conditions"></a>
### Conditions and route scope

Every condition applies to the one route. Unknown well-formedness,
preservation or authority prevents applicability. A quality-only unknown
can be a funded bounded probe under the guide after the other conditions
qualify; this entry grants no live-exposure authority.

An owed or published completion, protected-traffic, progress, timing or resource
bound is a hard preservation condition even when also measured for quality.
An unknown there blocks application; only additional benefit may be probed.

**Signals:**

- `missing-decision`: provider demand exceeds serviceable capacity, but the
  interface and design name no rule for declining new work.
- `missing-decision`: clients infer that a provider can take work from a
  health snapshot, with no admission decision binding that request.
- `missing-decision`: a provider's overload reaches callers as delayed or
  failed work, and nobody owns the refusal outcome or its caller response.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| A provider/caller admission decision is absent, not a known rule being revised | Well-formedness | Read the interface, code, effective configuration and design records for the named operation. A deliberately chosen rule, even one with missing caller semantics or a bad threshold, fails this absence condition; repair that known contract separately. An unset platform default is not an owner-chosen decision, but its actual queue/drop/connection-limit behaviour is part of the baseline and complete admission accounting. Unknown provenance needs discovery, not a claim of absence |
| Admission can be enforced before accepting the attempt or applying its operation effects | Well-formedness | Name the actual decision/acceptance point, load inputs, capacity unit and enforcement mechanism. Concurrent attempts must not each spend the same available capacity. A prior health check supplies no reservation; if used, qualify a binding reservation with scope, expiry and release. Include work already accepted, in flight and recovering in the accounting whenever it can consume the governed capacity. Unknown interference or uncounted paths returns enabling work |
| Refusal, acceptance, completion failure and indeterminate delivery have distinct meanings | Well-formedness | Specify logical-request and attempt identities and resolve previous acceptance, refusal or uncertainty before gating a repeat. A refusal answers only its identified attempt; it establishes no absence of acceptance/effect for another attempt of that request. Prevent delayed/duplicate copies of a refused attempt from later entering execution through retained decisions or evidenced transport/lifetime exclusion. Name refusal retention, identity reuse and how an explicitly new attempt may be admitted. Silence or response loss establishes neither refusal nor effect absence. Unknown prior state remains indeterminate; qualify discovery/custody first, rather than gating it as fresh work |
| Accepted-work continuations and releases remain possible within capacity bounds | Preservation | Distinguish new-work admission from accepted-work continuation, commit, release, cancellation and recovery paths. Reserve their future acquisitions or qualify a separately bounded control path and scheduling protocol that completes/releases accepted work without oversubscription or starvation. Gate every new-work path, including implicit platform paths; an exempt continuation still counts in capacity. Refusing a required continuation cannot strand its accepted work. Unknown progress, release or capacity safety requires qualification |
| Every caller can honour refusal without inventing acceptance or success | Preservation | Inventory callers and their downstream outcomes. Name their policy: report refusal, deliver an authorised degraded result, or defer/retry under a separately qualified bounded contract. State who retains custody of required work. For any repeat, qualify identity, effect multiplicity, ordering, retention and total attempt/load limits; an indeterminate attempt must not be repeated merely as if refused. Unknown consumer scope/readiness prevents exposure |
| Accepted work, retained invariants and all other affected outcomes remain qualified | Preservation | Inventory direct and transitive dependencies on changed resources, admission and caller policy before comparing application, transition and recovery stages. Qualify the real completion/progress protocol and refusal-path costs; admission does not cancel accepted work or prove it finishes. Preserve result, effects, failures, order, progress and resource promises outside explicitly authorised drops. Unknown scope or protocol requires discovery/qualification |
| Complete service and protocol costs meet the named need | Quality | Under the guide's bounded-probe declaration, name baseline, workload, observation period and limits for admission/response latency, accepted-work completion, refusal rate, protected traffic classes, CPU/memory/connections, retry/deferred load and caller effort. Include gate and rejected-traffic costs and pre-existing work. A refusal path that exhausts the same resource, starves required work or creates a retry surge fails the claimed benefit; source advice supplies no universal safe threshold |
| Every changed published outcome has prior contract-owner authority | Authority | Account for provider and caller outcomes at every stage, including transitional clients and recovery. Publication triggers the [requirement record](#requirement-change) even when all known consumers are inside the change or none is known. Record each responsible owner's prior decision. Unknown publication, effect or decision prevents applicability; classifying a promise alone grants no permission to drop it |

**Contraindications and alternatives.** If the provider must accept every
request under the required scenarios and its owner will not change that
promise, retain the acceptance contract and return capacity/enabling work.
If admission already has a rule, repair it as a known decision; this absent
decision route does not cover it. If only an unspecified remote wait costs
the caller its resources, compare
[a failure rule for that call](entry-state-a-failure-rule-for-a-remote-call.md)
under its independent-failure, waiting, absent-bound, release and outcome
predicate. Refusal and a bound can both be needed. If pending work needs an
owner between timing-dependent parties, compare
[an intermediary](entry-insert-an-intermediary.md) on its whole predicate;
a queue still needs its own admission and backlog contract. If several
workloads share a pool and need separately enforced shares, compare
[bulkheads](entry-give-each-workload-its-own-share-of-a-resource.md) on their
absent-share, exhaustion and enforceability conditions. Provider refusal
alone reserves no capacity for another workload. If the total protocol buys
no service benefit, leave the design as it is.

**Near miss.** An invented rendering service is overloaded and has no stated
admission rule. A designer proposes asking its health endpoint before each
submission. Two callers both observe the last free slot, then submit; the
service takes both jobs on and rejects one only after allocating its work.
The distinguishing fact is failed enforceable admission before acceptance.
The health snapshot settles neither request's admission. Establish an actual
gate/reservation protocol or keep the baseline; no refusal contract is proved.

**Forces.** The provider can control new demand with knowledge at its own
admission point; callers take on an explicit outcome and policy. That moves
work to callers rather than eliminating it. Threshold selection, concurrent
accounting, refusal overhead and starvation remain design costs. CC-36
reports that HTTP is a poor fit for Nygard's handshake, and that using a
separate health call adds connection overhead; it supplies neither a modern
HTTP protocol nor a measured result. This entry assumes no transport API.

## Application

1. Inventory the provider, callers, current admission/effect paths and all
   affected outcomes; establish the absent decision and concrete demand case.
2. Define refusal and acceptance and qualify the actual decision point,
   concurrent capacity accounting and failure semantics. State the policy,
   not just a threshold; qualify any reservation and its lifetime.
   Resolve request/attempt identity before repeat admission and exclude late
   copies of refused attempts. Count implicit defaults and reserve or separately
   qualify accepted-work continuations, releases and recovery.
3. Define each caller's refusal policy and custody/progress obligations.
   Qualify any deferral/retry independently. Obtain prior owner decisions
   for every proposed drop under the requirement field.
4. Qualify the destination and every exposed transition/stopping state before
   enabling the rule. Prepare callers before they can receive new outcomes;
   include old accepted work in the gate's accounting.
5. Enforce the rule on every governed new-work path. Refuse before acceptance
   when the rule denies admission; otherwise accept under the existing or
   separately authorised completion contract. Do not relabel later failure
   or cancellation as refusal. On missing responses, use the indeterminate
   protocol, not the explicit-refusal policy.
   A later refusal leaves earlier indeterminate attempts unresolved; callers
   cannot report that the logical request had no effect from that refusal.
6. Compare complete service and cost observations against the declared limits,
   including all callers' repeated/deferred traffic. Record the retained
   burdens and falsifying cases; publishing the rule establishes no efficacy.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Whenever any stage stops a
provider or caller delivering a published outcome, record the current
promise, proposed outcome, dropped element, classification and evidence,
affected consumers, prior decision of each contract owner and alternatives
that keep the promise. Refused work that previously completed loses that
completion, even if it would have finished within a caller timeout. A
degraded caller response can drop its own published result as well. Name
every such loss; authorisation supplies no preservation credit. If published
refusal was already permitted, establish that fact and the unchanged scope;
if nothing was published, establish that instead. Unpublished obligations
still need their responsible owner's decision for a drop. Keep the baseline
and capacity/protocol alternatives in the campaign record before choosing.

**Transition (conditional field).** Inventory all callers and admitted,
in-flight and deferred work. Qualify destination, intermediate versions and
stopping states under the same invariant, outcome, authority and cost rules.
The gate counts all work that can consume its governed capacity, including
pre-change work's future acquisitions; an empty current holding count is
not proof that those paths are closed. Carry retained
attempt decisions and outstanding continuation capacity across handoff; a
restart must not turn an old refused copy into newly admitted work. A legacy
client must not receive an outcome it cannot handle. Keep its old path only if the capacity/contract
argument accounts for that path; otherwise postpone exposure or obtain
authority for a qualified stop. Do not count a partially upgraded pair as
supported merely because either endpoint builds. Retire legacy paths only
on evidence that they can admit no unaccounted work. Qualify safe stopping
and recovery before live exposure; an unsafe overloaded baseline is no
automatic fallback.

## Result

**Contracts.** The provider makes the stated admission decision at the
qualified point. A refused attempt is not accepted work and has no operation
effect. Accepted attempts keep their qualified completion, failure and
progress contract, including their continuation/release capacity. Refusal
does not settle other attempts of the same logical request; late copies of
the refused attempt cannot execute under the qualified retention/exclusion
rule. Callers distinguish refusal from indeterminate delivery
and follow their named policy; neither refusal nor acceptance implies success.
The policy accounts for every retained or dropped outcome. No termination,
fairness, available capacity or narrower-check guarantee follows from refusal
alone.

**Preserved obligations.** All inventoried invariants and outcomes outside
the explicitly authorised drops, including accepted-work custody, effects,
completion/failure semantics and progress under the stated assumptions.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Decide when incoming work may be refused | Introduced for the provider owner; absent before this move | Read the admission rule and exercise its allowed/denied scenarios at the real decision point |
| Enforce the decision across concurrent and recovering work | Introduced for the provider's admission mechanism | Interleave arrivals, releases, old-work acquisitions and restart; check complete capacity accounting |
| Honour an explicit refusal | Introduced for each caller, as register CC-36 requires; §4.5 describes work moved to callers | Trace every caller policy and downstream outcome under refusal, including bounded deferral/retry and custody |
| Complete or report failure for accepted work, with its required effects/progress | Unchanged for the provider and existing completion owners | Qualify actual execution/recovery under required failures and progress assumptions; refusal grants no cancellation authority |
| Deliver each authorised lost outcome | Dropped by its contract owner, with no preservation credit | Compare all provider/caller published outcomes at every stage against the prior requirement decisions |
| Resolve indeterminate delivery and avoid repeated/lost effects | Unchanged where already owed; introduced wherever the new protocol creates this uncertainty, discharged by the actual caller/provider protocol | Inject lost responses and failures around acceptance; qualify identity/retention and effect multiplicity separately |

No behavioural obligation is called removed. **Costs and failure modes:**
admission synchronisation and storage, additional protocol traffic, refused
work and caller effort; rejection itself consuming scarce capacity, unfair
thresholds, retry amplification, stale readiness checks, response ambiguity
and legacy admission bypasses. A gate does not reclaim already accepted work.

## Check and recovery

**Result check.** Exercise the named workload and fault scenarios with the
actual provider/caller protocol: overlapping requests for the last capacity,
old work acquiring more, rejection storms, reservation expiry if used,
acceptance followed by response loss and crash/restart. Observe the decision
point under a lost first reply followed by a refused repeat, a late duplicate
of a refused attempt, and accepted-work commit/release at full capacity. A
false request-wide no-effect result, late admission of that refused attempt,
stranded continuation or oversubscription falsifies the respective contract.
Observe the decision point, effects, custody, caller outcomes,
completion/progress and all declared
service/cost limits. A refused attempt with an operation effect, uncounted
admission, treating silence as refusal, a caller reporting success after
refusal or a broken bound falsifies the respective contract. Finite tests
do not prove progress or completeness of the inventory; retain the argument
and uncovered fault/workload cases in the comparison record.

**Preservation check.** Compare every affected provider/caller outcome under
the same recorded scenarios against the baseline and prior authorised drops,
including transition and recovery. Successful admitted requests alone cannot
establish preservation. Refusal of formerly successful work is a drop, not
a success of the timeout entry's within-bound preservation claim.

**Inverse/recovery.** Disable or revise the gate only in a previously
qualified stopping state, preserving custody of accepted/deferred work and
every retained invariant, progress and published outcome, with authority for
changes to the newly published protocol. Restoring unconditional admission
is safe only if its overload scenario cannot occur or its outcomes are
otherwise qualified. If no safe baseline exists, stop new exposure under an
authorised contract and retain work for the accountable recovery owner;
return enabling work or forward repair. A failed quality check authorises
neither cancellation nor discard of accepted work.

## Relations

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: retain the current acceptance contract | Required work cannot be refused under an authorised outcome contract, admission is already a known decision, the actual protocol is unqualified, or the complete costs buy no benefit; unsafe baseline exposure still requires a qualified stopping state |
| `alternative-to` | [Give each workload its own share of a shared resource](entry-give-each-workload-its-own-share-of-a-resource.md) | Several workloads draw on one pool, no share was chosen, one can exhaust what another is owed, and the target's full enforcement/outcome/authority predicate holds; compare isolation of shares with provider admission. Both can be needed |
| `alternative-to` | [Insert an intermediary](entry-insert-an-intermediary.md) | Pending interaction needs mutable state neither party should own, direct timing/identity blocks their boundary and the target's whole contract fits. Buffering does not establish capacity, admission or completion |
| `alternative-to` | Caller-side circuit breaker | CC-36 names this stopgap when the provider cannot handshake. It can protect the caller under a separately designed early-refusal contract, but does not establish provider capacity/admission and is not a delivery of this move |
| `composes-with` | [State a failure rule for a remote call](entry-state-a-failure-rule-for-a-remote-call.md) | Independently qualify its whole absent-bound, independent-failure, waiting, release, cost, outcome and authority predicate. Admission or an accepted call may still be silent. Qualify its bound against a baseline whose refusal outcomes are already established/authorised; new refusal is an authorised drop relative to the old acceptance contract, never credit for keeping the old within-bound results |
| `composes-with` | [Put distribution in the interface](entry-put-distribution-in-the-interface.md) | The independent-failure, effect, caller recovery/loss and retained-key predicate all hold. Qualify the actual outcome/identity protocol, including whether and when a previously refused logical request can be admitted; a retained refusal or blind retry is not an eventual-completion guarantee |
| `inverse-of` | Withdraw or revise provider refusal under a qualified stopping contract | The complete admission policy fails its bounds or protected work; safe recovery retains custody and previously published outcomes or obtains prior authority for their changes |

## Evidence

**Origin.** Adapted Handshaking mechanism from register CC-36 (RI), with
PPP's refusal-versus-wait contract question as consistent evidence, not a
second delivery. R means the register's first-hand production-experience
grade for Nygard; A means authored argument for PPP. Neither grade is a
measurement of this entry, protocol proof or validated selection rule.

| Claim | Support and limits |
|---|---|
| Provider-side refusal and caller participation | CC-36 (RI): Nygard describes a server controlling incoming demand by rejecting work and states "Both client and server must be built to perform Handshaking." R, first-edition publisher extract read in full for this pattern, not the book. Consistent with this mechanism; no actual protocol, concurrency argument or case result in the record |
| Capacity mismatch as recognition text | CC-36 (RI): "Handshaking can be most valuable when unbalanced capacities are leading to slow responses." R; general advice consistent with the signals, not measured sensitivity or evidence of an absent decision |
| Shared Queue's blocking contract | CC-36 (PPP), Shared Queue in the PLoP 2002 paper, read in full: the register asks whether a request produces an error or waits. A; consistent with refusal being an interface decision, not evidence that any queue implements this entry's gate/caller contract. No queue implementation or blocking delivery is adopted |
| Costs and alternative | CC-36 (RI) reports HTTP fit and health-call overhead, with the extra call advised only where cheaper than a failing call; it names a circuit breaker when the service cannot handshake. R, source-reported advice, no cost figure here. A breaker is caller-side early refusal and does not supply a provider admission rule; it remains an unlinked alternative for independently designed caller protection |
| Fail fast and second-edition names | CC-35's fail-fast prediction concerns a request expected to fail; it neither establishes current capacity nor qualifies provider admission. CC-36's second-edition Create Back Pressure and Shed Load are contents-only names; no mechanism or alias from those unread texts is adopted |
| Full predicate, absent-rule exclusion, routing answer, boundary effect, conditions, obligation accounting, checks and recovery | New synthesis. They qualify the source mechanism under this catalogue's contract and the register's §4.5 caller burden. §4.2 and §4.6 supply no separate CC-36 restriction/drop row; refusal's possible loss of formerly completed work still triggers this entry's requirement field |
| Selection, checking savings, service improvement or agent transfer | Hypotheses only; no comparative result, runtime application or measured threshold for this entry |

**Kinds and overlaps.** `missing-decision` names the absent admission rule.
The proposed `caller-obligation` tag describes a burden created by this move;
CC-36 establishes no before-state of reconstructed checks or duplicated
recovery, so no route is added under that tag. A caller concerned with its
introduced policy can still find the identity. The timeout entry changes a
caller wait and explicitly excludes handshake as its delivery. Bulkheads
divide several workloads' shares; they are not required for a one-workload
provider gate. Pending acceptance's predicate requires delayed work at
another owner and a recoverable pending/observation contract; refusal alone
establishes none. The intermediary can overlap where its pending-state
predicate holds; compare its different boundary effect. Environment
assumptions require existing environments already satisfying a visible
safety rule; pre/postconditions require sequential behaviour and no excluded
relied-on input. Neither is permission to introduce a new refusal. Numerical
local-invariant entries need the actual cross-owner invariant, local
implication/fungibility and availability/quality evidence; their refusal
clauses are not a general admission entry. Separating production from
acceptance concerns a generated candidate sequence and stopping rule, not
incoming provider work. Overlap is conditional, never a claim that an extra
qualification alone excludes a neighbour.

**Mining provenance.** Exact material: `docs/research/catalogue-coordination-a.md`
CC-36, CC-35, §1 RI/PPP access and reuse, §2.1 quotation check, §4.2, §4.5,
§4.6, §5.3 PPP/RI accounting and §7/§8.1 gaps/grouped review. The register's
checked quotations are mapped in `docs/catalogue-evidence/README.md`.
Its saved source texts are not repository artifacts and do not identify
a filename behind each RI sentence; this admission relies on the register's
account and makes no fresh primary-access claim. The full first-edition
Handshaking extract is not full-book access. No second-edition chapter text,
code, diagram or long passage is copied. Handshaking names the mechanism and
is an alias; back pressure, load shedding and the governor supply no alias.

**Lifecycle/trial rationale.** Active after editorial admission; untested
because this revision has no actual application. Known uses of this exact
entry: none; no source-reported case is supplied in CC-36. The illustrations
below supply no runtime or efficacy evidence.

**Admission record.** Original author: `coordination-refuse-work-k382`.
Revision-2 author/admitter: `coordination-failure-scopes-k490`,
under the repository owner's commissioned catalogue admission leaves
(`catalogue-coordination-k38` / `catalogue-breadth-k20`).
Independence: **self-admitted** — one session, no independent support. The whole entry was
read against guide Entry form/Maintenance and specification Entry contract/
Mining admission: one complete yes predicate at missing-decision revision 1,
unknown union membership, no separated baseline responsibility, typed
conditions, prior-authority requirement branch, actual transition/recovery,
obligation dischargers, near miss and different contrast, source limits and
typed relations. The evidence register holds full admission and locators.
The grouped review k489 is triaged in k490; the evidence register records
each finding and repeated whole-entry admission. No in-session reviewer or independent
protocol/efficacy validation is credited here.

**Revision record.** Substantive revision 2: material identity/late-copy,
continuation capacity, default accounting and hard-bound qualification repairs.
Revision 1 remains historical in the evidence register. Immutable text
is its enclosing VCS commit or export digest; the evidence register maps the
source and editorial neighbour locators.

**Agent premise.** Human-era advice assumes both client and server are built
to cooperate, with protocol/capacity knowledge held by their developers. An
agent may enumerate refusal paths and generate caller branches cheaply,
but a syntactic branch establishes neither custody nor permissible lost
outcomes. Faster implementation does not establish the capacity threshold,
failure semantics or owners' authority. These are transfer hypotheses for
trials, not observed advantages.

## Examples

**Invented positive case.** A photo-preview provider currently accepts every
valid request, with no admission policy; overload exceeds its memory budget
and delays existing previews. Its owner authorises refusal of new preview
attempts under a specified capacity rule, and each publishing caller's owner
authorises displaying an unavailable-preview outcome. The proposed gate
serialises admission, reserves one accounted work unit before accepting,
counts pre-change accepted jobs through their remaining acquisitions and
refuses before creating any preview job/effect when no unit is available.
Callers report explicit refusal without retry, retain indeterminate
submissions for the separately qualified outcome protocol, and distinguish
accepted work's result from refusal. The design must still qualify every
caller, actual completion/progress, failure and recovery protocol, and
measure the declared memory, service and refusal limits before claiming a
benefit. Those checks have not been executed in this illustration.

**Invented contrast.** An archival provider accepts a finite nightly batch,
and the measured workload and service capacity fit all owed timing/resource
limits. It has no admission rule, but no excess-demand case causes a named
harm. Adding a handshake would refuse owed work and add protocol effort
without a qualified benefit. This fails quality; retain the acceptance
contract. It differs from the near miss's unenforceable admission decision.
