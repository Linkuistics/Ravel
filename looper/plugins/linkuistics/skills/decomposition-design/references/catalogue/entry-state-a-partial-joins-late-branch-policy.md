---
id: state-a-partial-joins-late-branch-policy
substantive-revision: 2
title: State a partial join's late-branch policy (discriminator and partial join)
kind: re-conception
entanglements: [implicit-composition, missing-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [structured discriminator, blocking discriminator, cancelling discriminator, structured partial join, blocking partial join, cancelling partial join]
conditional: [transition, requirement]
---

# State a partial join's late-branch policy

Adapted from CC-61 of `docs/research/catalogue-coordination-a.md` in the Grove
repository: Russell, ter Hofstede, van der Aalst and Mulyar's *Workflow
control-flow patterns: a revised view* (BPM-06-22, 2006), WCP-9/28/29 and
WCP-30/31/32. Source access is register-mediated, supplemented by a limited
read of the mining pass's saved report text. This admission did not retrieve
or authenticate that report. Predicates, runtime qualifications and examples
are authored synthesis. The [guide](guide.md) owns selection and counter-moves.

A join continues after a specified subset of its branches completes without
failure, while other selected work remains. State who owns the remaining arrivals, repeated
enablements, reset and cancellation. Put that lifecycle into the join and
branch protocol instead of treating the first continuation as the end of all
work. This can repair an already owned join; it need not introduce an
orchestrator or replace the source of its membership information.

Keep firing and reuse separate. The source's structured forms suppress further
continuations and reset only after all incoming branches arrive, under their
structural and one-enablement-per-branch restrictions. Blocking forms also
hold repeated enablements until reset, with one-case-at-a-time scope.
Cancelling forms withdraw remaining branches when firing and reset in the
abstract model, under their single-thread restrictions. An actual engine's
cancel request is not evidence of termination or reversal of external effects.
Runtime reset must prevent old work from influencing a new activation.

Failure-triggered continuation is outside this entry. Failure reporting and
an unreachable threshold still need their own stated outcomes.
The three policies are conditional alternatives, not interchangeable features.
This entry preserves an existing partial threshold. Converting a full join to
a partial join is a separate requirement decision. A late-policy change that
drops a published outcome uses the requirement field below before application.

## Selection

**Entanglement.** An invented image-comparison tool launches three independent
renderers and publishes the first two successful images. A join already owns
the count, but its contract says nothing about the third renderer, repeated
inputs or when its slot can serve another request. The renderer may keep
working after publication; resetting on publication lets its late message
affect another request. The omission concerns composition across arrivals.

### Route: implicit-composition

**Choose when:** A named composition already requires a continuation after a
proper subset of a finite branch set completes without failure, with selected
work still outstanding; its remaining-arrival, repeated-enablement or reset/cancellation
composition is unstated; that decision needs shared mutable activation state
across distinct arrivals; one lifecycle owner and the branch/runtime protocol
can enforce an explicit threshold, late-work and safe-reuse contract; and every
published result, effect, failure and progress outcome is preserved or its
change has prior contract-owner authority. Check [all conditions](#conditions),
including identity, policy scope and actual cancellation/recovery qualification.
Failure-triggered continuation fails this route.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
mechanism adapted from CC-61; complete qualification authored here.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the required composition needs a shared mutable state
owner to distinguish threshold reached, outstanding branches, consumed inputs
and eligibility for reuse. The predicate requires that cross-arrival state;
stateless precedence within one event fails it. Unknown retrieval retains the
candidate; unknown hard conditions prevent applicability.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: missing-decision

**Choose when:** A required partial join fires on non-failure branch completions
and has no stated rule or accountable
owner for outstanding branch arrivals, repeated enablements or reset and
cancellation; a concrete omission scenario blocks its safe continuation or
reuse; the missing decision concerns how its branches and continuation compose
across arrivals, rather than an absent local calculation; and a lifecycle owner
with the necessary branch/runtime authority can establish the complete
contract under [all conditions](#conditions), preserving published outcomes or
obtaining prior authority for each change. Failure-triggered continuation fails
this route.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
CC-61's late-policy omission, with authored ownership and preservation scope.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** this omission is the composition between branches, the
join and its continuation. A generic absent owner or undocumented design
without that omission scenario fails the route. This tag supplies no shortcut
around the same lifecycle, preservation and authority conditions.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** depends on actual ownership. An existing join can acquire
a stated lifecycle while every party keeps its responsibilities. Extracting
late-report handling or cancellation custody from a branch or join owner
separates a responsibility. Inventory join, branch, runtime, recovery and
effect duties before and after; separation or unknown ownership owes the
current-unit regroup in Relations. Names alone establish no separation.

<a id="conditions"></a>
### Conditions and route scope

Both routes owe every condition; their recognition clauses qualify separately.

**Signals:**

- `implicit-composition`: a join publishes its threshold result but a later
  branch arrival can start its continuation again.
- `implicit-composition`: reusing a join slot lets the old activation's work
  satisfy the new activation's threshold.
- `missing-decision`: a partial join's interface states when it fires but
  nobody owns remaining work, cancellation failure or reset eligibility.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The required continuation is genuinely partial and its counted events are defined | Well-formedness | Name finite membership M, threshold N with 1 ≤ N < M, case/activation identity, eligible non-failure completions and the meaning of result selection. Failure reports do not count toward firing; state their observation and unreachable-threshold outcomes separately, along with ties and duplicates. A full join, failure-triggered continuation, an open contributor set or an unexplained count returns separate contract/membership work |
| The omission and cross-arrival lifecycle are concrete | Well-formedness | Exhibit an outstanding arrival, repeated enablement or reuse scenario with no composition rule. Name the mutable lifecycle owner. Mere incomplete prose with no omission scenario, or a stateless current-event order, fails this route |
| The chosen policy's structural, overlap and input-accounting conditions hold | Well-formedness | Structured suppression needs the qualified split/join region and one logical enablement per branch before reset; WCP-9 also needs one corresponding parallel split with balanced branches and forbids individual branch cancellation before firing (whole-region cancellation is its exception). Blocking needs distinguishable held repetitions, one case in its source scope and eventual draining/reset. Cancellation needs an explicit region and qualified control of remaining work under the source's one-thread-per-branch restriction. Unknown membership, overlapping uncorrelated generations or an unsupported engine construct returns enabling work; a name is not a protocol |
| Firing, draining and safe reuse have distinct qualified rules | Well-formedness | Specify the one logical continuation, remaining-arrival accounting, handling of repeated/new work and the reset barrier. Delayed/duplicate/stale arrivals cannot fire again or count toward another activation. Distinct identities alone do not prevent old external effects disturbing new work; isolate or discharge those dependencies too |
| Actual cancellation, delivery and crash recovery meet the contract | Preservation | Runtime/recovery owners qualify durable decisions, deduplication and continuation publication, missing reports and uncertain effects. Cancellation names targeted activities, already completed/in-flight effects, acknowledgment and failure/indeterminate outcomes. The lifecycle owner accounts for each completed/cancelled race using branch/runtime evidence; region scope and termination/effect guarantees qualify independently. Requesting withdrawal proves neither termination nor rollback. Unknown terminality retains custody; reset needs proven isolation or discharge, and every published termination/progress guarantee still holds |
| Every published observer outcome is kept or changed with prior authority | Preservation | Compare the threshold result and selection, later observations, branch effects, errors, timing, termination, repeatability and progress in every exposed stage. Suppressing a continuation does not suppress a branch's other promised output. Unknown baseline meaning returns requirement discovery; dropped promises use the requirement field even if no outside consumer is known |
| The complete lifecycle addresses the omission within its bounds | Quality | Compare a named baseline/workload, counting retained join state, stragglers, held repetitions, cancellation traffic, effect isolation and recovery. Source product ratings show support, not benefit. Quality-only unknowns follow the guide's funded bounded-probe and exposure limits |
| All affected owners authorise the protocol and any changed promise | Authority | Name branch, join, runtime/recovery, effect and exposed-interface owners. Obtain their scope decisions and contract-owner decisions first; missing authority leaves a proposal and cannot waive a hard condition |

**Contraindications and alternatives.** If all selected outcomes are required
before continuation, retain the full join; [local-information joining](entry-let-a-join-decide-from-local-information.md)
applies only with its own non-local-analysis and complete-report conditions.
Failure-triggered early continuation returns separate contract work.
If membership or isolation is unknown, return enabling work and use only a
qualified stopping state as defined in Transition. If cancellation cannot preserve a required effect or
termination guarantee, choose a qualified draining policy that can, or retain
a safe stopping state; a cancel command alone is insufficient. Blocking can retain
work indefinitely when a branch never arrives; do not substitute a timeout for
the published failure/progress contract. A fully specified qualified partial
join with no lifecycle omission needs no application of this entry.

**Near miss.** An invented archival workflow must publish all three signed
copies before declaring the archive complete. One is late and the designer
proposes continuing after two and cancelling the third. The proper-subset
promise condition fails: this is a full join. Local arrival knowledge cannot
authorise the lost signed copy, and this entry offers no full-to-partial branch.

**Forces.** Early continuation leaves live work behind. Suppression retains
completion/reset tracking; blocking adds held-work and overlap constraints;
cancellation adds scope, uncertain termination and effect custody. The report's
models distinguish these controls, but establish no implementation cost or
design-method advantage for the authored runtime contract.

## Application

1. Inventory the existing partial threshold, eligible branches, observers,
   effect owners and published late-result/failure/progress outcomes. Record
   the specific omission and a failing continuation/reuse scenario.
2. Define activation membership and counted events. Choose a compatible
   suppression/drain, blocking or cancelling policy, including repeats,
   impossible threshold, failure and uncertain outcomes. State each engine
   form's restrictions; justify any adaptation separately.
3. Assign firing, outstanding-work custody, held repetitions and reset to the
   lifecycle owner; state branch and runtime/recovery duties. Keep continuation
   publication distinct from terminal accounting and safe reuse.
4. Qualify the actual protocol under crashes, delayed and duplicate arrivals,
   failed cancellation and concurrent work. Preserve every published outcome;
   complete the requirement record before any dropping branch is exposed.
5. Migrate only at a qualified activation boundary or state handoff. Retain old
   state and guards until no old message or effect can alter new decisions.
   Measure whole costs and keep a safe stopping state.

**Transition (conditional field).** The migration owner inventories live
activations, policy versions, held inputs, branch effects and observers. Old
activations retain their complete policy and custody; new ones use a qualified
version. A live handoff needs checked membership, counted inputs, continuation
status and outstanding/cancelled/indeterminate work and effects. Reject mixed
policies without equivalence evidence. Restore the old path only for
activations where the omission scenario cannot arise. Otherwise the stopping
state blocks new activations and reuse while branch/runtime/recovery owners
retain custody and drain or isolate live work and effects. Qualify that state's
published failure/progress outcomes and bounds before exposure; unknown safety
returns enabling work, not permission for indefinite blocking.
Stopping and observation must fit the campaign's bounds before live exposure.

<a id="requirement-change"></a>
**Requirement change (conditional field).** Required only when changing the
late policy stops a provider delivering a published outcome: for example,
cancelling a branch formerly guaranteed to finish, discarding its published
late output, or changing promised repeatability or reset timing. This branch
earns no preservation credit for a dropped promise. Record the current promise,
proposed outcome and observable anomaly; classify required user outcomes,
compatibility constraints and incidental choices; inventory affected consumers
and derived guarantees; name the authorising contract owner and its prior
decision; and compare preserving alternatives (qualified draining, isolation
or baseline). Every remaining invariant and published outcome still qualifies.
Unknown classification or authority prevents application. If all outcomes stay,
record that finding and leave the dropping record empty. This field does not
authorise full-to-partial conversion, which needs separate requirement work.

## Result

**Contracts.** The lifecycle owner holds each activation's eligible arrivals,
threshold/fired state, outstanding or held work and safe-reuse status. Branches
report under the qualified identity and late policy. Runtime/recovery owners
discharge delivery, atomic decision/publication and cancellation/effect duties.
Observers see the specified one logical continuation and every retained late
outcome. Failure before threshold, an impossible threshold and uncertainty
follow the defined contract, with custody rather than invented success.

**Preserved obligations.** Keep the required partial firing and every published
result, effect, failure, timing and progress outcome, except specifically
authorised drops recorded above. Retaining work in a ledger alone does not
discharge a completion or termination promise.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Decide the late-arrival/repeat/reset rule | Introduced at the accountable composition/lifecycle owner; implicit assumptions become explicit protocol duties | Every omission scenario has one complete stated outcome |
| Deliver the existing partial continuation | Unchanged guarantee at join/runtime owners | Threshold and crash replays yield the specified logical continuation and result selection |
| Account for outstanding and held work after firing | Unchanged published outcomes; introduced explicit branch/lifecycle/runtime custody | Delay/fail each branch and cancel acknowledgment; no duty disappears on firing |
| Prevent old work from contaminating reuse | Unchanged isolation guarantee; introduced explicit reset barrier at lifecycle/effect owners | Stale arrivals and old effects cannot satisfy or disturb a new activation |
| Handle recovery and uncertain effects | Unchanged guarantees at runtime/recovery/effect owners; explicit protocol duties introduced where missing | Crash around firing, withdrawal and reset; outcomes and progress fit the baseline |
| Deliver a published late outcome removed by a changed policy | Dropped only under prior requirement authority, never credited as moved or preserved | Requirement record names each lost and derived outcome and the owner's decision |

**Costs and failure modes.** Suppressed output still needs tracking; blocking
holds repeats and can stall reset; cancellation may race completion or fail.
Unbounded stragglers retain state, raw event counts admit duplicates, and reset
without effect isolation can corrupt the next activation. A threshold reached
in a token model proves none of the actual effect/recovery guarantees.

## Check and recovery

Check **preservation** against the baseline for every branch ordering, threshold
failure, late/duplicate/stale arrival, repeat, overlap, cancelled/completed race,
missing acknowledgment and crash around continuation or reset. Compare every
observer and retained effect/progress guarantee; show separate dropped rows
under the authorised branch. These are proposed checks, not execution results.

Check **improvement** on the named omission: a late arrival or repeated input
has one locally stated policy and accountable owner instead of inference across
branch handlers. Count those handlers and all remaining jointly inspected
state, plus whole runtime costs. This is an extent proxy, not a claim of a
narrower proof or measured reasoning savings.

**Falsifiers.** An extra continuation, cross-activation count/effect, lost
published late result, cancellation treated as successful rollback without
evidence, unexplained stuck reset, or recovery outside a required bound.

**Inverse/recovery.** Use Transition's qualified stopping state: restore the
baseline only where the omission cannot arise, otherwise block new activations
and reuse under the qualified live-work/progress contract. Keep each live
activation's policy and custody until a safe handoff or closure.
Do not revive cancelled work or reverse emitted effects by resetting a join.
Restoring a changed published promise needs its own requirement decision.

## Relations

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | Put current branches, join and lifecycle under one owner (unlinked) | Separation or unknown ownership owes comparison of the actual current group, with the same threshold/outcomes, effect/trust isolation and resource bounds. This is not undoing a proposed extraction |
| `alternative-to` | [Let a join decide from local information](entry-let-a-join-decide-from-local-information.md) | Required continuation is full and non-local future-state analysis is the obstruction, with complete local reporting, failure and progress qualification. Its full-join contract excludes this partial threshold |
| `composes-with` | [Orchestrate the flow](entry-orchestrate-the-flow.md) | Only when a required multi-step flow's progress is unowned and order/branching/failure handling is spread across handlers, with command/report and runtime bounds satisfied. An already owned partial join need not satisfy that predicate |
| `composes-with` | Qualify a cancellation region (unlinked) | Cancelling policy only: region/runtime owners independently qualify scope, completed/in-flight effects and failure/uncertainty; the partial-join lifecycle owner accounts for the race and safe reuse. A request is not termination or rollback; CC-62's general region admission remains separate |
| `inverse-of` | Restore a qualified late policy for new activations (unlinked) | Restore only where the omission cannot arise; otherwise use Transition's qualified block-and-custody stopping state. Keep live-version custody and safe handoff; changed published promises need authority and emitted effects remain |
| `alternative-to` | Baseline: leave as is | Only where the existing lifecycle already prevents the omission within all required bounds. Excessive proposal costs return enabling work or a qualified stopping state, not an unsafe baseline |

## Evidence

**Origin.** Adapted late-policy choice from CC-61; complete predicates, routes,
preservation/authority, runtime duties, examples and checks are authored here.
Aliases name source forms only under their respective restrictions; no engine
or protocol support is inferred from an alias.

| Claim | Support and limits |
|---|---|
| Partial completion differs from waiting for every result | Catalogue-solutions CS-29: Hohpe/Woolf, [Aggregator](https://www.enterpriseintegrationpatterns.com/patterns/messaging/Aggregator.html), public completeness strategies (bounded reconsultation of saved primary text; A). Timeout and first-response choices versus wait-for-all are general-form consistency for the existing full-to-partial promise distinction only. They establish no finite non-failure threshold, omitted-lifecycle scenario, suppression/draining/reset barrier, cancellation guarantee or authority to lose a published late outcome. Ignoring later replies does not discharge their work/effect duties. No EIP completeness strategy is adopted as this entry's policy or alias. |
| The discriminator/partial-join family distinguishes suppression and reset, blocking repeated enablements, and cancellation | CC-61, WFCP WCP-9/28/29 and WCP-30/31/32, register §3.4/§5.3. T for the authors' coloured Petri net models, A for their product support ratings, as reported by the register; neither grades this authored runtime protocol or its benefit |
| Cancelling forms compose a blocking join with a cancellation region | CC-61 reports Table 4: WCP-29 = WCP-25 with WCP-28; WCP-32 = WCP-25 with WCP-31. Composition of source controls is no external-effect rollback guarantee |
| Structured suppression still waits for all arrivals before reset; blocking additionally holds repeated enablements under one-case scope; cancelling models reset on withdrawal under single-thread restrictions | Limited read of retained BPM-06-22 text, descriptions/context of WCP-9/28/29/30/31/32 (printed pp. 20–21, 53, 55, 58–61, 63). Supplementary correlated source clarification, not a new primary retrieval or runtime theorem |
| Predicates, routing implications, identity/reset/effect/recovery qualifications and conditional requirement record | New synthesis. No actual runtime or model was verified for this entry |
| This entry improves design selection, explanation, performance or checking | Hypothesis only; no application or comparative result |

**Mining provenance.** Exact register material: CC-61; §1 WFCP access/grade;
§3.4; §4.1/§4.4 workflow composition context; §5.3 WFCP accounting; §8.1's
thin-candidate warning. CC-61 lists the original 2002 definition as well as
the revised report; its quoted criticism belongs to the revision and gives
no separately checked 2002 mechanism here. No original-definition claim is
admitted independently. No new quotation is added. The report is summarise-only;
no figure, model or long passage is reproduced. The attempted official URL
fetch timed out; only saved text windows were read, with provenance retained
in the evidence register's verification archive.

Catalogue-solutions CS-29 adds only full/partial-promise consistency
evidence from the saved primary EIP Aggregator completeness strategies, through
the book notice. Fresh summary only; no licensed core element or copyrighted
surrounding prose, figure or code is adapted. No AWS/GCP implementation is
audited. The external record
`docs/catalogue-evidence/solutions-stage-and-presentation-protocols-k537.md` owns
source limits, unsupported fields, whole comparisons and locator mapping.

**Lifecycle/trial rationale.** Active after whole-entry admission; untested
because no actual application of this revision exists. Known uses of this exact
entry: none. Source product ratings are source evidence, not trials.

**Admission record.** Author and admitter: the commissioned
`coordination-partial-join-late-branches-k488` session, under the repository
owner's catalogue-coordination scope grant. Independence: **self-admitted** —
author and admitter are one session; review supplies no present
independent admission. Rationale: full entry checked against the guide;
`implicit-composition` implies shared mutable cross-arrival state and
`missing-decision` implies a concrete omitted composition between parties.
Each route qualifies independently and unknown hard conditions remain unknown.
The signed-copy near miss tests the partial-promise condition; the contrast
tests cancellation/effect preservation; the cancelling case stipulates independent
region qualification and lifecycle race accounting. Failure-triggered continuation
fails both routes. Transition and recovery qualify the stopping state without
presuming the omitted baseline safe. Transition and the conditional dropping
record are present; no verification or replacement claim triggers those fields.
Regroup, cancellation, inverse and baseline unlinked rows are deliberate scoped
alternatives. The evidence register holds the admission and overlap accounting.

**Revision record.** Substantive revision 2 repeats whole-entry self-admission
after k487's review: explicit non-failure firing scope, cancellation race
ownership/example and qualified stopping/recovery. Revision 1's k484 admission
is historical. Active/untested; no application evidence carries. The evidence
register maps locators; consumers identify this text by its VCS commit or export
digest.

**Editorial locator update (solutions-stage-and-presentation-protocols-k537).**
Substantive revision 2, current admission and untested exposure remain.
Only the Evidence row, provenance and this locator note are added;
selection, necessary answers, conditions, mechanism, obligations, checks,
relations and examples retain their original bytes. The external record
`docs/catalogue-evidence/solutions-stage-and-presentation-protocols-k537.md` maps
the previous parent locator to this task's enclosing commit. No application
or efficacy claim follows.

**Agent premise.** An agent may enumerate threshold/late-arrival scenarios more
cheaply than a human, but enumeration does not choose a published outcome or
establish cancellation, runtime safety or progress. Whether the stated lifecycle
reduces explanation burden remains a trial hypothesis.

## Examples

**Invented positive case.** The image tool's published contract selects the
first two distinct successful renders, observes failures separately and keeps
every started renderer running. The proposal explicitly drains the third,
records its result for the existing audit observer, suppresses another primary
publication and blocks slot reuse until all work/effects close. Distinct request
identities and durable firing state prevent duplicates. In the stipulated case,
actual delivery/recovery and all existing bounds qualify; no outcome is dropped.
The move makes the already intended late lifecycle explicit. This is a contract
replay with stipulated evidence, not a test result.

**Invented cancelling case.** A preview tool already promises the first two
successful renders from three single-thread workers, permits cancellation of
remaining speculative work and publishes no individual late result. Its missing
rule is when a slot can be reused after requesting cancellation. The region
contains only the remaining worker; branch/runtime owners stipulate qualified
termination reports, crash recovery, bounded completion or cancellation, and
absence of external effects. The lifecycle owner durably accepts either the
worker's racing completion or confirmed cancellation once, retains custody on
uncertainty and blocks reuse until terminal accounting closes. Failures are
observed separately and never count toward the two-success threshold; an
unreachable threshold keeps its published failure outcome. Repeats are held
until reset. All costs, authority and progress bounds qualify in this invented
case; no guarantee changes. This exhibits the partial-join lifecycle using an
independently qualified region, not a CC-62 admission or runtime result.

**Invented contrast.** An invented materials-comparison service already returns
two of three analyses and promises every started analysis a durable paid report.
The designer proposes cancelling the third and resetting immediately. Threshold
and identity are known, unlike the full-join near miss, but the preservation
condition fails: cancellation loses a published paid report, and no owner has
authorised that loss. Drain under the existing promise, or return the separate
requirement decision; treating the cancel request as successful recovery cannot
qualify this proposal.
