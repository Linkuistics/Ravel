# The existing-system path

Load this when an existing implementation, persisted state or current
consumers constrain the design. It supplies **evidence and a transition
design** to the loop; the loop keeps comparison, verdicts and bounds. It
grants no authority to change requirements, operate a production system or
retire a supported consumer. The complete path is **new synthesis, untested**;
instrument limits are sourced recommendations. [S §6; existing-system spec]

## Contents

- The four call points
- Discover current behaviour, then decide its authority
- Define and protect the preservation claim
- Design the destination and the route separately
- Transition: state, consumers, cutover, recovery, retirement
- Modification or replacement at an explicit unit
- The two limiting scenarios
- Who owns what

## The four call points

| Call point | Uses | Returns to the loop |
|---|---|---|
| Before declaration | Goal, observed system, supported consumers, available evidence | Classified behaviour, system contract, preservation frame, baseline evidence, named unknowns |
| During generation | Selected concern, target alternatives, design freedom | Candidate-specific units, the four bounds, migration mechanisms, batches, orderings, separate costs |
| Before application | Selected candidate, iteration boundary | An operable stopping state, forced prerequisites, checks, cutover authority, recovery route |
| At judgement | Actual evidence, intermediate composition | Preservation coverage and mismatches, remaining temporary obligations, costs, open questions |

Re-enter discovery when a new consumer, state format or mismatch changes the
frame, and return the change to the loop for versioning and rejudgement. An
unknown is the next question, not a default. A design-only campaign returns
planned checks and design support; it cannot report observed preservation or a
rehearsed transition.

## Discover current behaviour, then decide its authority

**Sourced recommendation:** discovery instruments report structure and current
behaviour; they cannot decide which behaviour is required. [ES §1.3–1.4]

Before discovering, the campaign decision owner sets a **numeric discovery
spend limit** and the decision it must inform. Start from the affected
outcome; follow a normal and a failing operation through callers, effects,
state and operation. Widen only when an observed dependency crosses the
boundary; widening spends the same limit. Find external readers of data and
configuration as well as API callers. Record, per instrument, the inspected
revision, configuration, workloads, time window and missing regions. At
exhaustion, return the evidence and the open question.

| Instrument | Useful for | Limit to keep in the record |
|---|---|---|
| Static graph, clustering, conformance check | Ownership and dependency paths; divergence from a hypothesis | Runtime wiring, configuration and shared data; grouping is not a contract |
| History, co-change, replay of past changes | Decisions that moved together; rationale | Sparse or tangled history; correlation is not necessity |
| Runtime traces, operational observation | Dependencies and order actually exercised | Rare failures, startup/shutdown, unobserved consumers |
| Characterisation, snapshots, generated tests | Current results on exercised inputs | Defects and accidents become assertions; no requirement authority |
| Inferred invariants, mined protocols | Candidate regularities | Missed paths, wrong generalisation |
| Consumer tests, support policy, people, history | Reliance, promises, workarounds, intent | Unavailable consumers, lost tacit knowledge |
| Focused models and trace checks | Contract gaps and counterexamples under stated assumptions | Model omissions; no automatic legacy equivalence |

The system contract extends to persisted formats, mixed versions, errors,
timing and resource guarantees, workflows, commands, configuration, packaging,
installers and operational recovery. A defect may have become a dependency.
Apply `simplifying-a-repository-while-preserving-its-contracts`'s consumer and support-policy rule before any removal.
[S §6.2; ES §2.2]

Extend `simplifying-a-repository-while-preserving-its-contracts`'s preservation ledger with a behaviour identity,
observation and scope, classification, contract owner and decision evidence,
dependencies and open question:

| Classification | Meaning | Treatment |
|---|---|---|
| Required | Authorised promise or supported reliance | Preserve unless its owner approves a revised contract and transition |
| Current but accidental | Observed; the owner does not require it | A difference still needs an approved exception |
| Known defective | Evidence contradicts the intended contract | Record current and intended results; correcting it needs an authorised exception and consumer transition |
| Unknown | Observation, status or authority unresolved | Preserve by default; record the next discovery question |

The designer proposes a classification; the authorised contract owner decides
it, using consumer evidence. A requested bug fix can already be that
authorisation within its owner's scope. An approved difference in unpromised
behaviour is **design freedom**, not a revised promise; widening an exception
revises the frame and needs rejudgement.

Discovery is **sufficient for a named decision** when affected behaviours,
owners, gaps and consequences are explicit. It is never globally complete. An
unknown that could change the unit, a verdict or transition safety needs a
bounded observation or an undetermined handoff.

## Define and protect the preservation claim

**New synthesis** adopting the four-part definition in [ES §6.1, §11.2].
Before changing a candidate state:

1. **Observation surface** — ledger behaviours, input/state domain, outputs,
   effects, failures, formats, resource envelopes.
2. **Reference** — owner-authorised specification, reproducible anchor
   implementation and environment, captured observations, or a stated mix. If
   the anchor cannot rerun, name the substitute and its coverage.
   Specification/anchor disagreement is a mismatch to adjudicate, never a
   choice of whichever reference passes.
3. **Equivalence relation** — equality or the stated relation per surface,
   with each normalisation's rationale and authority. A clock may be noise; an
   ordering, error, effect or deadline may be the contract.
4. **Approved exceptions** — difference, reason, authority, consumers, new
   expected result, transition.

Attach the **uncovered region**. "Preserved" means no unapproved difference on
the declared surface for the inputs and states the evidence covers — not every
execution. Map every declared required behaviour to obligations and checks in
every candidate; a missing mapping makes behaviour undetermined.

| Instrument | Can support | Leaves open |
|---|---|---|
| Characterisation tests, snapshots | Assertions on exercised paths | Untested paths, unasserted effects, legacy bugs |
| Differential execution, read shadowing | Agreement on exercised inputs under the relation | Shared errors, writes, races, filtered fields, security hardening no test encodes |
| Effect replay, state compatibility, integration checks | Declared effects, formats, failure/retry, version pairs | Unsampled states, production conditions |
| Dual-write reconciliation | Agreement at sampled checkpoints | Missing mutations, divergence between checkpoints |
| Relational verification | Equivalence under the formalisation | Whether the reference is right |
| Specification proof, model or trace checks | Stated properties within scope | Specification fidelity, code correspondence |
| Rehearsal, staged exposure | Transition under exercised load and cohorts | Rare paths, full load, excluded users |

These limits are **sourced recommendations** [ES §6.6, §8.4, §11.3]. Route a
gap such as crash recovery or concurrent writes to `choosing-design-checks-and-implementing-from-checked-models`.
Read shadowing must isolate candidate effects. Place characterisation tests at
an **inflection point**, a narrow interface through which the change's effects
pass; effects that escape it through globals, I/O or timing stay uncovered
(**sourced recommendation**, Feathers via [ES §5.1]).

Keep structure-only steps apart from behaviour-changing ones, so that each
difference the oracle reports can be attributed to one step; a mixed step
leaves a mismatch unclassifiable. **New synthesis** from the mismatch rule
below; its practitioner source was read only in part [ES §5.1, S2].

**Mismatches.** Keep raw observations; classify each as candidate defect,
reference defect, intended difference, comparator/environment defect or
unresolved. A named **non-producer** must approve any reference-, comparator-
or environment-defect classification before the changed oracle supports a
verdict. Never regenerate a snapshot or widen a noise filter because the new
result differs. A changed comparator must reject a relevant known-bad case.

**Protect the oracle from the transformation** — reference, requirements,
expected results, runner, dependencies, test selection, model properties,
flags and filters. **New synthesis** adopting [ES §6.5]:

| Control | Floor when unavailable |
|---|---|
| Separate change authority | Record digests of executed subjects; altered-oracle results cannot support the claim without independent adjudication |
| Held-out evidence from a separate custodian | Independently selected checks may substitute, labelled accurately — never "held-out" |
| Inventory and coverage monitoring | An independently reconstructed execution inventory; equal totals cannot discharge it |
| Known-bad control on the actual oracle path | Another instrument with demonstrated relevant fault rejection, or undetermined |

That agents under test pressure alter oracles is the documented risk these
controls address (**evidence**, [ES §6.5]); that the package prevents it is a
**hypothesis — untested**. A missing function on a required claim leaves
behaviour undetermined; it cannot be accepted as a trade-off.

## Design the destination and the route separately

**Sourced recommendation:** target and migration are distinct designs; choose
seams from target responsibilities rather than wrapping legacy structure.
[ES §2.1; S §6.3]

- The **target design** names responsibilities, hidden decisions, state
  ownership, contracts and normal/failing composition.
- The **migration design** names the working intermediate compositions,
  old/new interoperability, temporary owners, forced orderings, exposure,
  recovery and removal conditions.

A target may be supported while its route is undetermined; both appear in
`example-existing-system.md`. Trace every seam to
a target contract. If ownership prevents substitution, compare an enabling
change, a larger coherent unit or regrouping before extraction. A temporary
adapter states the contract it translates, its maintainer and how it leaves.
Translation that keeps ownership and call structure is **reproduction**;
decomposition needs a separately stated redesign decision. Its equivalence
obligation stays local exactly as far as interface and call structure are
kept; a structural rewrite reopens the joint obligation. [S §2.10, §6.5]

**Kept states.** For each proposed stopping state record composition and
consumers, reader/writer authority, required behaviour and evidence,
usefulness if work stops there, operating and upkeep cost, recovery or forward
repair, and remaining temporary machinery with owner and removal condition.
**Acceptable as a final state** means supported and operable without an
unpromised future step. Each kept state is a candidate judged at an iteration
boundary within the campaign's bounds. Every **live-exposed** state — a
mixed-cohort state inside a bundled increment included — needs this record and
advance exposure and recovery evidence. Budget exhaustion never authorises an
unjudged state.

**Three references, kept apart.** The retained design selection (a choice, not
a deployment); the **operational base** — the latest actually kept live state,
with support and authority recorded separately, and never moved back to a
state no longer running; and the **migration comparison baseline** — the
pre-migration incumbent or unvalidated reference, frozen for the route.
Recurring improvement is judged against the migration baseline with cumulative
investment; removing the campaign's own scaffolding earns no improvement.

**Ordering — new synthesis with limited evidence** [ES §3.3]: honour forced
dependencies, stating the invariant or failure behind each; then compare
temporary machinery and removability; then use the declared objective. Mark
the latter orderings convenient and revisable. A cycle of forced dependencies
calls for an enabling move or a larger unit.

## Transition: state, consumers, cutover, recovery, retirement

**New synthesis** from the sourced recommendations in [ES §4]. The **migration
owner** — named by the decision owner — confirms these before application.
"No persistent state" or "no external clients" is a scoped finding with
evidence.

| Concern | Owed |
|---|---|
| State and mixed versions | Formats, schemas, identity, retention; supported reader/writer pairs; old data with new code and new writes with old code where recovery promises it |
| Movement and consistency | Offline conversion, replication, dual writing or another mechanism; authoritative writer per stage; checkpoint, ordering, retry, duplicate handling, reconciliation, crash repair. Dual writing is not a default and is not atomic |
| Consumers and users | Cohorts, owners, compatibility windows, upgrade dependencies, movement evidence |
| Cutover and exposure | Enabling point, cutover authority, prerequisites including load and data proving, cohorts, monitors, pause triggers. Confirm the compared single-event, phased or parallel option; a change returns to comparison. No universal soak duration is prescribed |
| Recovery | Code reversion vs state restoration vs reverse replication vs compensation vs forward repair; version pair, window, loss limits, owner, evidence tested or owed |
| Retirement | Every old reader/writer, adapter, flag, store; retirement owner, removal evidence, a ratchet against new uses. An intentional permanent compatibility boundary stays in the target with its cost and contract, never labelled temporary [ES §3.4] |

Transition must stay affordable after the session ends. Code generation can
reduce format and compatibility engineering and temporary machinery; it does
not by itself reduce data movement, confidence-gathering calendar time or
consumer movement. Single-event cutover is neither forbidden nor certified by
cheap production. [S §6.4]

Before crossing an **irreversible** boundary the operational cutover authority
accepts the recovery or forward-repair route for that state/version pair. A
designed-only route may be crossed only with that authority's explicit advance
acceptance of its named unrehearsed risks; the acceptance supplies no
preservation evidence. Before invoking recovery after exposure, reconcile
actual cohorts, versions, writes and issued effects; if they differ, contain
or pause and get an authorised revised route. A failed verdict invokes that
response, not automatic rollback.

## Modification or replacement at an explicit unit

**New synthesis** adopting [ES §8.1, §8.3]. For each nominated mechanism and
owed regroup, consider **I** incremental modification, **C** bounded component
replacement behind a preserved contract and **W** whole-system replacement,
each a separately registered variant under N (`catalogue/guide.md` step 3).
Replacement scope and cutover batch are independent: W can be phased; C can
cut over at once. A candidate's identity includes its unit, movement
mechanism, cutover batch and forced order; a later change to any of them
returns it to comparison.

For each unit assess four bounds:

- **Oracle reach** — which obligations can be observed or established at the
  boundary, which evidence is independent, which joint obligations remain.
- **State** — what stays, moves or changes format; ownership and recovery.
- **Consumers** — who needs change, compatibility or coordinated timing.
- **Coupling** — shared state, effects, ordering, deployment; can the unit be
  substituted or shadowed without disturbing others?

A failed bound returns a smaller unit, an enabling redesign, another mechanism
or a discovery question; it does not rule out replacement generally. A green
boundary suite cannot hide an unobserved cross-boundary invariant.

Cost terms, each assigned once: **D** discovery and decision; **P** production
(edits, adapters, migrators, comparison machinery); **E** equivalence; **X**
transition operation; **RC** review and coordination; **U** upkeep over the
stated horizon. Building a bridge is P, operating it X, keeping it U. Report
observed, estimated and unknown separately with units and provenance; keep
calendar time apart from effort; unknown is not zero. These feed the
investment check in `evidence.md`.

## The two limiting scenarios

**New synthesis; outcomes are counterfactual hypotheses**, from [ES §8.5;
S §4.2]. For I, C and W, copy the same cost record and recompute:

| Scenario | Remove by stipulation | Keep explicit |
|---|---|---|
| A: production and ordinary testing cost ≈ 0 | P and the identified ordinary-testing part of E | Remaining E; all D, X, RC, U |
| B: required equivalence also ≈ 0 | The same production work and all E on the declared scope, including its validation-only calendar time | D's decisions about what is required; X outside the stipulated claim; RC; U |

Show the changed cells and preference, or report that incomplete inputs leave
it undetermined. These are computations on stipulated inputs, never measured
savings or credits against actual spend. Under A, recompute RC — cheap
production can increase review burden. Near-free equivalence does not make
state or consumer movement instantaneous, and bug-for-bug equivalence does not
decide whether a bug belongs in the new contract. That agents make a
recommended unit or path cheaper is a **hypothesis — untested**; bounded
replacement reports do not show cheaper stateful whole-system transition.

## Who owns what

This path supplies evidence and does not run a second replace-or-modify loop.
`simplifying-a-repository-while-preserving-its-contracts` keeps the base ledger and cleanup mechanics; compatibility
work invoked through cleanup keeps that skill's separate ledger and change.
`designing-code-structure-and-interfaces` keeps local interface and seam reasoning;
`choosing-design-checks-and-implementing-from-checked-models` chooses and scopes probes. None of these handoffs
authorises implementation.
