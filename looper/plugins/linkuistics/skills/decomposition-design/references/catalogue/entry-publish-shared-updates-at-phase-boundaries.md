---
id: publish-shared-updates-at-phase-boundaries
substantive-revision: 2
title: Publish shared updates at phase boundaries (bulk synchronous parallel steps)
kind: re-conception
entanglements: [step-coordination]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [bulk synchronous parallel, phase-boundary publication]
conditional: [transition, checkability]
---

# Publish shared updates at phase boundaries

Adapted from CC-21 of `docs/research/catalogue-coordination-a.md` in the Grove
repository: Our Pattern Language's Bulk Synchronous Parallel and Iterative
Refinement pages (OPL), and Geometric Decomposition's exchange phase in the
pre-book PLoP 1999 paper (PPP). Access in this admission is register-mediated;
the register read those pages/paper, not the parallel-programming books.
The selection and implementation qualifications are authored synthesis.
Examples and checks are proposals, not execution results. The [guide](guide.md)
owns the vocabulary, routing questions and selection procedure.

Tasks read a completed generation of shared inputs and compute the next
generation. Today, reads and writes are interleaved and fine-grained
synchronisation protects which generation each task uses. The move freezes
the inputs for a phase, keeps each task's results private during that phase,
and makes the completed exchange available before any task uses the next
generation. Phases may repeat, overwriting the previous generation. This
is neither a growing-set representation nor a promise of independent
progress during a partition.

OPL describes the invariant within a step: "The result of the computation
does not depend on the order of the execution of the tasks inside a step."
That is conditional on the design actually preventing same-phase interference.
A barrier alone does not freeze reads, resolve competing writes, provide a
distributed atomic read, or establish crash recovery. The contract below names
who must establish each of those duties where the computation needs it.

## Selection

**Entanglement.** An invented diffusion simulation divides a grid among
workers. A round is defined to calculate every cell from its neighbours in
the preceding completed round. Workers currently exchange and lock individual
cells to prevent a fast worker reading a neighbour's next-round value. The
locks protect the generation, not an externally required order among workers.

### Route: step-coordination

**Choose when:** Tasks owned by different units coordinate individual reads
or writes to keep a computation's shared inputs at the required generation;
the external promise specifies completed-phase results, not an order among
tasks inside a phase; each task can read only the preceding completed
generation and produce isolated results with an order-independent combined
outcome; every required exchange can complete before any dependent task starts
the next phase; and the boundary protocol preserves every published outcome,
including progress and failure behaviour, within the resource bounds. Check
[the preconditions](#conditions), including generation isolation, completion
and preservation; a speed-up goal alone does not satisfy this route.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
mechanism claim adapted from CC-21; the complete preservation/implementation
predicate is authored here.

**Routing answer:** no.
**Question revision:** 1.
**Routing rationale:** the question asks whether ordering or agreement is
required by the external promise. The coordination removed here is the
fine-grained order among tasks inside one phase, which the predicate excludes
from that promise. The completed-generation exchange and phase precedence
remain required and coordinated. An external promise of an order among those
tasks fails this route; the answer does not deny the boundary protocol.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** depends on the delivery. Existing workers that retain
their computation and state responsibilities can change only the protocol.
If a duty formerly under one owner, such as maintaining the generation,
publishing it or choosing its task set, is split across independently
responsible task/exchange interfaces, the delivery separates that duty.
Compare every such before/after responsibility, including consumer protocol
duties. A newly named role alone establishes no separation; unknown ownership
or separation conservatively owes the current-unit regroup in Relations.

<a id="conditions"></a>
### Conditions and route scope

All conditions apply to this one route.

**Signals:**

- `step-coordination`: tasks lock each exchanged value to distinguish the
  previous round from the round another task is still computing.
- `step-coordination`: a computation's result changes with worker scheduling
  because a task sometimes reads a same-round update.
- `step-coordination`: an iteration has a defined input generation but the
  program mixes its reads with publication of the next generation.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The phase's tasks, required inputs, result slots and completion rule are defined | Well-formedness | Name the phase/generation and every required contribution or a sealed manifest. An open contributor set has no complete boundary; establish membership before changing the protocol |
| All tasks read the completed input generation, which nobody mutates during the phase | Well-formedness | Trace every alias, callback, shared store and external input. Use retained immutable inputs or another qualified isolation mechanism; a read of a same-phase write fails this condition |
| Results stay private until exchange; their combination is independent of task order | Well-formedness | Name each result's owner and the actual combination. Disjoint slots suffice only if no task reads another's pending slot; multiple contributions to one slot need a qualified deterministic combination. Associativity alone does not establish commutativity, and floating-point regrouping need not preserve exact results |
| The exchange owner and participants enforce complete, generation-correct publication before dependent tasks advance | Preservation | Qualify the actual runtime/store protocol, including delayed/duplicate messages and visibility at every consumer. A timeout, a stale contribution or an incomplete exchange must not be mistaken for completion. A barrier that merely counts arriving workers is insufficient if their required data has not arrived |
| Every required output, invariant, error, timing and progress outcome is preserved | Preservation | Compare with the baseline's declared computation and all published outcomes, including external readers, cancellation and worker failure. Do not substitute snapshot iteration for an in-place algorithm without establishing equivalence. Unknown preservation returns enabling work; changed promised outcomes return a separate requirement proposal, not this route |
| The extra input/result storage, exchange and waiting fit the resource bounds and additional performance goals, and removed fine-grained coordination fails a named need | Quality | Estimate retained generations, copying, communication and straggler waits; compare the named bound with the baseline. Published timing/progress outcomes belong to Preservation above: an unknown deadline outcome blocks applicability and exposure, including a quality probe. No benefit follows merely from fewer locks |
| Owners authorise the protocol/state transition and its consumer duties | Authority | Name task, exchange and exposed-interface owners and the scope of their decisions. Authorisation does not waive preservation; missing authority leaves the move a proposal |

**Contraindications and alternatives.** If tasks must consume each other's
new results inside a phase, retain their current synchronisation or redesign
the algorithm in separate work. If the promise needs an externally visible
intermediate update, retain a path that delivers it; delaying it is a
separate proposal under the [requirement-record contract](guide.md#entry-form),
and earns no preservation credit here. If the work can instead be
restated as growing facts with identified contributors and agreement only
at one late outcome, [accumulate, then coordinate once](entry-accumulate-then-coordinate-once.md)
is an alternative under its full predicate, including that each published
interim read promised no more than the facts the serving unit has, or keeps an
agreed path.
If two interleaved concerns form a one-way sequence with no feedback and an
intermediate whose shared form is not a changing decision, [split into
phases](entry-split-into-phases.md) applies when its independent-change and
resource conditions also hold. If exchange or waiting exceeds the required
bounds, keep the baseline; the source warning about barriers is not a rule
that parallelisation is always preferable.

**Near miss.** An invented route planner relaxes edges immediately and
promises a caller that a subsequent relaxation uses every already accepted
improvement. A snapshot per round would postpone an accepted improvement to
the next round. The distinguishing fact is preservation of that published
same-round observation, not whether a barrier can be installed. Keep the
existing ordered path; a round-based algorithm needs separate requirement
and equivalence work.

**Forces.** Stable inputs and private results eliminate the need to order
tasks inside a phase for the selected computation. The exchange, membership,
publication and progress duties remain. Storage can hold two generations;
barriers wait for stragglers and required data. OPL and PPP assert the
correctness advantage of a phase discipline (A); no measurement of this
entry's reasoning or performance benefit is recorded. Register §4.11 retains
Reinders's contrary warning that barriers can limit scaling; it is a warning
from the register's SPP summary access, not a full-book or comparative result.

## Application

1. Write the existing phase computation and every observable outcome. Name
   tasks, read/write sets, external readers and the invariant each current
   synchronisation point protects.
2. Give every task the completed input generation and private result slots.
   State the exact combine, including conflicting contributions and numeric
   semantics. Verify schedule independence rather than assuming it.
3. Name the exchange owner and the generation/completion protocol; establish
   actual data visibility before dependent tasks advance. Include late,
   repeated and missing contributions, cancellation and worker failure.
4. Qualify preservation and bounds before removing any baseline protection.
   Include all consumers of that protection; migrating only one participant
   can leave legacy readers or writers unprotected.
5. Introduce the new form at a coherent phase boundary. Compare completed
   outputs and failure/progress outcomes with the baseline, then remove only
   the fine-grained coordination the qualified phase discipline replaces.

**Transition (conditional field).** Inventory live computations and readers.
The migration owner retains the baseline protocol while an old computation
finishes, or establishes a quiescent boundary at which its complete state
becomes the initial input generation. Do not mix old in-place writers with
new snapshot readers on shared live state without a qualified handoff.
Consumers bind to a named completed generation before the old protection is
retired. The temporary migration owner owns the handoff and the old path;
retirement requires every relying consumer/operation migrated or isolated,
with the preservation checks passed. Until then retain the old composition
as the supported stopping state. If it cannot be retained safely, return
stopping/recovery enabling work before exposure.

**Verification benefit (conditional field).** The property is that each
completed phase equals the declared phase function regardless of task
scheduling. Local checking can use a fixed input generation and one task's
private outputs. Composition still owes complete membership, input isolation,
the order-independent combine, correct publication and required progress.
Record the tasks and interfering read/write pairs in the inspected baseline
and proposed phase, alongside the retained exchange/runtime assumptions.
These are joint-extent proxies and proposed checks, not proof-cost savings.
Fault/recovery and external-reader behaviour need their own composition check;
they do not become local merely because a barrier exists.

## Result

**Contracts.** Tasks read only the phase's completed inputs and publish no
shared result while computing. The qualified exchange makes every required
result available for the next phase under its named generation. No dependent
task advances on missing or stale data. Failure and progress are governed by
the qualified protocol, not by a blanket guarantee that the barrier finishes.

**Preserved obligations.** Keep the declared computation's outputs and every
listed invariant and published outcome. No published behaviour is dropped
by this entry.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Order tasks inside a phase to protect input generations | Removed for qualified isolated tasks: stable inputs and private outputs make their order irrelevant | Vary scheduling; compare against the declared phase function |
| Read the correct generation | Moved from fine-grained protection to task/input owners' isolation and consumers' generation binding | Delay one worker and attempt a same-phase read or a stale-generation exchange |
| Receive every required contribution before advancing | Moved to the exchange owner and participants; membership and generation bookkeeping introduced there | Withhold a contribution: no dependent task may consume an incomplete next generation |
| Combine conflicting results and keep the computation's invariants | Kept with the named combination/application owners | Permute contributions and check exact output/invariants, including numeric semantics |
| Keep required completion, failure and observation outcomes | Kept with task, exchange and consumer-protocol owners | Worker failure, cancellation, delayed delivery and external-reader traces against every published outcome |
| Retain inputs and private results within storage bounds | Introduced with the storage/task owners | Peak retained state and reclamation only after all relying readers finish |

**Costs and failure modes.** Additional generations, copying/communication,
membership tracking and waits at each boundary. Hidden mutable aliases,
mixed-generation reads, conflicting output slots, incomplete exchange,
early reclamation and worker failure can invalidate the composition. The
selected duty moves to the phase protocol; total checking or execution cost
need not fall.

## Check and recovery

Check **preservation** on the same inputs and required outcome traces as the
baseline. Vary task order and message arrival; include stale/duplicate/missing
contributions, a failed worker, cancellation and any reader outside the worker
set. Compare every completed generation with a sequential evaluation of the
declared phase function. That finite comparison covers only tested cases;
it neither establishes all schedules nor replaces an invariant argument.

Check **improvement** by inventorying removed fine-grained synchronisation
and retained exchange duties, then measuring the named time/resource bound
on representative workloads with an intentionally delayed worker. Record
test-setup and reasoning burden for a changed local task separately from the
exchange check. Falsifiers include schedule-dependent completed values, a
consumer advancing on partial data, a published failure/progress outcome
lost, or barrier/storage costs exceeding the bound. No such check has run
for this entry.

**Inverse/recovery.** Before exposure, retain or restore the baseline from a
qualified complete generation. After results or effects have escaped, do not
restart or roll them back silently: reconcile with consumers under their
published contract, then change protocol at a safe boundary. Discarding
unpublished private results is safe only if the tasks produced no exposed
effects. A partial/unknown generation needs recovery work, not a presumed
inverse.

## Relations

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | [Accumulate, then coordinate once](entry-accumulate-then-coordinate-once.md) | Steps restate as growing facts, contributors/updates are knowable at a seal, only one late outcome needs agreement, each published interim read promised no more than the facts the serving unit has or keeps an agreed path, and all that entry's conditions hold; repeated overwrites alone do not qualify |
| `alternative-to` | [Split into phases](entry-split-into-phases.md) | Two interleaved concerns form a one-way sequence without feedback; an intermediate carries the second's needs; independent change/check, shared-representation and resource conditions all hold; recurrent neighbour exchange alone does not qualify |
| `alternative-to` regroup | Current computation under one owner | Where the delivery separates a current duty or its effect is unknown, compare retaining current tasks/state/publication under one owner with a local contract that keeps every published outcome and fits the resource bounds; no pre-existing entry's predicate is assumed |
| `inverse-of` | Restore the prior synchronisation protocol | Only at a qualified complete boundary with consumers/effects reconciled; an incomplete or exposed generation needs recovery first |
| `alternative-to` | Baseline: leave as is | The current coordination fails no named need, phase isolation/preservation is unresolved, or exchange/wait/storage exceeds the bounds |

The unlinked targets are intentional local regroup, recovery and no-change
alternatives, not missing admitted entries.

## Evidence

**Origin.** Adapted phase/exchange mechanism; predicate, routing answer,
boundary-effect test, failure/visibility qualifications, conditional fields,
checks and cases are new synthesis. The sources do not endorse this full
contract. No source code, diagram or long passage is reproduced.

| Claim | Support and limits |
|---|---|
| Shared results are withheld until the following step, and its communication completes before that step starts | OPL, Bulk Synchronous Parallel page, via register CC-21 (A). The register read the page; this paraphrase reports its phase discipline, not a qualified failure protocol. Iterative Refinement is named alongside BSP, but the register does not assign every quotation to one page |
| Task order inside a step does not change the computation's result | OPL, via CC-21, checked quotation in the opening. A, an asserted benefit under the step discipline; not a proof for arbitrary tasks. The per-task isolation/combine qualifications here are authored synthesis |
| Separate compute and exchange phases help establish correct non-local values; overlapping them can complicate that argument | PPP, Geometric Decomposition, PLoP 1999, via CC-21 (A). The pre-book paper was read in full by the register; the 2004 book chapter was not. No measured checking cost is reported |
| Barriers have a cost, and other parallel-programming advice warns against their scaling penalties | OPL's finer-step synchronization warning in CC-21 and SPP/Reinders's contrary warning in register §4.11 (A). SPP access was summaries, not the 2012 book. No speed-up result for this move or this entry follows |
| Complete predicate, necessary no answer, publication/progress/recovery contract and narrower checking proposal | Authored synthesis. No runtime implementation, mechanised proof, performance test or independent application of this entry is supplied |
| This entry improves agent selection, reasoning or transfer | Hypothesis only; no application/comparative evidence |

**Mining provenance.** `docs/research/catalogue-coordination-a.md` CC-21,
CC-U3's phase-discipline referral, §1 (OPL/PPP/SPP access and reuse), §2.1's
historical quotation check, §4.1's within-phase-order placement, §4.11's
barrier disagreement, §5.3's OPL/PPP/SPP accounting and §8.3's agent lens.
OPL is summarise-only with no adaptation licence stated; PPP's PLoP text
reserves rights outside its conference-copy permission; SPP's summaries
provide limited access. All are paraphrased with one short attributed
quotation from the register. This session performed no fresh primary fetch.
The Grove repository's `docs/catalogue-evidence/README.md`, under this entry's
revision-1 admission, holds source/proposal accounting, quotation/control and
locator records; the enclosing VCS commit identifies this exact text.

**Lifecycle/trial rationale.** Active after editorial admission; untested
because no actual application of revision 2 is recorded. Known uses of this
exact entry: none. Pattern descriptions and invented cases are source support
and illustrations, respectively, not application records.

**Admission record.** Author and admitter of revision 1: commissioned admission session
`coordination-commit-step-and-phase-boundaries-k377`, under the repository
owner's scope grant for `catalogue-coordination-k38` / `catalogue-breadth-k20`.
Author and admitter of revision 2: integration session
`coordination-commit-step-and-phase-boundaries-k495`, applying review k480
under the same scope grant.
Independence: **self-admitted**, supplying no independent support. The full
entry was read against the schema, route/necessary-answer implication,
conditional fields, typed targets and distinct near miss/contrast. The
durable register carries the read and immutable source-locator mapping.

Revision 2 repeats that full read. Published deadlines are Preservation;
Quality qualifies extra resource/performance needs only after preservation.
The near miss fails same-round observation preservation; the contrast now
distinguishes deadline preservation from memory Quality. The single no route,
question revision, boundary effect and conditional-field triggers are unchanged.

**Revision record.** Substantive revision 1 is the first admitted text. Source
locators bind to the commit recording k377; the generated input digest
separately identifies its projection inputs. No exposure is carried forward.
Revision 2, by `coordination-commit-step-and-phase-boundaries-k495`, repairs the
Quality/Preservation boundary and contrast (F3); the abbreviated requirement
referral now points to the guide's complete record (F6). Full admission is
repeated, active/self-admitted/untested; revision 1 has no exposure to carry.
An editorial change by `publication-scoping-consistency-reads-k568`,
integrating review `publication-scoping-consistency-reads-review-k567`, states
the accumulate alternative's interim-read condition in the Contraindications
paragraph and the Relations row as that entry's current wording has it, a
published read's contract rather than readers' tolerance; no route, predicate,
precondition or obligation changed.

**Agent premise.** Human-era guidance makes a phase discipline easier to
reason about than arbitrary shared-state interleavings. An agent might produce
and check isolated task code cheaply, but still owes exchange, generation,
failure and progress reasoning. Whether that reduces total burden is an
untested hypothesis. Storage, communication and straggler waits remain
machine costs regardless of who writes the program.

## Examples

**Invented positive case.** The diffusion simulation defines each output cell
as the mean of its neighbours in the previous completed grid, with fixed
boundary values and numeric semantics. Workers read that immutable grid and
write disjoint private tiles. The exchange exposes the complete new grid only
after every required tile arrives with the right generation; the old grid is
retained while anyone reads it. Worker failure follows a separately qualified
restart/error contract that keeps the published simulation outcome. Compare
every round with the declared sequential round function. These are stipulations
to illustrate the conditions, not a proved or deployed algorithm.

**Invented contrast.** A second batch simulation has the same isolated tasks
and preserved value semantics, but must finish a round within its published
deadline. One slow worker makes each exchange exceed that deadline, and
holding two grids exceeds its memory limit. Unlike the near miss, generation
values are sound. The deadline failure defeats Preservation; the memory
failure defeats Quality. Keep the baseline or qualify a different design
that preserves the deadline and fits memory. Relaxing the published deadline
needs separate requirement work and owner authority; fewer locks do not
compensate for either failure.
