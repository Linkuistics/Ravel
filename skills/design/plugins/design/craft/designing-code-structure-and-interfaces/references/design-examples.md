# Design examples and trade-offs

Read this file when a choice remains ambiguous after you apply
`designing-code-structure-and-interfaces`. Linkuistics, who maintain the skill, wrote these examples.
They are not reproduced from the authors.
[The provenance record](../../../PROVENANCE.md#designing-code-structure-and-interfaces) maps the
conceptual sources. The signatures below are language-neutral sketches.

The examples use the terms of the skill's glossary. Ousterhout, Hickey and
Feathers are the three authors that the skill draws on. A *deep* module asks
little of its callers for the work that it does. *Entangled* concerns are
joined so that a reader cannot reason about one without the others. A *seam*
is a point where behaviour can be replaced without editing the code there. Its
*enabling point* is the place that selects the replacement, such as an
argument.

## Trade-offs to resolve explicitly

| Tension | Decision rule |
|---|---|
| Deep modules and independent concerns | Group code that shares knowledge or invariants. Separate concerns that vary independently. A deep public module can compose several internal modules. |
| Information hiding and transparent data | Expose stable domain facts when that simplifies composition. Hide the layouts of storage that only the system's own code reads, and hide incidental representations. Files that people or other tools use directly are an interface, and the principle "Treat stored files as an interface" of `SKILL.md` gives them a layout spec. A map still has a schema contract, and a class does not inherently entangle concerns. |
| Internal work and caller convenience | Put common mechanics with their owner. Keep genuine caller policy explicit, including freshness, durability and resource limits. Defaults must have documented semantics. |
| Useful generality and speculative extension | Prefer operations that simplify actual uses. Add extension protocols for concrete variation or a concrete test need. Account for their costs of configuration and compatibility. |
| Immutability and resource limits | Measure allocation, copying and retention. When mutation is justified, specify its owner, lifetime and synchronisation. Do not rely on an immutable wrapper around shared state. |
| Temporal decoupling and operational cost | A queue can separate the timing of a producer and a consumer. It also introduces decisions on capacity, ordering, duplicate delivery, cancellation, retry and observation. Use one when the required buffering or independent lifetimes justify them. |
| Design investment and delivery | Compare the expected benefit with the migration cost, the remaining lifetime and the scope of the task. Retaining a sound existing design is a valid outcome. |

## A report that reads live state

**Situation.** `report.render()` reads storage and the clock, updates shared
totals, and then formats text. Its call is short. But repeated calls can
observe different inputs, and formatting cannot be tested without storage
setup.

**Candidate.** Acquire a snapshot, and then use
`calculate(snapshot, rules, asOf) -> ReportData` and
`render(data, format) -> Text`. An orchestrator owns acquisition and delivery.
Keep a convenient public operation where it saves callers work. It can compose
these pieces internally.

- **Ousterhout:** count the obligations of real callers. A requirement that
  each caller coordinate snapshots, rules and delivery may make the interface
  worse.
- **Hickey:** verify whether calculation now depends only on explicit values.
  An immutable parameter that contains a live database handle retains the
  dependency. An immutable snapshot also needs a defined guarantee of
  consistency.
- **Feathers:** if acquisition cannot be supplied as values, identify the
  storage or clock seam and the enabling point that selects its test
  substitute.

**Counterexample and verification.** A complete snapshot may exceed memory
limits. Consider bounded input batches, or a stream with an explicit
transaction lifetime. Then verify whether those semantics satisfy the report.
Verify output compatibility, acquisition failures, repeatability for fixed
inputs, and the absence of hidden reads during calculation. Immutability alone
proves none of the acquisition guarantees.

## An error condition callers need not handle

**Situation.** Every caller asks whether a job is active before it cancels the
job. The job can finish between that question and the cancellation.

**Candidate.** If the domain wants eventual inactivity, offer
`ensureInactive(jobId)`, and let the scheduler own the coordination. Define
whether success means that the request was accepted or that the job is already
inactive. Define also how in-flight work is treated, and how completion is
observed. Repeated requests can then have one documented result, and callers
need not repeat a racy precheck.

This applies Ousterhout's preference for removing avoidable error cases.
Hickey's analysis still asks who coordinates the state transitions, and which
temporal assumptions remain. The scheduler must implement the guarantee. A
simpler name does not establish it.

**Counterexample and verification.** Billing may need to distinguish
completion from cancellation. Preserve that distinction, along with
authorisation failures and scheduler failures. Test repeated requests,
completion races, and work whose side effects cannot be undone. Defining an
acceptable inactive state is different from catching every failure and
returning success.

## A long, cohesive parser

**Situation.** A parser shares a grammar and a mutable cursor among several
helpers. A locale formatter sits beside it. One proposal merges everything,
because all the work is in-process. Another splits every function at fifteen
lines.

**Candidate.** Keep the grammar and the cursor invariants under one owner, and
expose a useful parse contract. Separate the formatter when its policy varies
independently. Extract parser helpers where they hide knowledge or establish
useful contracts. Their length is evidence to inspect, not a decision rule.

Ousterhout's depth test concerns caller knowledge. Hickey's simplicity test
concerns entanglement. Neither says that fewer files, more methods or local
execution alone establishes a better decomposition. If tokenisation has actual
independent consumers or invariants, it may earn its own internal module.

**Counterexample and verification.** A streaming consumer may need an
incremental interface and an explicit cursor lifetime. Verify the actual
consumers before you replace that contract with a whole-input parser. Preserve
malformed-input, randomised, algorithmic and regression coverage. Move the
cases that the new interface can observe to that interface, and retain
meaningful internal tests. Remove assertions on the order of helper calls only
after you account for the behaviours that they protected.

## A tool approaching retirement

**Situation.** A stable exporter will retire in six weeks. A generic framework
costs two days to introduce. It is expected to save ten minutes on each of two
remaining format changes. The current task is a one-hour defect fix.

**Decision.** Make the focused fix, and verify the affected contract. The
stated savings do not justify the migration. Revisit if the retirement is
delayed or new consumers appear. Revisit also if concrete defects show that the
current structure obstructs safe fixes.

Do not invent a larger future to justify abstraction. This decision is a
Linkuistics application of the accounting of design cost, not a numeric
threshold that an author prescribed.

## Diagnostic patterns

Treat these as prompts for inspection, not as automatic findings.

| Pattern | Inspect | Useful correction when supported |
|---|---|---|
| Pass-through layer | Does it preserve compatibility, translate a protocol, enforce policy, or provide a needed seam? | Remove a redundant hop. Retain and document a real contract. |
| Information leakage | Do callers share representation knowledge or reconstruct the same algorithm? | Give the decision an owner and expose the required operation. |
| Decomposition by execution phase | Do read, validate, and process modules all know one format? | Group shared format knowledge. Keep independent policies separate. <!-- tc: depart synonym-rotation because "validate" names a phase of the inspected code, not the act of verifying --> |
| Mutable context object | Which operations depend on hidden identity, time, or previous mutations? | Pass explicit values where possible and give transitions an owner. |
| Universal manager | Does one module combine unrelated policies and lifecycles? | Separate independent concerns, retaining convenient composition where useful. |
| Configuration replacing design work | Must every caller choose internals that could have a sound default? | Internalise common mechanics and expose genuine policy choices. |
| Cosmetic simplicity | Is the evidence only line count, method count, a familiar API, or an immutable outer wrapper? | Trace caller obligations and actual dependencies before claiming improvement. |
