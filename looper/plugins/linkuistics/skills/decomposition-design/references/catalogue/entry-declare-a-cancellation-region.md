---
id: declare-a-cancellation-region
substantive-revision: 2
title: Declare a cancellation region and its guarantee (Cancel Region)
kind: re-conception
entanglements: [missing-decision, implicit-composition]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [cancel region]
conditional: [requirement, transition]
---

# Declare a cancellation region and its guarantee

Read [Selection](#selection), [Application](#application), [Result](#result),
[Check and recovery](#check-and-recovery), [Relations](#relations),
[Evidence](#evidence) and [Examples](#examples).

Adapted from CC-62 in `docs/research/catalogue-coordination-a.md` in the
Grove repository: Russell, ter Hofstede, van der Aalst and Mulyar's
*Workflow control-flow patterns: a revised view* (BPM-06-22, 2006), principally
WCP-25 Cancel Region. The initial admission used register-mediated access;
k490 re-read the official report's WCP-19/20/25/43 passages. Full predicates, actual runtime qualifications
and examples are authored synthesis. The [guide](guide.md) owns vocabulary,
questions, selection and counter-moves. This entry specifies a design move,
not an engine API or a verified cancellation algorithm.

Declare which activities of a process activation are cancelled together,
who carries the decision through, and what observers may conclude. Distinguish
disabling work before it starts from terminating work already running. State
whether completion may win the race, or cancellation must win from a named
decision point, and qualify the actual protocol for that promise. Targeting
work, requesting its withdrawal and establishing termination are different
facts. None undoes a completed write, message or other external effect.

## Selection

**Entanglement.** Several activities belong to one composition, but stopping
it has no stated target extent or outcome. A stop may withdraw a pending task
while a running task completes or creates more work. A canceller may terminate
itself before reaching the remaining tasks. Checking any participant's stop
behaviour needs assumptions about those other paths. A cancellation region
may be disconnected in the design; the runtime must actually support its
extent, or the design must use a supported scope without changing outcomes.

### Route: missing-decision

**Choose when:** A named composition has distinct participating activities
and a required stopping scenario, but no cancellation-region policy has been
chosen in its interface, implementation, effective configuration or design;
the missing policy leaves which participants to withdraw and the completion
versus cancellation outcome undecided; a composition owner can declare the
extent and guarantee and its runtime/effect owners can enforce the complete
contract; every affected invariant and outcome is preserved or its change
has prior contract-owner authority; and the complete design addresses that
omission within its required bounds. Check [all conditions](#conditions),
including future instances, actual termination, effects and recovery. A
known but defective or partially chosen cancellation policy needs separate
repair rather than this absent-policy route.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
CC-62's region/guarantee mechanism with authored omission and qualification.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** the predicate's absent policy concerns the interaction
between the canceller, targeted participants and observers of their
composition. A missing local calculation alone fails it. The necessary
answer establishes no safe cancellation; unknown question evidence retains
the entry in the union stream, while unknown hard conditions block application.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

### Route: implicit-composition

**Choose when:** Existing activities must stop as a named region, but how
the canceller, pending/running participants and their observers compose
during withdrawal is unstated; a concrete completion, creation or recovery
race requires jointly tracked mutable activation state to decide membership,
withdrawal status and closure; one region lifecycle owner with runtime/effect
owners can enforce a declared extent, race outcome and termination/effect
contract; every affected invariant and outcome is preserved or its change
has prior contract-owner authority; and the complete design addresses the
unstated composition within its bounds. Check [all conditions](#conditions).
A fully stated but contradictory composition returns separate repair work;
a stateless local stop fails this route's shared-state clause.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
source region control and authored shared-state/omission qualifications.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the predicate explicitly needs an owner of joint mutable
activation state across cancellation, participant completion and creation.
That is the question's required shared mutable state owner. A declaration
alone need not imply it, so this route names the distinguishing fact.
Unknown question evidence retains this entry in the union stream.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** depends on actual ownership. Adding a region policy
inside an existing lifecycle/runtime owner can leave every responsibility
where it was. Extracting region membership, cancellation dispatch, terminal
accounting or recovery from one existing owner across separate interfaces
separates duties. Inventory those duties and effect/cleanup responsibilities
before and after. Separation or unknown ownership owes the current-unit
regroup in Relations; already separate duties need no invented split.

<a id="conditions"></a>
### Conditions and route scope

Both routes owe every condition; their recognition clauses qualify separately.
Unknown well-formedness, preservation or authority prevents applicability.
A quality-only unknown follows the guide's funded bounded-probe and exposure
rules after the hard conditions qualify.

Required or published progress, termination, timing and resource bounds remain
hard preservation conditions even when measured in the Quality row. Unknown
qualification blocks application, rather than permitting a quality-only probe.

**Region compatibility and recovery work.** For nested regions, explicitly
qualify ancestor/descendant membership, each decision's outcome precedence,
the outer closure accounting after an inner stop, and all retained observer
promises under every eligible concurrent decision. Shared members of incomparable
or independently controlled overlapping regions are outside this move unless
one evidenced compatible lifecycle protocol establishes those facts; conflicting
guaranteed/racing promises return design work. Naming both regions is insufficient.
Classify work created after the decision: new ordinary members are inhibited or
registered and withdrawn; cleanup, compensation, recovery and dispatch needed
to close the activation use a separately qualified surviving control scope and
capacity, with accountable custody and required progress. If such work remains
inside the region, its protected execution must be explicitly qualified.
Closure accounts for those duties' safe completion or custody transfer; calling
them nonmembers alone proves neither progress nor safe reclamation.

**Signals:**

- `missing-decision`: a composition offers stopping, but names neither the
  work withdrawn nor who decides whether concurrent completion wins.
- `implicit-composition`: a participant starts a child after the stop request,
  and nobody states whether that child belongs to the stopped activation.
- `implicit-composition`: terminating the cancelling participant strands
  running peers or leaves the observer reporting closure without their status.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| A concrete stopping omission fits the selected route | Well-formedness | Read interfaces, code, effective configuration and design records; exhibit the blocked scenario. Missing-decision requires no chosen region policy, not merely a poor one. Implicit-composition requires an unstated cross-participant composition and necessary joint mutable state. Unknown provenance returns discovery; known contradictory rules return repair |
| Membership and isolation are enforceable for the whole activation | Well-formedness | Name the region, activation identity, nested/overlapping regions, every pending/running instance and all paths that can create, retry or re-enable ordinary members or protected control work. At the cancellation decision, close admission to new region work or register and withdraw every later ordinary instance under that same decision until closure; surviving control/recovery work follows the explicitly qualified scope and final-disposition rule above. Qualify the creation/registration race, restart and late delivery. A snapshot of current task names is insufficient. If the engine permits only a connected subprocess or one scope, qualify that representation's equivalent extent/outcomes first; unknown control returns enabling work |
| The chosen guarantee has an actual completion/withdrawal protocol | Well-formedness | Define request, committed cancellation decision, successful termination/closure, already completed work, failed withdrawal and uncertainty as distinct observations, with their ordering and timing. On a racing form, state when completion may win. On a guaranteed form, state the decision point and eligible pending/running work for which completion must lose, and establish real exclusion/termination under the required execution/fault assumptions. Already completed work remains accounted, not retroactively cancelled. A flag, signal acknowledgment or timeout alone proves no such guarantee; an unqualified guarantee returns runtime work |
| Dispatch and recovery authority outlive the work they must withdraw | Preservation | Name the region/runtime recovery owner and how its membership, decision and outstanding-work custody survive failure. If the cancelling activity is inside the region, terminate it last, or qualify a handoff that preserves those duties before terminating it. Lost replies retain uncertainty and custody, not a fictional closed region. Establish every required progress/termination bound under the stated assumptions; permanent non-cooperation is not cured by requesting cancellation |
| Effects, cleanup and outside participants keep their contracts | Preservation | Inventory all direct/transitive dependencies on changed control, state, resources and effects across application, migration and recovery before comparing outcomes; reopen on design changes. Account for work already completed, work in flight and external messages/writes. Qualify cleanup and irreversible effects independently. Cancellation neither rolls them back nor authorises a compensation. Uncancelled participants' required inputs, continuation, invariants and progress still hold; unknown scope or outcome prevents exposure |
| Actual closure and any reuse have evidence | Preservation | The lifecycle owner accounts for every eligible instance's completed, withdrawn or retained-uncertain outcome using runtime/effect evidence. A racing completion must be accounted as completion. Report terminal closure only when no member can execute further and all remaining effect/cleanup duties have a stated safe disposition; an operation may instead report requested/pending/failed/indeterminate status under its qualified contract. Reuse or resource reclamation needs evidence that old work/effects cannot disturb it. State retention and retirement conditions; silence alone supplies none |
| The full design addresses the omission within all bounds | Quality | Declare baseline, workload/scenarios, observation period and limits before probes under the guide. Include stop/closure latency, required progress, continued/uncertain work, retained state, registration/dispatch traffic, recovery/cleanup, outside participants and one-time migration costs. Source notation ratings establish no benefit or universal safe region size. A cheaper stop request cannot compensate for a missed termination bound |
| Every affected owner grants scope and every changed published outcome has prior authority | Authority | Name composition, participant, runtime/recovery, effect and observer-interface owners. Compare every outcome at every stage; publication triggers the requirement record even when every known consumer is inside the change or none is known. Unknown publication, proposed effect or owner decision prevents applicability; absent evidence establishes neither preservation nor an unpublished promise |

**Contraindications and alternatives.** If running work cannot be safely stopped,
compare a separately qualified drain-and-isolate policy that blocks new work,
lets accepted work finish and retains its effects/custody within all outcome
and resource bounds. A drain that cannot meet required termination is no
alternative to that guarantee. If only the caller's unbounded remote wait is
the problem, compare [a failure rule for the call](entry-state-a-failure-rule-for-a-remote-call.md)
under its independent-failure, waiting, absent-bound, release, cost and outcome
predicate; it permits an unknown supplier effect and does not terminate it.
If the policy is already complete and qualified, leave the design as it is.
Unsupported region control or unknown stopping safety returns enabling work,
not permission to kill arbitrary tasks or expose an unsafe baseline.

**Near miss.** An invented export workflow has no chosen region policy.
A proposal promises that acknowledging stop means no targeted worker can write
again, and sets a cooperative
flag and acknowledges immediately, while one worker is blocked in an external
write. Membership is known, but the actual guarantee fails: the write can
finish after the acknowledgment. Qualify exclusion/termination and the write
boundary, or obtain authority for a weaker outcome; a flag is not the promised
terminal observation.

**Forces.** Region selection is a design responsibility with no guideline in
CC-62. The engine needs integrated activation control; a declaration may cover
disconnected activities while an engine permits only one scope. Completion
races, cancelling the dispatcher too early, continuing effects and retained
uncertainty are costs of the complete contract. CC-62 reports that constructing
region control from per-activity bypasses scales poorly; it supplies no measured
threshold or verified runtime implementation for this entry.

## Application

1. Establish the selected route's omission and stopping scenario. Inventory
   activation/control/effect dependencies and every affected published outcome.
2. Declare the region and qualify its actual engine representation, membership,
   creation/re-enable control, nesting/overlap and activation isolation.
   Qualify nested decision precedence and ancestor closure; reject incompatible
   shared-member guarantees. Assign surviving recovery/control work explicitly.
3. State the race or guaranteed form, its decision point, request/termination
   observations, completed-work treatment, failure/uncertainty and required
   progress. Assign dispatch, lifecycle, effect/cleanup and recovery owners;
   keep dispatch alive until its duties finish or transfer safely.
4. Qualify the actual protocol under creation/completion/cancellation races,
   late delivery and failure. Obtain prior decisions for every dropping branch;
   preserve the rest, including participants outside the region.
5. Introduce the policy only through qualified transition/stopping states.
   Withdraw/inhibit target work as declared; retain custody of uncertain work
   and completed effects. Report only the status established by evidence.
6. Check all outcomes and whole costs against the declared comparison. Retire
   state or reuse resources only under the closure/isolation rule. These steps
   supply no source-backed algorithm or efficacy result.

**Transition (conditional field).** The migration owner inventories live
activations, pending/running work, creation/retry paths, decisions, effects and
observers. New activations use a qualified policy version; old activations
keep their qualified semantics and custody or undergo an evidenced handoff
of complete membership, decisions and outstanding/effect duties. A stop must
reach old and new creation paths within its promised scope; version labels
alone establish no control. Qualify destination and each exposed mixed,
stopping and recovery state before exposure. Restore the baseline only where
the omission scenario cannot arise or its stopping outcomes are independently
qualified. Otherwise use an authorised state that blocks new exposure and
retains accountable live-work/effect custody with qualified progress and
bounds; unknown safety returns enabling work. Retire old policy/control paths
only when they can create no unaccounted member or effect. Observation and
stopping work fit the campaign's predeclared limits.

**Requirement change (conditional field).** At any stage that stops a provider
delivering a published outcome, record the current promise, proposed outcome,
dropped element and observable anomaly, classification/evidence, affected
consumers and derived guarantees, prior decision of every responsible contract
owner and preserving alternatives. Examples include formerly required task
completion, a successful case result, stop acknowledgment meaning termination,
effect delivery or a termination/time/resource bound; the list is not exhaustive.
An authorised loss earns no preservation credit. Consumer location or inventory
does not waive publication. Unpublished owed outcomes still need their owner's
decision for a drop. If every outcome stays, establish that finding rather
than treating missing evidence as permission. Compare qualified draining,
isolation or baseline before weakening the guarantee.

## Result

**Contracts.** The composition names one region policy, its activation extent,
guarantee and accountable lifecycle owner. Runtime/participant owners enforce
that policy for pending, running and later-created members and supply the
evidence for observed outcomes. A racing form may yield completion; a guaranteed
form owes its stated exclusion/termination from its named point. Completed
effects remain; uncertain work stays in custody. Observers distinguish a stop
request from terminal closure and case success. Cancelling a whole case is
unsuccessful completion under WCP-20's case-cancellation semantics. WCP-43's
explicit termination separately records success after cancelling remaining work;
it is not this entry's delivery. An existing published successful-stop outcome
must be preserved or changed only under the requirement record before exposure.
Nested regions use their jointly qualified compatible
outcomes; whole-case semantics are not imposed on every local stop.

**Preserved obligations.** Every inventoried invariant and result, effect,
failure, order, progress, timing and resource outcome outside specifically
authorised drops, including work and observers outside the region.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Decide the region and cancellation guarantee | Introduced explicit policy at the composition/design owner | Every omission scenario has a target extent, outcome and accountable owner |
| Enforce membership, withdrawal and creation control | Introduced explicit region/runtime protocol duties; already owed stopping guarantees remain with their actual dischargers or move only under checked handoff | Creation, retry, nested/overlapping cancellation and late-arrival races cannot escape the declared activation |
| Carry cancellation through failure and retain uncertain work | Introduced explicit lifecycle/runtime recovery custody; existing failure/progress guarantees unchanged | Crash before/after decision, dispatch and acknowledgment; no premature dispatcher termination or fictional closure |
| Deliver retained completion, effects, cleanup and outside-participant outcomes | Unchanged at their participant/effect/cleanup owners | Completed/in-flight effects and uncancelled dependencies compared against every retained promise |
| Establish terminal closure and safe reuse | Introduced explicit lifecycle/runtime/effect accounting; retained termination/isolation guarantees unchanged | No eligible work executes after confirmed closure; old work/effects cannot disturb reuse |
| Deliver an outcome explicitly lost by cancellation or changed observation | Dropped only by its contract owner under the prior requirement decision, with no preservation credit | Compare every application/transition/recovery outcome with its authorised disposition |

No behavioural obligation is called removed. **Costs and failure modes:**
integrated membership/control state, synchronisation with creation and completion,
termination latency, retained uncertainty, recovery, cleanup and legacy migration;
escaping descendants, effect races, premature dispatcher death, impossible
guarantees, wrong-region cancellation and premature closure/reclamation.

## Check and recovery

**Result check.** Exercise creation, start, completion and cancellation on
both sides of the decision point, with duplicate/late reports, repeated stop,
overlapping regions and crash/restart around dispatch and closure. Include a
shared member facing guaranteed and racing decisions, inner cancellation during
outer closure, and post-decision cleanup/recovery creation. Check that only
ordinary cancelled work is inhibited, surviving control work retains capacity
and custody, and closure/reuse observes its safe disposition. Include a
member that never cooperates and an irreversible in-flight effect under the
stated fault assumptions. Check actual membership, each observed status,
custody, guaranteed exclusion/termination, dispatcher survival and whole
quality limits. An escaped descendant, cancellation reported where completion
won, termination inferred from acknowledgment/silence, an unowned effect or
unexplained missed bound falsifies the respective claim. Finite executions
observe bounded prefixes; required liveness and scope completeness also need
their protocol argument and explicitly recorded gaps.

**Preservation check.** Compare all affected participant/observer outcomes
against the baseline across normal, failing, mixed-version and recovery paths.
Disabling one task is not evidence that the whole region or outside work keeps
its promises. Show every lost outcome in its authorised dropped row. Declaring
the policy supplies no proof, narrower-check or measured reasoning benefit.

**Inverse/recovery.** Use Transition's previously qualified stopping state.
Revise a policy only for new activations or under complete live-state handoff;
retain outstanding work/effect custody and every newly published guarantee,
or obtain prior authority for changes. Restoring an unsafe omission is no
rollback. Do not revive terminated work, erase completed effects or reclaim
uncertain resources by deleting region state. If restoration cannot qualify,
retain a supported stopping contract and return forward repair/enabling work.

## Relations

For a fully stated region, neither omission route applies. Independent
qualification still owes the conditions above: activation membership and
compatible nesting, actual guarantee, surviving dispatch/recovery, effects and
outside outcomes, closure/reuse, hard bounds and authority. Composition cannot
use a declaration alone as evidence; missing qualification returns enabling work.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | Put current activity, region-control and recovery duties under one owner (unlinked) | Separation or unknown actual ownership owes comparison of the current units under one owner, retaining all outcomes, effect/trust boundaries and resource bounds. This is distinct from undoing an extraction that has not happened |
| `alternative-to` | Drain and isolate accepted work (unlinked) | An independently qualified policy inhibits new work, lets accepted work finish and prevents its effects disturbing later use within every required outcome/progress/resource bound. It cannot replace a termination deadline it fails |
| `alternative-to` | Baseline: leave as is | The region composition is already stated and qualified, the omission cannot arise in the supported scope, or a separately qualified baseline/stopping contract supplies all required outcomes. Unqualified safety is enabling work, not permission to retain exposure |
| `composes-with` | [State a partial join's late-branch policy](entry-state-a-partial-joins-late-branch-policy.md) | Its proper-subset non-failure continuation, omitted late-arrival/repeat/reset policy and actual lifecycle/runtime predicate independently hold. A cancelling policy qualifies this region's scope, guarantee and effects; the join owner additionally accounts for completed/cancelled races, one continuation and safe reset. Neither entry alone qualifies the other |
| `composes-with` | [State a failure rule for a remote call](entry-state-a-failure-rule-for-a-remote-call.md) | Its whole independent-failure, waiting, absent-bound, stop/release, cost, within-bound preservation and outcome/authority predicate holds for a cancellation call or observation wait. Assess its baseline with the region's outcomes already established/authorised; bounding the observer's wait proves neither target termination nor absence of effects |
| `composes-with` | [Give one owner the lifetime and cleanup guarantee](entry-one-owner-for-cleanup.md) | Resource acquisition/release burdens satisfy its whole scope/owning-value, crossing, required-choice and preservation predicate. Qualify cleanup under the actual cancellation mechanism; a forced exit that skips release fails that guarantee. Cleanup alone provides no region membership or termination contract |
| `inverse-of` | Restore or revise a qualified region policy (unlinked) | Use the evidenced stopping/handoff contract, keep outstanding work/effect custody and every published outcome or obtain prior authority. Structural reversal supplies no revival or effect rollback |

## Evidence

**Origin.** Adapted region/guarantee mechanism from CC-62, with authored full
qualification. `cancel region` names WCP-25's guaranteed-withdrawal mechanism;
the authored racing extension is not a source-backed interchangeable delivery.
The alias retrieves the whole entry and does not establish WCP-25 conformance;
activity, case, multiple-instance and explicit-termination names are not aliases
or independently qualified interchangeable deliveries here.

| Claim | Support and limits |
|---|---|
| Declare an arbitrary set, including disconnected activities, and distinguish pending withdrawal from running termination | CC-62, WFCP WCP-25, with WCP-19/20 as activity/case context. Register-mediated summary; the source abstraction does not establish a runtime's control, fault handling or external-effect guarantee |
| Cancellation may race completion; its guarantee must be specified | WFCP WCP-19 Cancel Activity, printed p.38, describes the activity race; Figure 27 restricts its guaranteed decision to an enabled, incomplete activity. WCP-25 Context, p.49, requires withdrawal of all current/future region instances without a race caveat. Extending a racing form to regions is authored synthesis, not WCP-25 conformance or a supplied runtime algorithm |
| Keep the cancelling activity until the others are processed | CC-62 quotes WFCP: "ensure that the cancelling activity is the last of those to be processed". Checked quotation in that record; it supplies dispatch ordering, not durable recovery or proof of termination. The safe handoff alternative is authored synthesis |
| Reach current/future instances; restricted engines may require a connected subprocess or single scope; bypass construction becomes unwieldy | CC-62 Obligations/Costs. Register-mediated summary, with no measured size threshold. WCP-26/27 are listed but separately stated multi-instance delivery contracts are not supplied; no additional delivery is inferred from their names |
| Whole-case cancellation has an unsuccessful outcome; explicit termination is distinct | WFCP WCP-20 Context, p.40, records incomplete/cancelled case outcome. WCP-43 Description/Context, p.76, cancels remaining process/subprocess work and records success at a nominated state. The latter is not this move's delivery; no universal local-region failure rule follows. Published successful-stop outcomes still require preservation or prior change authority |
| Formal models and product support | T means the authors' coloured Petri net models; A means their product ratings, as CC-62 refers to CC-60 and register §1 WFCP. The register reports complete support only for UML 2.0 Activity Diagrams among the examined offerings. Historical notation scope, not present engine support, runtime correctness or efficacy of this entry |
| Predicates/necessary answers, ownership effect, all actual protocol conditions, outcome authority, transition, accounting, checks/recovery and examples | New synthesis, qualifying the source mechanism. Region choice remains the designer's judgment under §4.1/§8.3; §4.2/§4.6 name no CC-62 drop, but all changed published outcomes still need the requirement record |
| Selection quality, checking savings or agent advantage | Hypotheses only; no application, measured costs, protocol proof or comparative result |

**Mining provenance.** CC-62 §3.5; register §1 WFCP access/reuse, §2.1 checked
quotations, §4.1 region-choice destination, §4.2/§4.6, §5.3 WFCP mapping,
§7's unread 2016 definitive guide and §8.1/§8.3. The register reports the
2006 report and all 43 pattern pages read; initial admission did not re-read them.
Official source locator: `http://www.workflowpatterns.com/documentation/documents/BPM-06-22.pdf`.
The first fetch timed out. k490's anonymous official HTTP fetch recovered
BPM-06-22; its digest and scoped WCP-19/20/25/43 re-read are in the evidence
register. Printed pp.38, 40, 49–50 and 76 now locate the adopted source claims.
This correlated re-read covers those passages, not all 43 pages or the unread
2016 guide; actual runtime qualifications remain synthesis.
Summarise-only: no source figure, model or long passage reproduced. The checked
short quotation and failed control are mapped in the evidence register.

**Kinds and overlaps.** CC-62's missing-decision inference is qualified by
the absent-region predicate; its implicit-composition proposal receives a
distinct unstated cross-participant/shared-state predicate. No ordering-removal
or joint-verification route follows from region control. A partial join requires
a proper-subset continuation; general stopping need not have any join.
The timeout route requires an absent remote wait bound and leaves supplier
effects unknown; refusal requires excess-demand admission before acceptance;
cleanup requires a scope/owning value releasing resources, with its required
caller-choice and crossing conditions. None is general region control.
Orchestration requires unowned multi-step progress spread across handlers;
an existing flow owner can lack only its stop composition. A saga needs local
transactions with acceptable compensations/isolation/failure conditions, while
a command-race remedy changes a promised winner through an accepted domain
process. This move neither compensates nor invents such a remedy. Overlap
where those complete predicates hold is conditional, not ruled out by an extra
qualification. CC-61's existing unlinked region-qualification referral stays
broader: a fully stated region can need qualification without fitting either
new omission route. No older contract or admission is revised.

**Lifecycle/trial rationale.** Active after editorial admission; untested.
Known uses of this exact authored entry: none. The historical support survey
is not an application of these runtime/preservation qualifications.

**Admission record.** Original author: `coordination-cancellation-regions-k383`.
Revision-2 author/admitter: `coordination-failure-scopes-k490`,
under the owner's commissioned admission leaves `catalogue-coordination-k38`
and `catalogue-breadth-k20`. Independence: **self-admitted** — this supplies
no independent evidence. Whole-entry admission checked both complete yes
predicates (missing-decision revision 1, implicit-composition revision 2),
unknown union membership, ownership-dependent regroup, all typed conditions,
conditional fields, dischargers, near miss and distinct contrast, typed target
predicates and claim-level source limits. The durable evidence register owns
admission, source/overlap accounting and locators. Grouped review k489 is
triaged in k490; no in-session
reviewer or independent protocol/efficacy check is credited here.

**Revision record.** Substantive revision 2: material compatible-region,
recovery-work, hard-bound and outcome qualifications; corrected proposal near
miss and scoped primary attribution. Revision 1 remains historical. Immutable text
is its enclosing VCS commit or export digest; the evidence register maps it.

**Agent premise.** CC-62 leaves region selection to the designer without a
guideline. An agent may enumerate target/creation/effect paths or compare
candidate regions cheaply, but neither that inventory nor generated stop
calls establish control, required termination, acceptable losses or owner
authority. The register §8.3 proposes model-assisted candidate enumeration;
economic and selection benefits remain hypotheses for the trials.

## Examples

**Invented positive case.** A film-preview tool has one job owner and several
workers using job-private scratch space. Its contract permits abandoning a
preview; no cancellation-region policy is chosen, and a worker can spawn a
new decoder after another worker receives stop. The proposed region covers
all workers/descendants for that activation. Creation registers before execution
under the same gate as the committed cancellation decision; after that decision
new execution is inhibited. Completion can win before the decision and is
reported as completed, with its effects retained. Eligible remaining workers
must terminate under the declared runtime/fault assumptions and deadline;
the owner stays alive or transfers recoverable custody until their status and
cleanup qualify closure. Scratch space is reclaimed only after no old work or
effect can touch it. Observers receive pending status until termination is
established, and whole-job cancellation is unsuccessful completion. The design
still needs actual runtime/effect, crash/recovery, all-outcome and cost evidence;
this illustration executes none of those checks or guarantees.

**Invented contrast.** A batch analyser already records a complete region
policy, enforceable member/creation control, completion-race semantics and
qualified closure/recovery outcomes within its resource limits. Replacing it
with another region declaration addresses no omission. Both new routes fail
their omission clauses; retain that policy or undertake a separately scoped
known-decision repair if evidence changes. This differs from the near miss's
unimplemented termination guarantee.
