---
id: keep-parallel-composition-equivalent-to-a-serial-order
substantive-revision: 2
title: Keep parallel composition equivalent to a serial order (deterministic parallel patterns)
kind: re-conception
entanglements: [joint-verification]
origin: adapted
lifecycle: active
trial: untested
admission: self-admitted
aliases: [deterministic parallel patterns, serial-equivalent parallel composition]
conditional: [transition, checkability]
---

# Keep parallel composition equivalent to a serial order

Adapted from CC-50 of `docs/research/catalogue-coordination-a.md` in the
Grove repository: McCool's deterministic parallel patterns, the pre-book
Divide and Conquer paper, and the register's qualified reduction discussion.
McCool's HotPar 2010 paper was re-read in the scoped sections named in
Evidence; the other sources remain register-mediated. The parallel-programming
books were not read. The [guide](guide.md) owns selection and admission.
Examples and proposed checks below are invented, not application results.

Replace unrestricted task/data interactions with deterministic parallel
compositions whose specified observations equal one defined serial evaluation
for the same admitted inputs. The implementation still executes independent
work in parallel. Each pattern owns its input access, output ownership,
dependencies and combination rule, so changing task grain or scheduling is
permitted only within those qualified rules. This changes the software's
computation and interfaces, rather than merely drawing a serial model of
unchanged threads.

One possible serial history found after a run is insufficient: the specified
meaning must determine the observations independently of the permitted
scheduler choices. A parallel result matching one successful serial test
establishes neither universal equivalence nor failure/progress preservation.
The application can use the serial meaning for covered properties only after
the actual composition's equivalence has been established. Its runtime still
owes concurrency, memory visibility, resource and progress arguments.

Distinguish a completion-order bug from a contract permitting several results.
Selecting one serial result narrows that permitted outcome set even if it
satisfies every invariant. Such a change needs prior contract-owner authority
and separate requirement work; it is outside this preservation-only move.

## Selection

**Entanglement.** An invented manuscript assembler processes sections on
workers and appends their rendered text into a shared buffer in completion
order, violating its published promise to contain every section in input order.
Checking that property currently requires reasoning about all workers and
their publication schedules together. Local renderers are deterministic;
input-indexed private results followed by ordered concatenation would retain
parallel rendering while giving assembly a serial meaning.

### Route: joint-verification

**Choose when:** A named functional property of a computation currently
requires a joint argument about task schedules, data access or combination
across parts, and no qualified serial-equivalent composition already
discharges that burden; the actual computation can be changed to deterministic
parallel patterns with defined serial meanings, admitted input/access domains
and qualified nesting/combination; the property is covered by those meanings;
the actual implementation, environment and runtime can establish the required
equivalence while preserving every published outcome; and the complete design,
qualification and upkeep address the named reasoning burden within required
bounds. Check [every condition](#conditions), especially numerical semantics,
outside effects and progress. A speed-up goal or a serial model alone is
insufficient.

**Predicate origin:** new-synthesis. **Evidence:** [Evidence](#evidence),
mechanism claim adapted from CC-50; the burden, actual-world qualification,
preservation and cost predicate are authored here.

**Routing answer:** either.
**Question revision:** 1.
**Routing rationale:** the named property may depend on interference between
state owners, as with the shared output buffer, or on the order/grouping of
private partial results without mutable-state interference. Both require a
qualified composition meaning. The predicate requires neither the presence
nor the absence of baseline interference; both factual answers and unknown
retrieve it, with unknown still supplying no applicability evidence. This
route concerns the baseline property, not the interference the target removes.
**Origin:** new-synthesis. **Evidence:** [Evidence](#evidence), routing claim.

**Boundary effect:** inspect the actual delivery. Existing isolated workers
may keep their responsibilities while changing only access/combination rules.
If a currently joint computation or publication duty is divided among task,
pattern and runtime interfaces, that delivery separates a responsibility.
Name its baseline holders and target dischargers, including caller duties.
Actual separation or unknown ownership/separation owes the current-unit
regroup below; naming tasks alone does not establish a split. Recombining newly
proposed tasks is the separate inverse, not that baseline alternative.

<a id="conditions"></a>
### Conditions and route scope

All conditions apply to this one route and every selected pattern.

**Signals:**

- `joint-verification`: deterministic local computations produce a different
  combined result as worker completion order or task grouping changes, violating
  a fixed published result; permitted result variation alone is not this signal.
- `joint-verification`: a local algorithm change reopens a joint argument
  about other tasks' hidden aliases, pending outputs or publication schedules.
- `joint-verification`: the intended result has a serial definition, but tests
  and reasoning must still explore unrestricted task communication to justify it.

| Precondition | Type | Evidence needed; enabling work if absent |
|---|---|---|
| The serial meaning and covered property are defined for all admitted inputs | Well-formedness | Name input identity/order, operators, state, observations and equivalence relation before changing the computation. Include empty inputs, termination and exceptional outcomes. The contract owner confirms fidelity to required behaviour. Missing semantics return contract discovery, not an arbitrary successful serial run |
| Each selected pattern has an enforceable input/access/output/dependency contract | Well-formedness | Inventory every alias, callback, store, clock, randomness source and outside writer/reader. Map bodies need deterministic results from admitted stable inputs, no shared mutation or unaccounted effects; private result storage has exclusive ownership. A dependency graph must enforce readiness and disallow undeclared communication. Missing access isolation returns enabling work |
| Combination preserves the defined serial meaning under every permitted grouping and order | Preservation | Establish actual-domain algebra, representation, overflow and exception behaviour. The partial-result combine must implement the serial step's meaning, including applying the serial seed exactly once and qualifying identities for empty inputs/partials; associativity of a different combine is insufficient. Associativity permits regrouping, not permutation: an associative noncommutative operator can qualify only with input order retained. Unrestricted permutation needs commutativity too. Floating-point addition is not generally associative; a fixed tree is not automatically the baseline serial fold. Unknown equivalence returns another qualified schedule/algorithm or enabling work |
| Nesting, fusion and collisions satisfy their own qualified composition rules | Preservation | Check every nested task boundary, dependency, value lifetime and resulting observation. Do not infer arbitrary fusion or reassociation from valid primitives. For scatter, qualify collision exclusion, fixed priority/order or an equivalent combine over the actual inputs, and outside visibility. Atomic last-survivor scatter alone is nondeterministic and does not qualify |
| The actual implementation and environment discharge equivalence, visibility and lifetime duties | Preservation | Pattern/runtime owners establish the schedule-to-serial observation argument under the stated memory model, faults and allowed executions. Include correct dependency readiness, complete result assembly, safe reuse and no access bypass. A pattern name, lock, serial reference implementation or runtime advertisement is not evidence about this implementation |
| Every published outcome and invariant is preserved at each exposed stage | Preservation | Compare input domain, exact/tolerant results, permitted outcome sets, ordering, intermediate effects/visibility, errors, cancellation, failure, recovery, timing and progress at all affected interfaces. Selecting one permitted serial outcome changes the contract even if invariants survive; distinguish it from repairing an out-of-contract result. A new restriction cannot silently exclude published inputs. Any changed published outcome returns separate requirement work with prior contract-owner authority, irrespective of consumer inventory; no weakening branch is offered here |
| Required progress, faults and resources beyond the functional meaning are independently qualified | Preservation | Assign termination, fairness, bounded-pool/dependency starvation, failure/cancellation custody, external effects and required resource/timing bounds. Serial functional reasoning alone proves none of these. Dependent blocking tasks must be implementable on the actual runtime, not just an ideal unbounded pool |
| The complete change and qualification fit bounds and improve the named burden | Quality | Compare the unchanged joint check with pattern conversion, all attempted forms, serial-property checks, equivalence/runtime checks, copying/private storage, scheduling, lost freedom and upkeep. A quality unknown allows only the guide's pre-funded bounded probe after every hard qualification; no reduction in proof cost follows from fewer traces on a diagram |
| Contract, pattern, runtime and exposure owners accept their duties | Authority | Name each owner and the scope of its authority. Record what invalidates evidence: changed operators, domain, nesting, compiler/runtime, memory model, environment or published observations. Requalify affected duties before relying on a changed grain or schedule |

**Contraindications and alternatives.** If observations must depend on a
race winner or live task interaction that has no qualified deterministic
serial meaning, retain the current concurrent contract and check it. Where
known shared-state writers can state interference relations and stable
assertions, [give each thread a rely and a guarantee](entry-give-each-thread-a-rely-and-a-guarantee.md)
under its full predicate. If throughput/latency permit entire entries running
alone and the removed concurrency is authorised, [take concurrency out of the
verified scope](entry-take-concurrency-out-of-the-verified-scope.md) is an
alternative. If the promise is an order-independent aggregate and all updates
can commute while keeping the complete invariant table, [make updates
commute](entry-make-updates-commute.md) may fit instead. If qualification or
private storage exceeds bounds, retain the baseline or compare the owed local
regroup; do not buy a narrower check by omitting required outcomes.

**Near miss.** The assembler already has isolated pure renderers, ordered
assembly and current serial-equivalence evidence. Its new renderer has not
been checked against the section-format contract. The missing duty is local
conformance, not a joint schedule argument or absent composition discipline.
The predicate's existing-burden clause fails; repeating this move adds nothing.

**Forces.** A deterministic meaning can let an application property be reasoned
about serially and let grain choices vary within qualified laws. That freedom
is bought with constrained data access, explicit dependencies, algebra and a
runtime argument. Ordered noncommutative combination can retain more work
than arbitrary reduction; exact floating-point results can constrain grouping.
Private storage and nested scheduling may dominate performance. The source
advocates the approach; it measures no defect or verification-cost reduction
for this entry. Serial meaning is not serial execution or object linearizability.

## Application

1. The computation owner records the baseline parties, named property, joint
   burden and complete published observation surface. Fix the serial meaning,
   domain and equivalence relation without revising required results.
2. Assign isolated work, stable inputs, output slots and dependencies to a
   small nominated composition. Choose actual map, ordered reduction or other
   qualified primitives, rather than assuming the whole source catalogue fits.
3. Discharge the access, seed/identity, serial-step/combine and nesting premises.
   Keep input order for an associative noncommutative combine; qualify any
   permutation separately.
   Reject hidden effects, unqualified collisions or numerical approximations.
4. The pattern/runtime owners establish actual composition equivalence and
   the independent visibility, lifetime, failure, progress and resource duties.
   The application owner checks the named covered property on the serial
   meaning. Uncovered properties retain their existing joint arguments.
5. Qualify each exposed transition and stopping state before enabling the
   pattern. Compare the total check/design burden and runtime costs with the
   baseline and owed alternatives; record unsupported savings as unknown.
6. Permit grain, schedule or nesting changes only where current evidence
   covers them; otherwise reopen the affected equivalence and runtime checks.

**Transition (conditional field).** The migration owner accounts for in-flight
work, retained inputs, private outputs, outside consumers and partially applied
effects. Pin an attempt to its admitted input/contract version and one qualified
assembly path; do not mix completion-order writes with input-order assembly.
Temporary adapters/reference paths have named custody, upkeep and retirement
conditions. Every live stage needs actual preservation and supported stopping
evidence; unknown safety returns enabling work before exposure. Retire old
access paths only after required work/effects are accounted and no caller can
bypass the new discipline. OPL's incremental-transformation proposal is
register-mediated, secondary for PPP, and handed to catalogue-evolution;
it supplies no already-proved migration protocol here.

**Verification benefit (conditional field).** For the named functional property
and fixed observation scope, qualified equivalence permits using a serial
composition argument instead of enumerating arbitrary application schedules.
Compare relevant tasks, access paths, allowed groupings and joint dependencies
as proxies, alongside the full equivalence/runtime and property-check effort.
Interleaving reasoning moves to the pattern/runtime implementation where it
still exists; only inadmissible application interactions disappear from the
target. All unrepresented fault, effect, progress and resource properties
retain separate checks. One serial run does not prove a serial specification.
No measured verification saving or general determinism proof follows.

## Result

**Contracts.** For each admitted input, task bodies obey their access and effect
contracts; the composition returns observations equivalent to its defined
serial meaning under every admitted schedule. Dependency, combination and
publication owners enforce the qualified rules. Callers supply admitted inputs
and respect lifetime/access restrictions; the actual environment meets its
stated assumptions. Failures, cancellation, progress and outside effects follow
their separately qualified preserved contracts, not an implicit success-only
guarantee.

**Preserved obligations.** Preserve the named computation and every affected
published outcome, including any required order, exact result and timing.

| Obligation | Disposition and discharger | Check |
|---|---|---|
| Named covered functional property | Retained by application owner using the serial meaning only after equivalence | Serial-property argument and its transfer scope |
| Hidden cross-task access and arbitrary application interactions excluded by the target | Removed by actual access/dependency restrictions, enforced by task/pattern owners | All access paths and nesting/callback premises |
| Equivalence of actual parallel execution to serial observations | Introduced or moved to pattern/runtime owners; concurrency duties remain there | Actual-domain algebra, memory/schedule/composition argument |
| Deterministic combination, collision handling and result publication | Retained or introduced explicitly for combination/publication owners | Grouping/order/collision and complete-assembly checks |
| Progress, failures, effects, timing and resource bounds | Retained by runtime, task, effect and exposure owners | Independently qualified normal/fault/cancellation traces and bounds |
| Published input/output/error and intermediate observations during migration | Retained by contract/migration owners; no drop credited | Every exposed stage and stopping-state comparison |

**Costs and failure modes.** Copying, private buffers, dependency tracking,
ordered combination and qualification/upkeep consume resources. Hidden aliases,
impure bodies, clock/random inputs, reuse of pending outputs, scheduler-dependent
exceptions, reordered noncommutative combines and floating-point regrouping can
break equivalence. Pool starvation or worker failure can break progress despite
correct successful results. A reproducible fixed tree can still compute the
wrong published result. Performance comparisons of reduction forms establish
neither preservation nor this entry's efficacy.

## Check and recovery

Check **preservation** against the fixed baseline observation contract. Establish
the pattern premises and transfer argument; compare serial and parallel forms
over boundary cases and permitted grains/schedules as probes, recording finite
coverage. Exercise hidden alias/callback, duplicate/missing completion, collision,
empty input, numerical extremes, exceptions, cancellation and worker/pool failure
as applicable. A probe supports its observed cases only; actual equivalence and
required progress remain hard obligations.

Check **improvement** by measuring or judging the whole application-plus-runtime
argument and its maintenance footprint at matched scope/bounds, with private
storage and scheduling costs included. A failed algebra/access premise, an
uncovered observation, differing result or owed progress failure falsifies
qualification. No saving follows from simply replacing the test input with
one serial trace.

**Inverse/recovery.** Stop new admissions, settle or retain custody of in-flight
attempts and effects, and restore a baseline only where its actual safety and
published outcomes are qualified for the current state. After exposure, reverting
code need not undo effects or restore result custody. Forward repair or separately
authorised recovery may be necessary; unknown recovery safety returns enabling
work. Unrestricted communication reintroduces the joint application argument.

<a id="relations"></a>
## Relations

| Type | Target | Condition and reason |
|---|---|---|
| `alternative-to` | Baseline: retain current concurrent composition and its joint check | Required interactions lack qualified serial meaning, or complete conversion/qualification exceeds bounds |
| `alternative-to` regroup | Keep the baseline computation/publication duty under one current owner (unlinked) | Actual separation or unknown ownership owes this local alternative: nominate baseline holders, shared duty, serialisation/interface, complete outcomes and qualified transition/stopping state. Qualify its resource/progress bounds; one owner alone proves no safe execution. If one current unit already holds it, record that scoped fact rather than inventing a merge |
| `alternative-to` | [Take concurrency out of the verified scope](entry-take-concurrency-out-of-the-verified-scope.md) | Its full run-to-completion, entry-path, latency and authorised-concurrency-loss predicate holds; it serialises execution rather than retaining parallel computation |
| `alternative-to` | [Give each thread a rely and a guarantee](entry-give-each-thread-a-rely-and-a-guarantee.md) | Known shared-state writers can enforce interference relations and stable assertions under that entry's complete conditions |
| `alternative-to` | [Make updates commute](entry-make-updates-commute.md) | Order is not promised, every update has a commuting restatement and all invariant/freshness/application conditions independently qualify; this is not required for ordered concatenation here |
| `composes-with` | [Publish shared updates at phase boundaries](entry-publish-shared-updates-at-phase-boundaries.md) | The complete generation-isolation/private-result/exchange predicate independently holds; its publication and progress protocol still needs qualification. A serial-equivalent map does not imply a repeating phase exchange |
| `alternative-to` | [Choose linearizable concurrent objects](entry-choose-linearizable-objects.md) | The named concurrent property is expressible per shared object as its sequential specification and that entry's complete conditions hold. Some real-time-consistent object history supplies neither a fixed computation result nor cross-object atomicity |
| `composes-with` | [Prove on the abstract specification and refine down](entry-prove-on-the-abstract-specification-and-refine-down.md) | Its separate cross-owner property, refinement-preservation, concurrency-scope and affordable-refinement conditions hold. It relocates the proof without changing software boundaries; it supplies no deterministic runtime composition here |
| `alternative-to` | [Split a joint check along small, tight interfaces](entry-split-a-joint-check-along-small-tight-interfaces.md) | Costly interleavings, small visible interfaces, tight safety assumptions and paid discharge/partition checks independently qualify. It splits the argument with software parties fixed, rather than supplying deterministic access/combine rules |
| `composes-with` | [Allocate compatible subcontracts](entry-allocate-compatible-subcontracts.md) | A sufficient local allocation is absent and its defined, consistent, compatible refining composition and actual conformance independently qualify. Allocating duties supplies no serial-equivalent algorithm; patterns alone establish no contract-theory allocation |
| `inverse-of` | Restore unrestricted task interactions (unlinked) | Only with qualified effect/custody/stopping recovery; the joint schedule argument returns. Recombining newly proposed tasks is not the current-unit regroup |

## Evidence

**Origin.** Adapted mechanism from CC-50; the full predicate, necessary-answer
rule, conditions, obligations, checks, transition/recovery and examples are
authored synthesis. Sources are summarised, with one short checked quotation;
no book text, diagrams or code are reproduced. SPP is a register key covering
different texts, not a claim that its 2012 book was read.

| Claim | Support and limits |
|---|---|
| Deterministic patterns can retain parallel work while giving a specified serial meaning, with grain changes constrained by that meaning | McCool 2010, [HotPar paper](https://www.usenix.org/events/hotpar10/tech/full_papers/McCool.pdf), introduction and VI.E; scoped re-read, A (advocacy). VI.E: "Serial consistency allows this to happen automatically without changing the result of the program." This is CC-50's checked After quotation, about qualified grain choices, not a theorem for arbitrary implementations |
| Pure map, associative reduction, dependency-constrained task graphs and nesting have distinct premises; scatter variants differ | Same paper VI.A–C/E/F and VII.E; scoped re-read, A. Reduction's associativity does not establish permutation freedom. Atomic scatter is explicitly nondeterministic; merge-scatter's brief associative wording supplies no universal collision-order proof |
| Divide and conquer supports sequential or concurrent subproblem execution; incremental loop transformation proposes preserving serial equivalence | Register CC-50, PPP's PLoP 2002 paper and OPL's Loop Parallelism page; not re-read here, A. OPL is secondary for PPP and its transition proposal belongs to catalogue-evolution. Neither gives this entry a complete runtime or migration argument |
| Floating-point reassociation can change results; deterministic reduction constrains scheduling/grouping freedom | Register CC-50/§4.11, including Pro TBB chapters 8/16; not re-read here. McCool VI.F mentions semi-associative floating-point arithmetic for scans, not this reduction claim. A for the register-mediated warning; its X concerns a speedup comparison of reduce forms only. Per-machine repeatability is not baseline equivalence or cross-platform identity |
| Nondeterministic atomic scatter and branch-and-bound supply no deterministic contract here | Register CC-50 and §4.6; atomic scatter also in McCool VII.E, scoped re-read. No universal claim that every branch-and-bound algorithm is nondeterministic. An intentional guarantee change returns separate requirement work |
| Application reasoning can use the serial meaning only while actual composition premises hold | Our conditional transfer/qualification contract, informed by CC-50; no completed formal proof, defect study, verification-cost measurement or efficacy result for this entry |

**Admission record.** Author and admitter:
`coordination-serial-equivalence-k499`, commissioned by the repository owner's
catalogue-coordination maintenance mandate. Independence: **self-admitted**.
The full entry was read against the guide/schema, its one predicate and both
factual answer memberships/unknown retrieval, conditions, near miss and distinct
contrast, conditional fields, typed targets and owed current-unit regroup.
Active/untested after full revision-2 admission, not application validation
or independent admission. The durable evidence register owns triage,
admission/locator and source/overlap accounting; k492 reviewed revision 1.

**Revision record.** Revision 2 clarifies permitted-outcome preservation,
seed/identity and serial-step equivalence, works the no-interference membership,
corrects numerical attribution and links compared neighbours after k492.
Full admission repeats; no prior application exposure is carried. The external
evidence register maps the authored locator; the entry embeds no self hash.

**Agent premise — hypothesis.** McCool's human-era argument concerns a person's
local reasoning, testing and debugging of structured parallel code. An agent
might benefit from one defined functional meaning and explicit access rules,
but can invent purity or algebra and omit the runtime argument. Require actual
evidence and charge its context/check burden; no agent-cost reduction is observed.

## Examples

**Worked illustration (yes), invented.** The manuscript assembler admits an
immutable ordered section list. A renderer reads one section and fixed formatting inputs,
returns text with no outside effects, and stores it only in that section's
private slot. After complete qualified execution, assembly concatenates slots
in input order. Text concatenation is associative and noncommutative; adjacent
groups may combine without permutation. The serial meaning renders and appends
sections in input order, with empty text as the combine identity and any document
prefix applied once, not per worker. Actual runtime visibility, missing/failed work,
exception ordering, cancellation, storage and progress still need qualification.
Only then can the document-order property use this serial meaning. This is a
proposed design/argument, not an executed preservation result.

**Worked illustration (no), invented.** A variant already uses disjoint private
worker storage and immutable indexed messages. Only one collector mutates its
own buffer; no worker reads or disturbs another owner's state. Yet arrival-order
concatenation violates the same input-order promise, so checking document order
still needs the joint completion/assembly argument. Change the actual collector
to combine adjacent indexed chunks in input order, using empty text as identity
and one document prefix. This changes combination without removing shared-state
interference: the baseline has none. Admission stipulates stable inputs, pure
renderers, complete qualified delivery/visibility, preserved exceptional and
progress/resource outcomes, owner authority and affordable full qualification;
an application must establish them and the owed scoped current-owner/regroup
comparison. The proposal fits the complete route only under those conditions,
not from private storage alone. No execution or saving is claimed.

**Contrast, invented.** A laboratory aggregate promises exact equality to its
published left-to-right floating-point fold. Workers instead use a fixed balanced
tree. Repeatability at one grain is possible, but equivalence to that fold is
unestablished and can fail through rounding. The numerical-preservation condition
fails, unlike the near miss's already qualified composition. Retain the exact
order or qualify another equivalent algorithm; accepting a tolerance is separate
requirement work before this preservation move can proceed.

**Known uses.** None established for this complete entry. The cited pattern
catalogues and reduction performance discussion are not exact-entry applications.
