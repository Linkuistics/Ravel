---
id: accept-now-and-complete-later
substantive-revision: 3
title: Accept now and complete later
kind: re-conception
entanglements: [step-coordination]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
conditional: [requirement, transition]
---

# Accept now and complete later

Adapted from Richardson's Self-contained Service, through the Grove
repository's `docs/research/catalogue-coordination-a.md`, CC-20. The source
illustrates pending acceptance followed by asynchronous work and a later
status query. This entry makes that interface change concrete; the complete
admission, execution, observation and recovery qualifications are authored
synthesis. The [guide](guide.md) owns selection and comparison bounds.
Examples and proposed checks below are unexecuted illustrations.

Return an acknowledgement of accepted work with a stable operation identity,
then execute the work and expose its outcome separately. Acceptance commits
responsibility for the work under a stated contract; it reports neither
business success nor a completed effect. Completion may still need agreement
among its owners. Only its position before the submission response changes.

## Selection

**Entanglement.** An invented document-export provider waits for a separate
rendering owner before returning from submission. A renderer outage prevents
acknowledging work that the provider could safely record and run later.
The submission handler also owns reporting the final result; callers receive
no operation handle or separate way to discover that result.

### Route: step-coordination

**Choose when:** A named submission currently waits for work at another owner
to complete before responding, coupling its response to that owner's timing
or availability; acceptance can be established without waiting for those
completion owners; the provider can commit a recoverable pending operation
with a stable identity, qualify its later execution and expose its outcome
under a separate observation contract; consumers can use acceptance followed
by outcome discovery; every affected invariant and complete published outcome
is preserved or its change has prior contract-owner authorisation; and the
whole composition addresses a named response-coupling problem within its
required bounds. Check [all conditions](#conditions), especially admission,
progress, outcome discovery and publication-based authority.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
adapted interface move and authored qualification. MIO supplies the pending
interface example, not this full preservation or availability predicate.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** applicability does not settle whether ordering or
agreement is required by the external promise. A published complete-result
response requires that order (`yes`), and later execution may independently
require agreement. An incidental submission wait establishes `no` only when
the scoped evidence also excludes promised ordering/agreement. Keep `either`;
changing response order does not make completion independent.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** compare actual duties and interfaces. When one handler
owns execution through completion and reporting it in the submission response,
admission, later execution and later observation become separate contracts;
the consumer takes on subsequent outcome discovery. That separates a current
responsibility even if implemented in one process. When these duties and
interfaces are already separate and only an incidental wait is removed, no
current responsibility is split. Inventory the baseline owners and contracts;
unknown separation conservatively owes the current-unit regroup in Relations.
Renaming a remote completion owner as part of admission removes no dependency.

<a id="conditions"></a>
### Conditions and route scope

Every condition applies to the one route. Unknown well-formedness,
preservation or authority prevents applicability. A quality-only unknown can
be a funded bounded probe under the guide after those conditions qualify.

**Signals:**

- `step-coordination`: submission responses fail or wait when a later-work
  owner is unavailable, although the accepting provider could record work.
- `step-coordination`: one request handler waits through another owner's
  completion solely to put that outcome in its response.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| Submission, acceptance, completion and observation are separately defined | Well-formedness | Name each owner, state transition, interface and dependency, and what accepted means. Distinguish rejected, indeterminate acceptance, pending, successful and failed completion; add cancellation or expiry only with their actual contracts. An undefined job lifecycle needs contract discovery first |
| Acceptance needs no response from a completion owner | Well-formedness | Trace validation, data reads, reservations, admission storage and acknowledgement. Qualify all retained admission dependencies under their own fault model. If a remote decision is necessary to accept safely, keep that wait or return enabling work; a queue label establishes no independence |
| An acknowledgement binds recoverable accepted work to its identity | Preservation | Qualify the actual admission commit/acknowledgement point, payload binding, storage and dispatch/recovery handoff under the stated failures. Crash between recording, scheduling and responding must neither lose acknowledged work nor invent acceptance. A lost acknowledgement is indeterminate acceptance, not proof of rejection |
| Repeated submissions and attempts preserve every required effect | Preservation | State logical-request identity, retention/reuse lifetime, different-payload handling and how a caller resolves a lost acknowledgement without creating another operation. Qualify worker retries, crash after an effect and before recording its outcome, and all external effects under their required multiplicity/order rules. An idempotent status write proves nothing about a repeated external effect |
| Execution context and client abandonment preserve the owed contract | Preservation | State whose permissions, tenant/quota and input state/version govern deferred effects, and whether they are captured at acceptance or checked later. Qualify intervening revocation/state changes and baseline cancellation, expiry, timeout/disconnection and continuation semantics. Unknown rules return contract discovery; changed published outcomes need prior authority under the requirement field. Neither continuing nor stopping on abandonment is a default |
| Required completion and progress remain qualified | Preservation | Inventory business invariants, all-or-nothing/compensation/isolation duties, execution order, timing and accepted-work obligations. Name the actual worker/participant protocol, fault assumptions, retry limits and recovery/escalation owner. Required progress needs an argument under those assumptions; a durable pending row or finite successful test supplies none. Completion cannot silently depend on the submitting client's return |
| Every consumer can discover and use the outcome it is owed | Preservation | State status freshness, authorization to observe, delivery/query failure outcomes, retention and terminal-state meaning, including a client disconnected beyond retention. Pending or acceptance must not be interpreted as success. Preserve every owed outcome or obtain prior authority under the requirement field; inability to enumerate consumers keeps the legacy path available |
| Every affected published outcome is accounted for before exposure | Authority | Inventory direct and transitive dependants, including other commands/readers affected by pending states, and compare all application, migration and recovery stages. Publication triggers the requirement record even when no relying consumer is known or all consumers are inside the change. Unknown publication, effect or owner decision prevents applicability; readiness to poll authorises nothing |
| Complete costs and outcomes address the named need | Quality | Declare baseline, workload, observation period, response and completion metrics, and limits for admission availability, backlog/storage, worker capacity, status load, recovery and caller effort. Include retained completion coordination and transition costs. No shorter-response or availability benefit follows from returning pending alone; quality-only unknown uses the guide's probe limits |

**Contraindications and alternatives.** If the published final result
within the submission call stays owed, because its owner will not revise that
promise, whoever currently relies on it, keep the synchronous path. Regroup current participants under a preserving local
contract where feasible; the local regroup in Relations is not a universal
merge-entry match. If the only need is a bound on an unspecified remote wait,
[state a failure rule for that call](entry-state-a-failure-rule-for-a-remote-call.md)
under its whole predicate; a timeout need not accept recoverable work.
If safe acceptance or completion remains unknown, return that enabling work.
If pending semantics are already satisfactory and only caller recovery is
duplicated, [put distribution in the interface](entry-put-distribution-in-the-interface.md)
under its independent-failure, keyed-effect and retention predicate. If total
cost exceeds the benefit, retain the baseline.

**Near miss.** A warehouse's release call must confirm another owner's safety
inspection before the caller may dispatch a parcel. Recording a pending
request would be feasible and cheaper, and the caller could query status,
but the contract owner refuses to change the published in-call clearance.
The distinguishing fact is failed outcome authority. Keep the final-result
path; acceptance alone is no clearance.

**Forces.** Acceptance can stop waiting for completion owners, while their
work, failure handling and agreements remain. Consumers need a later result
path. MIO illustrates that trade-off and names increased saga complexity;
neither its availability argument nor this entry promises an always-available
accepting provider. Admission storage, completion capacity, backlog growth,
observation traffic and client recovery become explicit costs.

## Application

1. Inventory the current submission/response path, every completion owner,
   affected operation and published outcome. Retain the baseline and compare
   the owed regroup before qualifying this move.
2. Define the operation identity and lifecycle, admission commit, duplicate
   submission handling, worker handoff, completion protocol and later result
   interface. Establish all preservation and authority conditions, including
   requirement decisions, before changing any exposed outcome.
3. Qualify admission crash/recovery and effect/outcome recording with the
   actual fault model. Qualify required progress independently of a client's
   polling. A queue, outbox or saga may serve a duty only under its own full
   contract; installing one does not qualify this composition.
4. Add the pending submission and observation paths. Acknowledge only after
   the qualified acceptance point; retain the same logical identity across
   lost replies and repeats. Return a definitive refusal only where its
   contract establishes that the work was not accepted.
5. Migrate consumers and in-flight work under Transition. Execute accepted
   operations, expose their qualified outcomes and retire legacy response
   waits only after their relying paths qualify. Remove no completion
   agreement merely because it occurs after acknowledgement.

<a id="requirement-change"></a>
**Requirement change (conditional field).** For every branch/stage that stops
delivering a published outcome, complete the campaign's requirement record
before exposure. In-call completion is one case, not an exhaustive trigger:
timing, order, acceptance/refusal, visibility, retention, availability or
recovery outcomes may change too. The inventory covers affected operations,
not only callers that submit. If evidence establishes no published change,
record that scoped finding; an empty consumer inventory establishes no exemption.

- **Current promise:** each affected published outcome and relied-on behaviour,
  with its timing, ordering, retry, failure and lifetime terms.
- **Proposed revision:** acceptance with an operation identity and separately
  specified completion/discovery; name each lost outcome as dropped, with no
  preservation credit, and every admitted anomaly. Later completion does not
  preserve a promise to complete in the original response.
- **Classification:** required user outcome, external constraint, incidental
  choice or proposed revision, with evidence. Classification is no authority.
  Any still-published promise needs its contract owner's decision, even if
  labelled incidental. Only an evidenced never-published incidental choice, or
  an authorised revision, lets this branch proceed; the label cannot discard an
  owed outcome. An owed never-published outcome still needs its accounting and
  its owner's approval for a drop.
- **Affected consumers:** all direct and transitive users of each outcome,
  their needs, migration and remaining unsupported cases; publication matters
  even when every known consumer can migrate or none is known.
- **Authorising owner:** each contract owner and prior recorded decision,
  including any authorised exposure period/end condition. Unknown decisions
  leave a proposal, and expiry of temporary authority grants no continuation.
- **Preserving alternatives:** keep the current synchronous contract; regroup
  current owners if a qualified local contract keeps the complete promise;
  or retain that path alongside the pending variant. Qualify mixed effects
  and completion duties; a status-polling wrapper cannot manufacture the
  original timing/availability guarantee.

**Transition (conditional field).** A temporary migration owner inventories
legacy submissions, work in flight, stored identities/results and every
dependent reader/command. Keep the legacy contract for unmigrated paths and
qualify their interaction with pending work, including shared state and
ordering. Establish identity/effect custody and recovery before the first
new acknowledgement; each operation keeps one accountable execution/outcome
owner through handoff. Old in-flight work finishes under its contract or has
prior authority for its changed outcomes. Keep the qualified baseline or a
qualified mixed stopping state available; unknown stopping/recovery safety
returns enabling work before exposure. Retire the old path only with the
consumer inventory, prior requirement authority and evidence that no in-flight
or retry path still needs it. The end condition says when the owner may retire
the published synchronous form, never whether a record is owed: every known
consumer having migrated supplies no authority. Keep accepted work and results recoverable until
their own completion/retention obligations end; consumer migration is not that
end. A failed check authorises neither discarding pending work nor cancelling
escaped effects.

## Result

**Contracts.** The accepting provider acknowledges a uniquely identified,
recoverable operation, or reports the qualified refusal/indeterminate outcome.
The completion owners execute under their inventoried effect, invariant,
execution-context, abandonment, failure and progress contracts. The outcome
owner exposes pending and terminal
states under the declared observation/retention contract. Clients keep the
identity, resolve uncertain acceptance and discover outcomes before treating
work as successful. Repeated submissions/attempts obey the qualified effect
multiplicity rules; no generic exactly-once execution guarantee is inferred.

**Preserved obligations.** Every inventoried outcome and invariant remains
except individually authorised drops in the requirement record. Admission
success and eventual business success are distinct observations; neither
removes the other's failure model.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Wait for completion before acknowledging submission | Removed from migrated pending-response paths after qualification; completion agreement remains with its owners | Admission dependency trace and unavailable-completion-owner scenario |
| Carry the final outcome in the submission response | Dropped wherever published and changed, under prior contract-owner authority with no preservation credit; unchanged on retained legacy paths | Publication/outcome inventory and requirement decisions |
| Execute accepted work with its required effects and progress | Unchanged in meaning except authorised drops; execution custody moved from the waiting handler to the completion owner where separated | Execution-context/abandonment, recovery, effect multiplicity, order and progress argument under declared failures |
| Bind and recover acceptance, attempts and outcomes | Introduced where absent, with admission, completion and outcome owners | Crash/lost-reply/duplicate/payload-binding and custody-handoff checks |
| Learn and correctly use the operation's outcome | Moved from the initial response to the outcome owner and each migrated client's discovery protocol | Disconnection, stale/status failure, retention and terminal-outcome checks |
| Preserve other affected operations and migration states | Unchanged with their owners except individually authorised drops; temporary migration custody introduced | Pending-state readers/commands, legacy overlap, recovery and retirement checks |

**Costs and failure modes.** Persistent admission/identity/result storage,
dispatch and worker recovery, retry control, observation load, client state,
retained coordination and migration. Backlog growth can exhaust admission
capacity; an unavailable admission store still blocks acceptance. An orphaned
pending record, lost result, duplicate external effect, unsafe intermediate
state or client treating acknowledgement as success defeats the contract.
Completion delay is not solved by acknowledgement latency.

## Check and recovery

Check **preservation** at every permitted stage: crash before/after admission
commit, lost acknowledgement, repeated identity with same/different payload,
dispatch failure, worker restart before/after an external effect, outcome
publication failure, duplicate/reordered deliveries, unavailable completion
owner, disconnected client and retention expiry. Replay legacy/new overlap
and dependent commands/readers, including changed execution permissions/input
state and client abandonment under the execution-context condition.
Check each promised completion/progress bound under its declared failure
assumptions; finite traces cover tested prefixes
only and cannot prove eventual completion.

Check **improvement** in the declared baseline/workload/period: trace actual
admission dependencies and compare response coupling/latency plus complete
backlog, completion, discovery, recovery and client costs against required
limits. Measure setup/reasoning burden separately; no narrower proof claim is
made. Falsifiers include a completion-owner wait hidden in acceptance, no
qualified response benefit, or costs that defeat the named need. Lost accepted
work, duplicate forbidden effects, invented business success and unauthorised
outcome changes instead falsify preservation/authority. No proposed check has
run for this entry.

**Inverse/recovery.** Before exposure retain the baseline. Afterwards, stop
new pending admissions only under their outcome contract and drain or safely
transfer already accepted work, identities, results and discovery clients.
Restore synchronous submission only after shared effects/order and all
existing discovery obligations qualify. Where safe transfer/restoration is
unestablished, recover forward or return owned recovery work; deleting the
queue or restarting the old handler is no inverse for acknowledged effects.

## Relations

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: leave as is | Final in-call outcomes must remain, safe admission/completion is unqualified, or total cost defeats the need |
| `alternative-to` regroup | Current submission and completion responsibilities under one owner | Owed when a current responsibility is separated or separation is unknown; compare current participants under a local contract preserving complete outcomes and fitting bounds. This is a scoped candidate, not an assumed co-change or transaction predicate |
| `composes-with` | [Put distribution in the interface](entry-put-distribution-in-the-interface.md) | A keyed operation crosses an independent-failure boundary and callers reconstruct recovery or lose/repeat effects; qualify its whole effect/key-retention predicate and all this entry's acceptance/completion duties |
| `composes-with` | [Run local transactions with compensations](entry-run-local-transactions-with-compensations.md) | Completion spans owners that cannot share an acceptable commit, each fallible step is compensable or irreversible work follows all fallible steps, and visibility/semantic undo plus requirement authority qualify; pending acceptance alone supplies none of these |
| `composes-with` | [Weaken an over-specified promise](entry-weaken-an-over-specified-promise.md) | First classify the in-response completion property as not a consumer-needed outcome or external constraint, inventory consumers/derived promises, and obtain its owner's revision decision. Its weaker promise must remove the agreement owed solely for that property; this move then implements qualified pending acceptance. Completion's other agreements remain; an evidenced never-published incidental wait needs no weakening |
| `composes-with` | [Keep a read-only replica where it is needed](entry-keep-a-read-only-replica-where-it-is-needed.md) | An admission read meets a target route: source consultation misses its bounds with shared representation knowledge, or a named invariant spans source data and another owner's read/effects. Keep authoritative writes at the source; qualify the projection/update protocol, freshness/visibility/failure, every stale-read effect, prior outcome authority and complete costs before using it to remove that admission dependency. A current authoritative decision still needs its authority |
| `composes-with` | [Transactional outbox](entry-transactional-outbox.md) | Dispatch is a message consequence of committed acceptance, not an input to whether acceptance commits. Its store/channel agreement, same-transaction write, consumer no-op repeats including external effects, post-commit delay/order, relay costs and any delivery-change authority must qualify before it supplies the recording-to-dispatch handoff. Worker effects and progress still need this entry's separate qualification |
| `composes-with` | [Offer a weaker opt-in variant](entry-offer-a-weaker-opt-in-variant.md) | Agreement is owed solely for the selected stronger property, which stays for consumers who need it or by its owner's retention decision. Inventory opting-in consumers' non-use, staying consumers' own-result needs and derived shared-state promises; qualify weak-call commutation, enough movable calls and prior addition authority, alongside this entry's pending contract. Two API versions or early acknowledgement alone establishes none of these |
| `inverse-of` | Restore synchronous submission after settling accepted work | Requires qualified custody, effects/order and retained discovery obligations, not deletion of pending state |

The three unlinked targets are baseline, scoped current-unit regroup and
qualified recovery. The linked relations are conditional, not automatic
requirements or independent evidence of compatibility.

## Evidence

**Origin.** Adapted pending-response/outcome-query move. Complete predicate,
answer implication, boundary classification, durability/identity/progress,
requirement accounting, transition, checks and cases are authored synthesis.
No source code, diagram or long passage is reproduced.

**Classification scope.** Promise-driven response coupling also fits the
guide's `requirement-coupling` vocabulary; its atomic-result routing question
does not define that vocabulary. This entry retains one concrete
`step-coordination` route. A requirement-classified reader can reach this
implementation through the linked weakening entry's CF-66 case; that entry
selects the promise change under its own predicate, and leaves implementation
to a separate move. This is a retained retrieval trade-off, not a claim that
all pending interfaces fit either requirement move.

| Claim | Support and limits |
|---|---|
| Return pending acceptance before asynchronous work finishes; obtain its outcome separately | Richardson, [Self-contained Service](https://microservices.io/patterns/decomposition/self-contained-service.html), Context/Solution/Example, via CC-20 (A: author's example). Its order example uses a saga and a local replica. It supports the interface structure, not this entry's qualified commit/recovery/progress protocol or a universal availability guarantee |
| Client discovery and completion machinery have costs | Same source's Resulting Context, through CC-20: "Less straightforward API when using sagas". The record also names increased saga complexity; it holds no measurement. Full storage/backlog/recovery costs above are our synthesis |
| The merge route is an alternative to waiting on remote completion | Same source's Solution, through CC-20. Co-location is reported, not proof of the catalogue merge entry's independent co-change, invariant and authority predicate |
| All accepted work and affected published outcomes remain qualified | Authored preservation/authority contract. A durability mechanism, saga semantic lock or consumer willingness alone discharges none of the complete obligations. An incidental label discharges no still-published promise either; its owner's decision does |
| This move improves decomposition, agent selection or total reasoning cost | Untested hypothesis; no application, protocol proof, benchmark or comparative result |

**Mining provenance.** CC-20 Sources/Before/Mechanics/After/Obligations/Costs/
Alternatives/Contributes-to; register §1 MIO access/reuse; §4.1/§4.5 client
discovery and §4.6 dropped synchronous outcome; §5.3 MIO self-contained-service
accounting and §8.3 agent lens. The referenced CC-17 saga/semantic-lock material
is accounted as a conditional completion mechanism, not a mandatory adoption
or proof of this contract. The register read MIO's pattern pages in full.
This admission additionally read the official Self-contained Service page's
Context through Related patterns by web extraction; it is a limited,
correlated re-read of that same source, not independent corroboration or an
evidence-grade upgrade. MIO has no recorded adaptation licence: summarised
in our own words, with only the register's checked short quotation.

**Lifecycle/trial rationale.** Active after admission; untested because no
actual application of revision 3 is recorded. The source example is mechanism
evidence, not a known use of this complete entry. Known exact-entry uses: none.

**Admission record.** Author and admitter: commissioned session
`coordination-accept-now-complete-later-k497`, under the repository owner's
catalogue-coordination-k38 / catalogue-breadth-k20 scope grant.
Independence: **self-admitted**, supplying no independent support. Revision 2
repeats full semantic admission of schema, route/necessary-answer implication,
conditional fields, typed targets, near miss and contrast. The Grove
repository's `docs/catalogue-evidence/README.md` owns the detailed admission,
source/disposition accounting and immutable locator mapping. Revision 3's
author and admitter is the maintenance session
`publication-scoping-incidental-label-a-k552`, under the repository owner's
commission for the catalogue's maintenance leaves (`catalogue-breadth-k20`);
it is likewise **self-admitted**.

**Revision record.** Revision 1 was first admitted by
`coordination-accept-now-complete-later-k379`. Revision 2 corrects the signal
classification and necessary-answer rationale, qualifies execution context
and abandonment, adds conditional weakening/replica/outbox links and corrects
opt-in's relation type. The register retains both locators and the visible
tag trade-off. Revision 3, by
`publication-scoping-incidental-label-a-k552`, repairs the Classification
bullet under the guide's Conditional fields rule: a still-published promise
labelled incidental needs its contract owner's decision, only an evidenced
never-published incidental choice or an authorised revision lets the branch
proceed, and an owed never-published outcome still needs its accounting and
approval for a drop. The contraindication that keyed the synchronous path on a
consumer's need now keys it on the published result staying owed; the
Transition's end condition says when the owner may retire the published
synchronous form and that migration of every known consumer supplies no
authority; the weakening relation row's exemption is limited to an evidenced
never-published incidental wait. The route, routing answer, signals, near miss,
contrast and source rows are unchanged, and no quotation was added. No exposure
carries forward; generated input digests identify projections separately.

**Agent premise.** Human-era advice treats a more involved client and
asynchronous completion as costs of response independence. An agent may
generate clients/workers cheaply, but still owes acceptance versus business
success, lifetime, external-effect and progress reasoning. A reduction in
total burden is a trial hypothesis; cheaper code changes neither publication
authority nor the failure contract.

## Examples

**Invented positive case.** The export provider's owner approves an opt-in
submission returning an accepted operation handle rather than the rendered
document; the old path remains for existing clients. The stipulated admission
store/worker protocol survives its declared crashes without losing acknowledged
work or producing forbidden duplicate outputs. Clients keep one logical-request
identity through lost replies and can query a qualified pending/final result
for their required lifetime. Rendering still owns document validity and its
completion/failure bounds; pending work does not depend on further polling to
run. A renderer outage within the declared recovery envelope postpones
execution but no longer prevents qualified admission. The temporary owner
checks old/new shared effects and retains a recoverable mixed state. Compare
complete costs and limits; these are stipulated conditions, not a result.

**Invented contrast.** Another export provider has the same authorised pending
contract and qualified lifecycle. Pending acceptance would relieve its named
response coupling, but its workload makes admission storage, status polling and
worker recovery exceed the operations budget. The failure is Quality, unlike
the near miss's Authority. Retain the baseline; merely returning sooner is
no demonstrated benefit.
