---
id: bind-exception-handlers-to-nested-scopes
substantive-revision: 2
title: Bind exception handlers to nested scopes
kind: re-conception
entanglements: [missing-decision]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
conditional: [requirement, transition]
---

# Bind exception handlers to nested scopes

Read [Selection](#selection), [Application](#application), [Result](#result),
[Check and recovery](#check-and-recovery), [Relations](#relations),
[Evidence](#evidence) and [Examples](#examples).

Adapted from CC-63 in `docs/research/catalogue-coordination-a.md` in the
Grove repository: Russell, van der Aalst and ter Hofstede's *Exception
handling patterns in process-aware information systems* (BPM-06-04, 2006),
§3–§5 and the workflow exception-pattern pages, via the register. The
initial admission's official-report fetch failed; k490 re-read official §5.
The scope-binding mechanism is
source-supported on the register's account; the full omission predicate,
actual protocol qualification and invented cases are authored synthesis.
The [guide](guide.md) owns vocabulary, questions and counter-moves.

Keep the normal process sequence and its exception strategies separately
specified, with an explicit connection between them. Bind a strategy for an
expected exception type to a task or enclosing scope, block, process or
environment. For an occurrence, select the applicable binding at the most
specific enclosing construct. Its strategy states the failed work item's
treatment, the rest of that case's treatment and the recovery action. A
selected strategy owns that decision; executing it still needs qualified
participant, runtime and effect contracts. This is no generic language
exception API, automatic compensation or promise that every failure is handled.

## Selection

**Entanglement.** A normal workflow names distinct participants and nested
execution contexts, but for a named expected exception type it has no rule
selecting the responsible scope and its strategy. A task exception could
lead to retrying the item, continuing its peers or abandoning the case;
neither participant nor observer can determine the intended result from the
normal sequence. Adding a handler name without its three outcomes does not
discharge that decision.

### Route: missing-decision

**Choose when:** A named workflow has distinct participating activities and
a nested task-to-enclosing-context chain; a concrete expected exception type
can arise in it, but no exception-scope binding and strategy policy for that
type in the affected chain has been chosen in the interface, implementation,
effective configuration or design; the omission leaves responsibility and
the failed-item, other-case-work and recovery outcomes undecided; an
accountable composition owner can bind type-specific strategies with one
unambiguous most-specific selection for each supported occurrence, and its
participant/runtime/effect owners can execute those strategies under the
complete failure and recovery contract; all affected invariants and outcomes
are preserved or their changes have prior contract-owner authority; and the
whole change addresses that omission within required bounds. Check
[all conditions](#conditions). A partly chosen, contradictory or defective
policy for that type in that chain returns separate repair work. An absent
local calculation without distinct participants fails this route.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
CC-63's binding/strategy mechanism with authored omission and qualification.

**Routing answer:** yes.
**Question revision:** 1.
**Routing rationale:** applicability requires an absent rule deciding how a
participant's exception reaches other activities and their case observers,
so the missing decision concerns composition between parties. A local
error mapping alone establishes no such fact. The answer supplies no safe
handler execution; unknown question evidence retains this identity in the
union stream, while unknown hard conditions prevent applicability.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** depends on actual ownership. Adding bindings inside an
existing workflow owner can leave duties together. Extracting selection or
recovery from an existing activity/flow owner into a separate dispatcher or
handler interface separates responsibilities. Inventory policy, dispatch,
normal progress, effects and recovery before and after. Separation or unknown
ownership owes the current-unit regroup in Relations; the move does not
require a new service, separate deployment or invented split.

<a id="conditions"></a>
### Conditions and route scope

Every condition qualifies the route. Unknown well-formedness, preservation
or authority returns enabling work. A quality-only unknown follows the
guide's funded bounded-probe and exposure rules after hard qualification.

**Signals:**

- `missing-decision`: a named expected exception has neither a selected scope
  owner nor a stated failed-item, remaining-case-work and recovery strategy.
- `missing-decision`: a normal workflow connects several activities, but its
  design cannot say which enclosing context decides a particular failure.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The concrete omission fits the route | Well-formedness | Read interfaces, code, effective configuration and design for the named type/chain. Exhibit the blocked scenario and distinct parties. Existing bindings or a partial strategy for that type/chain return repair; a default intentionally selected is a decision, not an omission |
| Binding selection is total and unambiguous for the supported expected types | Well-formedness | Identify each occurrence's work item, case/activation, exception type, data-condition values and actual enclosing chain under an immutable policy version. Establish type matching and condition evaluation before selection, then select the innermost scope with an applicable binding. If type inheritance is used, the policy explicitly gives scope precedence over an outer exact-type match; that ordering is authored qualification, not a source type-system rule. At the selected scope exactly one type/condition candidate may apply. Disjoint conditioned bindings at one scope are legitimate; multiple applicable candidates, no binding, incomparable scopes or unstable/unknown matching need design work. Do not run every ancestor as fallback or infer a tie-break from type names |
| The three-part strategy is executable under the actual protocol | Well-formedness | State failed-item treatment, every other affected work item's treatment and recovery, with commands, outcomes and dischargers. Qualify retries, completed/running/future work, nesting, concurrent exceptions and conflicting actions on the same case. Define handler failure, escalation and unanticipated types under a separately qualified outer contract; scope precedence alone provides no escalation/retry/termination algorithm |
| Dispatch and recovery retain accountable custody | Preservation | Qualify observations, duplicate/late notification, failure before/after selection and effects, crash/restart and policy handoff. Serialize or otherwise reconcile conflicting case actions under an evidenced protocol. Retain uncertain work/effects and their owner until resolved; selection is not exactly-once execution. Required progress/time/resource bounds must hold even when a handler fails |
| All affected outcomes and effects are accounted | Preservation | Inventory dependencies from baseline and proposed normal/exception, migration and recovery paths, including outside participants/observers. Preserve results, failure reporting, order, progress, timing, resource and effect promises except specifically authorised drops. A more-specific strategy cannot bypass an invariant or outer guarantee. Completed effects persist; retries, compensation and cancellation each need their own real contract, not presumed rollback |
| Every changed owed outcome has prior owner authority | Authority | Establish publication and every responsible contract owner, including derived and outside-consumer guarantees. Complete the requirement record before exposure of a dropping branch. Unpublished owed outcomes also need their owner's decision. Unknown dependency/publication/authority scope returns discovery; no known consumer is not permission |
| Transition and stopping states retain qualified duties | Preservation | Establish complete activation/policy/selection/effect custody across old, new, mixed and recovery states. Exclude the omission scenario from any restored baseline or qualify its outcomes independently. Otherwise stop new exposure under an authorised contract retaining live work and recovery duties within bounds; unknown safety returns enabling work |
| The complete policy fits its required quality limits | Quality | Compare baseline and proposed normal, exceptional, concurrent and recovery workloads using declared latency, availability, throughput, retained-state and resource metrics/limits. Include dispatch, coordination, handler failure, compensation and migration costs. Separating specification supplies no measured benefit or cheaper checking |

**Contraindications and alternatives.** If an existing policy is chosen for
the type/chain, retain it when qualified or repair its known gaps. If there is
no enforceable unique nesting, first design an explicit supported ownership
and conflict rule; a flat rule is an alternative, not this move's hierarchical
delivery. Compare keeping current flow, policy and recovery together under
one owner when separation is proposed or unknown. A strategy that requires
unavailable termination, impossible rollback or unbounded recovery returns
enabling work or a preserving alternative; weaken outcomes only under the
requirement record. When only a remote wait bound is missing, compare the
remote-call entry on its complete predicate.

**Near miss.** An invented document-production workflow has no chosen binding
policy for an expected error. A proposal places a task inside two overlapping
peer scopes and gives both peers a handler for that error;
neither scope contains the other. The proposed most-specific lookup has two
winners. The unique-chain/selection condition fails. Establish supported
nesting or a separately qualified conflict rule before selecting a handler;
choosing whichever arrives first silently changes the outcome.

**Forces.** CC-63 motivates keeping unexpected-event treatment out of the
normal sequence's description and assigning expected failures by scope.
The entry retains explicit normal/exception interfaces and outer guarantees.
Extra policy state, dispatch, case-action conflict resolution, recovery
custody and versioned migration are whole-design costs. Neither an uncluttered
diagram nor a more-specific handler establishes safer or cheaper behaviour.

## Application

1. Establish the omission for the named type/chain. Inventory participants,
   dependencies, normal behaviour, every affected invariant/outcome and actual
   policy/dispatch/effect owners.
2. Specify the supported nesting, activation identity, type matching and
   policy version. Bind each expected type's strategy at intended constructs;
   state data-condition inputs, scope/type precedence and unique applicable
   matching within each scope, including disjoint same-scope conditions.
   Qualify unique most-specific selection for every supported occurrence.
3. For each selected strategy, state the failed-item, rest-of-case and recovery
   outcomes and their commands/owners. Keep normal control separate in the
   specification while recording the interactions explicitly.
4. Qualify actual execution, concurrency, duplicates, uncertainty, handler
   failure/escalation and unanticipated-type outcomes. Independently qualify
   any retry, cancellation, cleanup or compensation used. Obtain prior
   authority for all dropping branches; preserve the remainder.
5. Introduce only qualified activation/policy transition and stopping states.
   Retain outstanding selection/work/effect custody until evidence permits
   closure; publish only outcomes the protocol actually establishes.
6. Compare observed outcomes and full costs against the declared baseline and
   limits. Remove superseded dispatch paths only after no old activation,
   delayed notification or outstanding effect can depend on them.

**Transition (conditional field).** Inventory live activations, bindings,
selected and in-flight handlers, notifications, work and external effects.
New activations use a qualified policy version; old activations retain their
qualified semantics or undergo a complete evidenced handoff of membership,
selection and outstanding duties. Version labels alone do not prevent double
dispatch. Establish destination, mixed, stopping and recovery outcomes before
exposure. Restore the baseline only where the omission scenario cannot arise
or its outcomes qualify independently; otherwise inhibit new exposure under
an authorised stopping contract while retaining live work, uncertainty and
effect/recovery custody with required progress and bounds. Retire old paths
only after all remaining dependencies qualify closure. Observation and safe
stopping must fit the campaign's remaining limits.

**Requirement change (conditional field).** For every stage that stops a
provider delivering a published outcome, record the current promise, proposed
revision, dropped element and observable anomaly, classification/evidence,
affected consumers and derived guarantees, prior decisions of all responsible
contract owners and preserving alternatives. Continuing after an error,
discarding an item, cancelling peers, changing failure reporting, retrying an
effect or weakening a completion bound can each change owed behaviour.
Publication triggers accounting regardless of consumer location or inventory.
Unpublished owed outcomes still need owner decisions. An authorised loss earns
no preservation credit; unchanged outcomes need evidence. Compare qualified
draining/isolation, existing policy and forward repair before weakening them.

## Result

**Contracts.** For each supported expected type/activation, one applicable
most-specific binding selects a strategy with three explicit outcomes. The
composition owner owns bindings and precedence; strategy/runtime/participant
owners execute and reconcile actions; effect and recovery owners retain
custody through uncertainty. The normal sequence remains specified, with its
exception interactions and preserved outer guarantees explicit. Handler
failure/escalation and unanticipated types follow their separately qualified
contract; no source-backed universal handler or implicit ancestor retry exists.

**Preserved obligations.** Every inventoried normal/exceptional result,
invariant, effect, failure, order, progress, timing and resource promise except
specifically authorised drops, including outside participants and observers.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Choose the responsible binding and three-part strategy | Introduced explicit decision at the workflow composition/policy owner | Every supported occurrence selects one most-specific binding and names all three outcomes |
| Execute the selected work/case/recovery actions | Existing outcome duties unchanged or moved only under checked handoff to named strategy/participant/runtime owners; explicit dispatch duties introduced | Concurrent failures, duplicate notifications and handler failure cannot lose custody or cause incompatible case actions |
| Retain uncertain work and effects through recovery | Explicit recovery/dispatch accounting introduced; already owed failure/progress duties retained at their actual owners | Crash before/after selection and each effect; no success inferred from silence or a dispatch acknowledgment |
| Deliver retained normal, outer and outside-participant guarantees | Unchanged at their actual contract/effect owners | Compare every normal/exception/mixed/recovery path; local precedence cannot waive outer obligations |
| Deliver an outcome explicitly lost by the strategy | Dropped only under prior responsible contract-owner decisions | Match every lost observable outcome to its requirement record, with no preservation credit |

No behavioural obligation is called removed. **Costs and failure modes:**
binding/version state, type/context classification, dispatch and conflict
control, failure reporting, retained uncertainty, retries and effect recovery,
legacy migration; ambiguous scope/type matches, double handling, wrong-case
actions, suppressed outer guarantees, escaping future work and fictional undo.

## Check and recovery

**Result check.** Enumerate supported types and occurrence contexts; test
task binding overriding enclosing defaults and outward selection when no
inner binding applies. Include an inner supertype versus outer exact subtype,
disjoint same-scope data conditions and conflicting applicable matches,
alongside no-binding and incomparable
cases. Check that only the selected strategy executes unless an explicit
qualified escalation contract says otherwise. Exercise nested/concurrent
failures, future work, duplicate/late notification, handler failure and crash
before/after selection and each effect. Compare all three actual outcomes,
custody, outer guarantees and required bounds. Two winners, wrong-case action,
double effect, lost uncertainty or an unexplained bound violation falsifies
the respective claim. Finite executions cover prefixes, not universal
termination or completeness; retain protocol arguments and gaps.

**Preservation check.** Compare the complete outcome inventory with the
baseline across normal, exceptional, mixed and recovery paths, including
unknown types and observers outside the selected scope. Attribute each loss
to its prior authorised drop. A dispatch lookup test proves neither recovery
correctness nor narrower verification; no checking benefit is claimed.

**Inverse/recovery.** Use Transition's independently qualified stopping or
handoff state. Revise policy for new activations or transfer complete live
state/duties under evidence. Preserve every newly published outcome or obtain
prior change authority. Do not erase uncertainty, revive completed/cancelled
work or undo external effects by deleting bindings. An unsafe omission is
not a rollback target; retain supported custody and return forward repair.

## Relations

Known regions used by a strategy independently owe the cancellation entry's
membership/compatible-nesting, guarantee, surviving recovery/control work,
effects/outside outcomes, closure/reuse, bounds and authority qualifications.
That checklist applies even when neither omission route selects the entry;
an unqualified complete declaration returns enabling work.

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` regroup | Keep current activity, binding, dispatch and recovery duties under one owner (unlinked) | Separation or unknown actual ownership owes a comparison of current units under one owner, keeping every effect/trust boundary, outcome and resource bound. This is not recombining a hypothetical extraction |
| `alternative-to` | A flat explicit exception policy (unlinked) | Independently qualify type/context selection, all three outcomes, concurrency, recovery, effects, authority and bounds where no supported unique hierarchy exists. A flat policy is a different contract, not a hierarchical delivery |
| `alternative-to` | Baseline: leave as is | The policy is already stated and qualified, the omission scenario cannot occur, or a separately qualified stopping/baseline contract supplies every required outcome. Unknown safety returns enabling work |
| `composes-with` | [State a failure rule for a remote call](entry-state-a-failure-rule-for-a-remote-call.md) | Its complete independent-failure/waiting, absent-bound, owed-cost, actual stop/release, outcome and prior-authority predicate independently holds. It qualifies the wait and outcome of a call used by a strategy; nested binding alone supplies no wait bound, termination or effect-absence evidence. Compare timeout against a baseline whose scoped strategy is already established/authorised |
| `composes-with` | [Declare a cancellation region](entry-declare-a-cancellation-region.md) | A strategy's withdrawal needs an independently qualifying absent-region policy or unstated necessary-shared-state composition, with that entry's full membership, guarantee, actual runtime/effect, recovery, authority and quality conditions. Selection of a handler alone declares no region and proves no cancellation; a complete known region uses independent qualification outside that entry's omission routes |
| `composes-with` | [Run local transactions with compensations](entry-run-local-transactions-with-compensations.md) | Its whole cross-owner step/all-or-nothing concern, acceptable semantic undo, irreversible-last ordering, intermediate-state/isolation, progress and authority predicate independently holds. A strategy explicitly names compensation tasks/effect owners; most-specific selection supplies neither undo nor saga correctness |
| `inverse-of` | Restore or revise a qualified exception policy (unlinked) | Independently qualify stopping/handoff, retain every live work/effect/recovery duty and published guarantee or obtain prior authority. Structural reversal restores no effect or lost work |

## Evidence

**Origin.** Adapted expected-type nested binding and three-part strategy from
CC-63, with authored complete qualification. No source pattern name denotes
this whole authored move, so no alias is added. Taxonomy tuples, product
ratings and language mechanisms are neither aliases nor interchangeable
deliveries here.

| Claim | Support and limits |
|---|---|
| Separate normal sequence specification from exceptional treatment | CC-63 Before, WFEX BPM-06-04 §3–§5/site on the register's account. Specification separation, not evidence of semantic independence or simpler verification |
| Bind an expected exception type to task, scope, block, process or environment; select the most specific applicable construct | CC-63 Mechanics/After and k490's scoped WFEX §5 re-read. Checked quotation: WFEX, "Exception handling strategies defined for more specific constructs take precedence to those defined at a higher level". §5 permits data-conditioned strategies at one task. Actual total type/condition matching, scope-first inheritance ordering and unique dispatch are authored qualifications, not a source type-system theorem |
| Strategy states failed-item treatment, remaining-case work and recovery; designer names compensation tasks | CC-63 Mechanics/Obligations and CC-17's WFEX compensation strand. Summary only; no automatic rollback or runtime implementation follows |
| Anticipated types limit the scheme | CC-63 Obligations. Unanticipated types and handler failure need independent outer-contract qualification; they are not covered by scope precedence |
| Rollback may be unavailable | CC-63 Costs and §4.10 compare WFEX recovery options with WFRP Redo's data-state limit. The tension is the register's reading, not agreement between both sources; this entry demands actual effect/compensation evidence |
| Source assessment | CC-63 Evidence reports a literature review and survey of eight offerings, with broad support only for deadline expiry. A denotes that review/survey, not an efficacy experiment, universal runtime support or present product capability. The proposed binding scheme was not evaluated |
| Full omission predicate/yes implication, ownership-dependent regroup, execution/custody/authority/transition qualifications, checks and examples | New synthesis. No primary source or runtime proof for these additions; no guarantee is acquired merely by declaring a binding |
| Selection quality, reasoning savings or agent advantage | Hypotheses only; no application, measured costs, comparative result or independent efficacy evidence |

**Mining provenance.** CC-63 §3.5; register §1 WFEX access/reuse, §2.1
quotation checks, §4.1/§4.2/§4.6 (no CC-63 destination/restriction/drop
listed), §4.10, §5.1 product-support disposition, §5.2 taxonomy screen,
§5.3 WFEX accounting and §8.1/§8.3. The register reports both papers and
site read in full; initial admission did not re-read them. Official report locator:
`https://www.workflowpatterns.com/documentation/documents/BPM-06-04.pdf`.
The initial fetch returned HTTP 502. k490's official anonymous HTTP fetch
recovered BPM-06-04 and re-read §5's binding, data-condition and construct
precedence paragraphs; the evidence register records its digest and access.
Other source claims retain the register's access limits. Summarise-only: no source figure,
model or long passage reproduced. The short checked quotation and failed
mutation are mapped in the durable evidence register.

**Kinds and overlaps.** Only missing-decision is routed, yes at revision 1;
distinct participants make its implication necessary. Implicit-composition's
mutable-state answer is not implied by binding selection, which can use a
fixed policy and context; no such second route is added. Remote timeout
requires independent failure, costly waiting and an absent wait bound; this
move can select an in-process validation handler with no remote wait.
Refusal requires excess-demand admission before acceptance/effects; a
handler can act on accepted work. Cancellation requires a stopping omission,
not a type-specific binding; a strategy may continue every peer. Cleanup
requires resource lifetime or duplicate release; this move need acquire no
resource. A partial join needs non-failure proper-subset continuation;
exception binding supplies neither. Orchestration requires unowned multi-step
progress scattered across handlers; an existing normal-flow owner can lack
only exception policy. Saga and fault-transformer predicates respectively
need acceptable local-transaction compensation and a proved ideal-to-faulty
property-transfer transformation. Neither follows from the binding scheme.
These distinctions establish nonidentity, not universal exclusion; overlap
needs whole-predicate qualification. No existing entry's contract is revised.

Compare [feature precedence](entry-state-feature-precedence.md) only when
independently specified overlapping features have enumerable unwanted
interactions resolvable within one event without shared-state arbitration
across events. Scoped recovery can need that arbitration and need not have
pre-existing feature overlap; stateless cases can qualify both. Compare
[scope of control](entry-move-a-decision-into-its-scope-of-control.md) when a
repeated decision or same-action interpreted flag can reach every affected
unit with adequate information and an accepted preserving hierarchy. An
absent binding need involve neither repeated decision nor returned flag.
[Error removal](entry-define-errors-out-of-existence.md) needs several callers
with the same recovery, a normal result satisfying every need, no required
distinction or surfaced failure and prior outcome authority. A scoped strategy
can owe distinct failure reporting. None is an alias or automatic alternative;
where both complete predicates hold, qualify each independently.

**Lifecycle/trial rationale.** Active after editorial admission; untested.
Known uses of this exact authored entry: none. Neither the source survey nor
an invented case exercises its actual protocol/preservation conditions.

**Admission record.** Original author: `coordination-scoped-exception-handling-k384`.
Revision-2 author/admitter: `coordination-failure-scopes-k490`
under the owner's commissioned `catalogue-coordination-k38` and
`catalogue-breadth-k20` admission scope. Independence: **self-admitted**;
no independent support follows. Whole-entry admission checks the complete
missing-decision yes predicate/implication at question revision 1, unknown
union membership, all typed conditions, ownership-dependent regroup, typed
targets and triggered requirement/transition fields. The ambiguous-peer near
miss tests unique hierarchy; the already-chosen-policy contrast tests the
omission, a different fact. Durable admission/locator/source records and
controls are in the evidence register. Grouped review k489 is triaged in k490;
no in-session reviewer or application evidence is credited.

**Revision record.** Substantive revision 2: material total type/condition/scope
selection qualification, corrected omission signal and proposed-policy near
miss, independent region checklist and loadable neighbour comparisons.
Revision 1 remains historical. Immutable text
is its enclosing VCS commit or export digest, mapped by the evidence register.

**Agent premise.** The source's human-era concern is an overburdened normal
process description. An agent may enumerate bindings and contexts cheaply,
but separate text may also hide normal/exception interactions from a local
read. Explicit links, complete three-part strategies and actual recovery
evidence remain necessary. Easier selection/explanation or lower reasoning
cost for agents remains a trial hypothesis.

## Examples

**Invented positive case.** A publishing workflow already has one normal-flow
owner for assembling chapters and issuing a volume. For an expected missing
optional-image error, no policy is chosen in the nested chapter/volume chain.
The chapter strategy continues that item with a declared placeholder, leaves
other chapter work running and records the recovery action as reporting the
missing image without retry. The enclosing volume strategy for the same type
abandons the item and volume and reports failure; it applies only to items
without the chapter binding. Required credited-image errors are a different
type and keep their qualified outer failure contract. Each activation fixes
its binding version and context, and the most-specific strategy alone is
selected. All replaced-image and changed failure outcomes need prior owner
authority; obligations outside the selected scope remain. Actual duplicate,
concurrent, crash/recovery, effect and cost evidence is still owed. This
illustration executes no checks or protocol and certifies no outcome.

**Invented contrast.** A translation workflow already binds each supported
expected error to an unambiguous nested strategy with complete item, case
and recovery outcomes and independently qualified execution/transition.
Replacing that declared policy addresses no missing decision. The route
fails its absent-policy condition; retain it within its bounds, or scope
known-policy repair separately. This differs from the near miss's ambiguous
nesting.
