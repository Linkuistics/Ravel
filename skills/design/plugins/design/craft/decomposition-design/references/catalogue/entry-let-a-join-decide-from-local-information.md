---
id: let-a-join-decide-from-local-information
substantive-revision: 2
title: Let a join decide from local information (structured or acyclic synchronizing merge)
kind: re-conception
entanglements: [implicit-composition]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [structured synchronizing merge, acyclic synchronizing merge, local-information join]
conditional: [transition, checkability]
---

# Let a join decide from local information

Adapted from CC-60 of `docs/research/catalogue-coordination-a.md` in the
Grove repository: Russell, ter Hofstede, van der Aalst and Mulyar's *Workflow
control-flow patterns: a revised view* (BPM-06-22, 2006), WCP-7/37/38 and
§3.1's Multi-Choice discussion. Access here is register-mediated: that mining
pass read the report and pattern pages; this admission did not retrieve them.
The complete predicate, recovery qualifications and checks below are authored
synthesis. The [guide](guide.md) owns selection and counter-move rules.

A split starts some branches and a join must continue after all selected
branches finish. The join currently consults the surrounding process state to
infer whether another arrival remains possible. Instead, make the split and
branch protocol supply enough instance-scoped information for the join to
decide locally. A structured split/join region can guarantee one report on
every incoming branch, including an inactive report where work was not
selected. Alternatively, the split supplies a sealed selection manifest and
branches supply the corresponding terminal reports. These are two ways to
establish the same knowledge contract, not interchangeable engine features.

The join still owns mutable arrival/progress state and synchronisation. Local
knowledge removes its dependence on unrelated reachable process states; it
does not remove agreement, guarantee message delivery or establish crash-safe
external effects. This entry preserves a full join's completion rule. Firing
after a threshold while selected work remains is a different partial-join
contract, not a variant admitted here.

## Selection

**Entanglement.** An invented document-production workflow selects translation,
illustration or both, then assembles their required results. An existing join
owner searches the whole workflow graph and live state to decide whether to
wait; no split/branch-to-join contract states selection and arrival duties.
Adding an unrelated downstream loop changes that analysis. The full-result
promise is known; the parties' information composition is implicit.

### Route: implicit-composition

**Choose when:** A composition selects a finite set of branches for one
activation and must join all selected branches before its continuation;
split/branch-to-join selection and arrival duties are unstated, and a join's
decision depends on examining the surrounding process's possible future
states; separately arriving branch/selection reports must be tracked jointly
in mutable activation progress to decide when to continue; its split/branch
protocol can instead supply complete,
activation-scoped selection and terminal information within a region with no
cycle that can re-enable a branch in that activation; one join owner can hold
the arrivals and decide the continuation from that information; and the
actual protocol preserves every published result, failure and progress outcome
within its bounds. Check [all conditions](#conditions); continuation with
selected work still outstanding (including fail-fast continuation), an unsealed
contributor count or treating silence as evidence of non-selection fails this route.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
mechanism adapted from CC-60; the full preservation and implementation
qualification is authored here.

**Routing answer:** yes.
**Question revision:** 2.
**Routing rationale:** the question asks whether the required composition
needs a shared mutable state owner. Selected work completes through different
arrivals; the join owns their activation-scoped progress and continuation
decision. The mechanism localises that owner's inputs, retaining the shared
state. A stateless precedence on one event fails the route. Unknown retrieval
retains this candidate; unknown hard conditions prevent applicability.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** depends on actual responsibility ownership. Existing
split, branch and join owners may keep their duties and only change their
information protocol. Extracting selection reporting or join state from one
current owner divides a responsibility. Inventory all before/after duties,
including report producers, consumers and recovery. Separation or unknown
ownership owes the current-unit regroup in Relations; naming a split and a
join alone establishes no separation.

<a id="conditions"></a>
### Conditions and route scope

**Signals:**

- `implicit-composition`: a join scans unrelated live process state to decide
  whether its missing branch can still arrive.
- `implicit-composition`: adding an unrelated branch or loop changes a join's
  reachable-state analysis although its selected work is unchanged.
- `implicit-composition`: a skipped branch's silence is indistinguishable
  from selected work still running.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The composition requires joint tracking across separate arrivals | Well-formedness | Exhibit reports whose combined progress decides firing, and name the required mutable-state owner. A stateless one-branch continuation fails this route; zero or singleton selections within a qualifying multi-branch workflow still follow their explicit activation rule |
| Each activation has finite sealed membership, selection and a defined full-join continuation | Well-formedness | Identify case, activation/generation, branches and success/failure meaning, including zero selected branches. Seal before deciding; an open count, late contributor or unstated zero-case returns membership/contract work |
| The region cannot re-enable a branch within the same activation | Well-formedness | Check the actual split-to-join paths, nested splits, re-entry and concurrent instances. Scope this admission to an acyclic activation; repetition may repeat the entire isolated region with a fresh activation after its lifecycle closes. Arbitrary loops and overlapping re-entry are outside this contract |
| Local information distinguishes every selected terminal report from inactive, outstanding and invalid reports | Well-formedness | Establish either a structured region with exactly one logical report per incoming branch, including inactive reports, or a sealed selection manifest with identifiable reports for its members. A count alone suffices only with proved distinct one-per-member accounting and activation isolation; duplicate packets do not count as distinct branches |
| The actual split/report/join implementation preserves completion, failure and effect semantics | Preservation | Qualify delivery, persistence/recovery, atomic decision and continuation publication where required. Selected failure follows the baseline rule, not successful completion. For missing selected reports, the runtime/recovery owner supplies baseline-qualified failed, cancelled or indeterminate terminal accounting, or keeps the branch outstanding. Silence/timeout alone proves neither inactivity nor terminality. Every selected outcome must be accounted for before any continuation; include external effects and indeterminate continuation replies. An unqualified resolution returns recovery/progress enabling work; a local token model supplies no production protocol |
| Every published observation, error, timing, cancellation and progress outcome is preserved | Preservation | Compare baseline and proposed traces for all observers at every exposed stage. Inactive-report waiting must not violate a promised deadline. Unknowns return enabling work; changed published outcomes return separate requirement work with prior contract-owner authority, even if no outside consumer is known |
| Complete protocol and lifecycle costs fit the named bounds and address a demonstrated non-local dependency | Quality | Account for reports from skipped branches, manifests, retained state, recovery, stragglers and cleanup. Declare a baseline and a workload/bounds comparison; fewer graph reads alone is no net benefit. Quality-only unknowns follow the guide's bounded probe and exposure limits |
| Split, branch, join, recovery and exposed-interface owners authorise their duties | Authority | Name every owner and decision scope. Missing authority leaves a proposal; authorisation neither supplies preservation evidence nor waives bounds |

**Contraindications and alternatives.** If membership or re-entry cannot be
isolated, retain the baseline's qualified global reachability semantics or
return enabling design work; the source's expensive-analysis warning is not
permission to approximate it. If a multi-step flow has unowned progress and
its order/branching/failure handling is spread across handlers, [orchestrate
the flow](entry-orchestrate-the-flow.md) can establish a coordinator only
under its complete command/report, preservation and runtime-bound conditions.
An already owned join with non-local inputs does not satisfy that predicate
merely because it is a workflow. If an entire current split/branch/join group
fits one owner's bounds, consider the local regroup below. If the promise
requires a partial threshold, retain it and specify late-arrival/reset policy
in separate work; waiting for every selected branch changes that promise.
The same exclusion applies to a fail-fast continuation while selected siblings
remain outstanding; its late-arrival/cancellation contract needs separate work.
Reporting a failure before the continuation is not itself early continuation,
and still owes preservation of every published observation.

**Near miss.** An invented diagnostics workflow promises its first two of
three independent successful results immediately. Knowing that all three
branches were selected cannot justify waiting for the third. Full-join
preservation fails; this entry supplies neither partial firing nor a policy
for late results, cancellation or reset. Keep its current qualified partial
join while that distinct contract is designed.

**Forces.** Selection/reporting can replace future-state inference at the
join, but the split and branches acquire explicit reporting duties and the
join retains state, waiting and recovery. The register reports that global
OR-join analysis can have circular dependencies and that the local form has
loop restrictions. It reports no timings for that analysis. Neither less
analysis nor source product ratings establish a speed or reasoning advantage
for the authored protocol.

## Application

1. Record the baseline split/join rule, selected branches, terminal outcomes,
   observers and the non-local state the join actually examines.
2. Bound each activation's region and lifecycle. Specify zero selection,
   nested choices, failure, cancellation and repeated/overlapping runs; reject
   unqualified re-entry rather than treating it as an ordinary retry.
3. Choose a structured one-report-per-incoming-branch form or a sealed
   selection manifest/report form. Write the complete local firing rule and
   check equivalent decisions against the baseline.
4. Qualify actual reporting, identity, deduplication, recovery and continuation
   effects. Retain baseline guards until all published outcomes and bounds
   pass; a successful abstract trace does not qualify the runtime.
5. Migrate at an activation boundary, then remove only the non-local analysis
   replaced by qualified information. Keep required branch synchronisation.

**Transition (conditional field).** The temporary migration owner inventories
live instances, versions, outstanding work and every observer/report producer.
Old activations finish under their original join protocol; new activations
enter only through a fully qualified split/branch/join version. A supported
quiescent handoff may translate complete state with checked membership,
selection, arrivals and continuation status. Mixing protocols within a live
activation needs its own proved equivalence; it is not inferred here. Keep
the baseline as the supported stopping state until all relying work migrates
or is isolated. Before retiring old analysis, establish that no old activation
or message can affect new decisions. If stopping cannot be safe, return
stopping/recovery enabling work before exposure. Rollback routes new work to
the old protocol while current activations retain their qualified owner.

**Verification benefit (conditional field).** The proposed property is that
a continuation fires only at the baseline's full-join outcome, with the same
selected results/failure meaning. A join check can inspect one sealed
activation's selection, terminal records and decision instead of unrelated
future process states. Composition still owes completeness/truth of that
information, region isolation, actual delivery/recovery, effect semantics and
progress. Record the baseline states/branches inspected and the proposed
local state plus all retained assumptions as extent proxies. The source
models and these proposed proxies are not proof-cost measurements.

## Result

**Contracts.** The split owns sealed activation membership/selection. Branches
own the truthful, correlated reports the chosen form requires; skipped work
reports inactivity where that form requires it. The join owns mutable arrival
state, the complete local decision, failure handling and continuation custody.
The runtime/recovery owners implement the qualified delivery, state and effect
protocol and own missing-report resolution under the baseline rule. Without
justified terminal accounting, a selected branch remains outstanding; preserve
the baseline's progress outcome rather than inventing a successful timeout.
Every selected terminal outcome is accounted for before any continuation;
the zero-case and abnormal outcomes follow the specified full-join rule.

**Preserved obligations.** Preserve full-join results and all published
observations, failure, cancellation, timing and progress behaviour. This move
removes no selected work or external guarantee.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Infer future arrivals from unrelated process states | Removed: no party owes this inference once qualified local information replaces it | Compare baseline decisions with the local rule; no outside reachability read remains in the selected decision |
| Know which branches were selected or inactive | Moved to the split/branch information protocol | Inactive, missing and delayed reports remain distinguishable; reject unsealed membership |
| Await every required selected terminal outcome | Unchanged at the join | Delay each selected result; no normal or failure continuation occurs with selected work outstanding |
| Preserve progress when a selected report is missing | Unchanged guarantee; moved to runtime/recovery owners where engine-held state formerly discharged it | Crash a selected branch before reporting; only baseline-qualified resolution closes its duty, and preserved progress bounds hold |
| Keep activations and duplicate reports distinct | Unchanged isolation guarantee; introduced report identity/deduplication duties at the split, branches and join | Replay duplicates, old generations and overlapping instances; none satisfies another branch's duty |
| Publish and recover the continuation safely | Unchanged guarantee with runtime/join/recovery owners | Crash around decision/publication and uncertain effects; replay preserves the baseline contract |
| Close an activation and reclaim its state | Unchanged lifecycle guarantee; introduced report/manifest retention and cleanup duties at the lifecycle owner | No old work/report can affect a new activation; retention and progress fit the bounds |

**Costs and failure modes.** Missing reports can block a join; duplicates can
cause early firing if counted as independent branches. Re-entry can combine
different activations, and premature state deletion can accept old work as
new. Inactive reports and manifests add communication/state. Recovery and
effect custody remain costs even when non-local analysis disappears.

## Check and recovery

Check **preservation** against the baseline for each selected subset (including
empty), report ordering, delayed/inactive/missing/duplicate/stale reports,
selected failure, cancellation, concurrent activations and recovery. Check
**improvement** with the named dependency change: modify an unrelated path
outside the sealed region without changing the join's information contract.
Record remaining jointly inspected parties/state and total cost against the
baseline. These are proposed checks, not results.

**Falsifiers.** A reachable-state scan is still required for this decision;
an unknown branch is treated as inactive; duplicate arrivals satisfy two
members; a prior activation changes the new one's decision; continuation
occurs before the required full outcome; or reporting/waiting/recovery breaks
a published bound.

**Inverse/recovery.** Restore the qualified global-analysis join for new
activations; retain each live activation's protocol and state until safe
completion or a qualified handoff. Restoring a graph scan cannot undo effects
already emitted or repair an unqualified baseline.

## Relations

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | Put current split, branches and join under one owner (unlinked) | Actual separation or unknown ownership owes this current-unit comparison. Name the baseline group, same full-join contract, effects, isolation/trust and resource bounds; it is distinct from undoing a proposed extraction |
| `composes-with` | [Orchestrate the flow](entry-orchestrate-the-flow.md) | Only when the required multi-step flow's progress is unowned and its order/branching/failure handling is spread across handlers, with command/report and runtime bounds satisfied. Its coordinator may then use this qualified local join; either complete predicate can fail independently |
| `alternative-to` | Retain a qualified global synchronizing merge (unlinked) | Local membership/re-entry cannot be established but actual global semantics preserves outcomes within bounds. Circular-dependency warnings supply no correctness verdict for a particular engine |
| `alternative-to` | [State a partial join's late-branch policy](entry-state-a-partial-joins-late-branch-policy.md) | A threshold or fail-fast continuation with selected work outstanding is the required promise. It needs its own complete firing/reset/cancellation contract. The linked target qualifies only under its finite partial-threshold and omitted-lifecycle predicate; fail-fast continuation outside that scope still needs separate contract work |
| `inverse-of` | Restore non-local join analysis for new activations (unlinked) | The qualified old protocol remains available, with safe live-activation custody; no rollback of emitted effects is implied |
| `alternative-to` | Baseline: leave as is | Existing global analysis is qualified and changing it addresses no demonstrated dependency within the bounds |

## Evidence

**Origin.** Adapted from CC-60's local knowledge forms, with authored full
predicate, runtime qualifications, boundary accounting, examples and checks.
The general synchronizing merge is a contrast, not an alias for this move.
Aliases name the two source forms; their names supply no applicability evidence.

| Claim | Support and limit |
|---|---|
| Full and partial completion rules are different promises | Catalogue-solutions CS-29: Hohpe/Woolf, [Aggregator](https://www.enterpriseintegrationpatterns.com/patterns/messaging/Aggregator.html), correlation/completeness/reduction decisions and public completeness strategies (bounded reconsultation of saved primary text; A). Wait-for-all versus timeout/first-response completion is general-form consistency for this entry's existing full-versus-partial distinction only. Related responses establish neither finite sealed branch selection, terminal accounting, acyclic activation nor replacement of non-local future-state analysis. A missing-message timeout or rerequest supplies no qualified recovery or progress guarantee; first-response ignoring supplies no late-work custody. No aggregation algorithm, field, alias or protocol is added. |
| Supply join knowledge through structure or split/branch information | CC-60, WFCP BPM-06-22 §3.1 and WCP-7/37/38, via the research register's full primary read. The report distinguishes these from global reachable-state analysis. This admission has not read the primary anew |
| Local forms have scope restrictions; global analysis can depend circularly on other joins | CC-60 Costs/Alternatives. The register reports restrictions for loops except a repeated whole subprocess. This entry conservatively requires isolated acyclic activations; it supplies no algorithm for arbitrary cyclic models |
| Pattern semantics have formal models | Register T denotes the authors' coloured Petri-net models validated in their tool. No model was executed here, and the grade does not prove this authored distributed/recoverable protocol or narrower verification cost |
| Product support ratings | Register A is the authors' product evaluation, not comparative evidence for this entry and not a statement of present product support |
| Complete reporting, lifecycle and preserving protocol | Authored synthesis; failure/effect/identity/progress qualifications are not supplied by a count or by the report's token models. Implementation remains to be qualified in a campaign |

Catalogue-solutions CS-29 reconsulted the saved primary EIP Aggregator
problem/core solution, correlation/completeness/reduction decisions and
completeness strategies through the book notice. Fresh summary only, with no
adapted text, diagram, code or deployed example. The source footer licenses
specified core elements, not all surrounding prose. The external record
`docs/catalogue-evidence/solutions-stage-and-presentation-protocols-k537.md` owns
source referrals, unsupported fields, complete comparisons and locator mapping.

**Known uses.** The register reports source pattern/product support, not an
application of this complete authored contract; none is claimed here.

**Admission record.** Commissioned author/admitter
`coordination-local-join-information-k486`, under the repository owner's
`catalogue-coordination-k38` / `catalogue-breadth-k20` grant.
Independence: **self-admitted**. The whole entry was read against the guide and catalogue
specification: one `implicit-composition` yes route at question revision 2,
unknown membership retained, typed conditions, full-join near miss, complete
obligations, transition, checking limits and typed relations. Active and
untested at revision 2 after repair of k485's findings; no application or
independent efficacy support. The durable evidence register records the full
admission and revision-1 → revision-2 locator mapping; k483's admission is historical.

**Editorial locator update.** `coordination-partial-join-late-branches-k484`
linked the existing partial-join alternative after CC-61's independent admission.
The target must satisfy its own finite-threshold/omitted-lifecycle predicate;
out-of-scope fail-fast contracts still return separate work. Revision 2 and
its original k486 admission/admitter remain current; no full-join claim changes.
The evidence register maps the old and new source locators.

**Editorial locator update (solutions-stage-and-presentation-protocols-k537).**
Substantive revision 2, current admission and untested exposure remain.
Only the Evidence row, provenance and this locator note are added;
selection, necessary answers, conditions, mechanism, obligations, checks,
relations and examples retain their original bytes. The external record
`docs/catalogue-evidence/solutions-stage-and-presentation-protocols-k537.md` maps
the previous parent locator to this task's enclosing commit. No application
or efficacy claim follows.

**Agent premise (hypothesis).** Explicit selection/terminal inputs may reduce
an agent's need to infer future workflow state. Added report, identity,
failure and lifecycle duties may erase that gain. Test reasoning and
composition burden together; the source formal models establish no advantage
for AI-assisted design.

## Examples

**Invented positive illustration.** For the document workflow, selection is
sealed under a unique activation: translation, illustration or both. Each
selected branch reports its terminal result under that identity; the join
deduplicates reports by branch and waits for all selected results before
assembly. The empty selection, failure and cancellation outcomes match the
baseline. Assume the actual runtime's delivery/recovery/effect protocol and
all published bounds have been qualified. An unrelated later archival step
can change without entering this join's decision. These stipulations describe
a case, not a protocol implementation or execution result.

**Invented contrast.** A closed, acyclic batch has a preserving local-report
protocol, but sending reports for thousands of skipped branches exceeds its
communication ceiling. Its membership and full-join semantics are sound;
total quality cost fails. Keep the qualified baseline or compare a manifest
delivery under its own complete qualifications and bounds; fewer state scans
does not certify improvement.
