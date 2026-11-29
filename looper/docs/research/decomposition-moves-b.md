# Design moves that make components separable — survey B

Independent research for `decomposition-moves-k4`, searched through 21 September
2026. The paired A survey and its notes were not consulted. This document is raw
material for the decomposition method, strategy catalogue and evaluation design;
it does not prescribe their final structure.

## Findings and evidence boundaries

The useful design question is what another component must know, assume or
coordinate to use this one correctly. Lines, files and deployment units are
different quantities. The sources below support changing representations,
responsibilities and protocols to reduce that required knowledge. They also
contain cases where extracting more units exposed shared decisions rather than
removing them. This is a synthesis of the cited examples, not a demonstrated
universal optimum.

The human's proposed AI advantage deserves two separate investigations:

- Smaller, explicit units might let agents work with less context, more reliable
  contracts and more parallelism. Existing experiments provide qualified support
  for particular interventions; they do not establish an optimum component size
  or the claim that agents benefit more than humans on equivalent work.
- Cheap coding **and testing** may make replacement preferable to incremental
  modification, especially with a working reference. This survey includes direct
  replacement reports and takes the near-zero-cost scenario seriously. A
  preference for retaining code cannot simply be inherited from human labour
  costs. Replacement and decomposition are nevertheless separate decisions:
  reproducing an implementation can preserve its boundaries or change them.

Evidence labels used below describe what a source can establish, not a numeric
ranking: **argument/example** explains a mechanism; **field report** records an
author's experience without a controlled counterfactual; **experiment** compares
specified treatments on specified tasks; **formal** establishes a conditional
result; **hypothesis** is this survey's proposed extension. Source-derived moves
and reported outcomes are cited. Contract formulations, counterexamples marked
as deductions, and proposed AI effects are this survey's synthesis.

## Coverage map

Searches combined the following concepts and followed references to original
papers, author publications and engineering reports. This is a bounded map, not
a systematic-review claim or a promise of exhaustive coverage.

| Area searched | Primary material inspected | What it covers; limits |
| --- | --- | --- |
| Information hiding, abstraction and interface depth | [Parnas][parnas]; [Ousterhout's modular-design lecture][ousterhout]; [Lampson][lampson] | Responsibility boundaries, hidden decisions, interface obligations. Arguments and examples; not agent comparisons. |
| Representation and functional composition | [Hughes][hughes]; [King][king]; [Moseley and Marks][tarpit]; [Codd's abstract][codd]; [Bernhardt's synopsis][bernhardt] | New composition mechanisms, constrained values, derived state, effects. Codd and Bernhardt were inspected only at the stated depth. |
| Consistency and domain ownership | [Vernon I][vernon1], [II][vernon2], [III][vernon3]; [Bailis et al.][bailis] and [author exposition][bailis-blog] | Invariant ownership, aggregate revisions, coordination. Formal verification techniques belong to the compositional-reasoning survey. |
| Boundaries revised in practice | [Shopify's follow-up][shopify]; [Uber DOMA][uber]; [Istiod][istio]; [Cockburn][cockburn] | Mature-system experience and interface proposals. Searches included “modular monolith lessons”, “microservices failure”, “cyclic dependencies” and “control plane monolith”. Industrial reports are self-selected. |
| LLM decomposition and contextual isolation | [FunCoder][funcoder]; [prompt-modularity study][modularity]; [CodePlan][codeplan]; [concepts and synchronizations][concepts]; [Repo0][repo0]; [Lost in the Middle][lost-middle] | Function generation, repository changes, architectural generation, contextual retrieval. Different interventions cannot be pooled as one module-size experiment. |
| AI replacement using a reference | [Bun rewrite][bun]; [JustHTML port][justhtml]; [C compiler experiment][compiler] | Firsthand reports found with rewrite/port/reference-compiler queries. Outcomes are recent; replacement economics and transition mechanisms need the existing-system survey. |
| Local prior work | [codebase-design skill][local-skill], [worked examples][local-examples], [provenance][local-provenance] | Assessed as current synthesis, not an authority that determines the findings. |

The search deliberately sought adverse experience. The strongest retrieved
longer-running accounts concern dependency accumulation and operational
boundaries in established systems. There are fewer inspected longitudinal
accounts of fine-grained in-process decomposition, and no matched longitudinal
human-versus-agent study in this corpus. New AI reports supply shorter-horizon
evidence, not a substitute for those missing observations.

## Criteria for reasoning about a component

The following are questions to put to a proposed boundary, synthesized from the
sources. They are not a checklist whose score proves independence.

| Criterion | Evidence to seek in a design | Human premise and possible AI difference |
| --- | --- | --- |
| A decision has a home | Identify which representation or policy can change without consumers learning its replacement. A phase boundary alone need not hide it. [Parnas][parnas] | Human change and comprehension costs motivate hiding. Agents may translate representations cheaply, but consumers still need a coherent contract. |
| An invariant has an owner | Name the state and operations that must be considered together. Explain obligations crossing the boundary. [Vernon I][vernon1] | Human domain modelling shapes the proposed owner. An agent can propose more alternatives; the business condition does not disappear. |
| Inputs carry usable guarantees | State what a returned value establishes, and whether later consumers must repeat an earlier check. [King][king] | Remembering conventions is a human burden; machine-checkable information can also constrain agent errors. The AI benefit remains a hypothesis here. |
| Effects and time are visible | Identify mutable state, external actions, ordering, failure and lifetime assumptions; pure-looking signatures alone are insufficient. [Ousterhout][ousterhout]; [Bernhardt][bernhardt] | Smaller contexts may help agents only if these assumptions travel with the interface. |
| The interface earns its cost | Compare the capability hidden with the obligations exposed, including performance assumptions. [Ousterhout][ousterhout]; [Lampson][lampson] | Learning an extra API can become cheap; semantic obligations and runtime costs still need accounting. |
| Dependencies reflect the intended independence | Show which units must change or be reasoned about together, including data and callback dependencies. [Shopify][shopify] | Team ownership is not identical to agent task allocation. Compilation boundaries may support either, but wrappers do not establish independence. |
| Composition has an explicit account | Specify who assembles results, resolves conflicts and handles incomplete work. [Bailis et al.][bailis]; [concepts and synchronizations][concepts] | Agents can write coordinators cheaply. Whether the coordinator is correct remains a property of the whole design. |
| Logical and operational units are distinguished | Explain why code isolation requires, or does not require, separate processes and deployment. [Istiod][istio] | Operator staffing is a human constraint that automation can alter; network hops and coordinated upgrades have additional causes. |

“Small enough” can therefore refer to implementation volume, information needed
for one change, an invariant's state space, or operational responsibility. An
evaluation must say which. A deep public operation can contain several small
internal units; conversely a tiny function can require knowledge of a large
mutable object graph. These are proposed distinctions for the trials, not a
claim that any one measure subsumes the others.

Cohesion should consequently be explained through shared knowledge or a shared
obligation: name why these responsibilities belong together, then give a change
that should remain local. That is a proposed operational interpretation of the
criteria, rather than an assumption that nearby files or similarly named classes
are cohesive. Agent task allocation may cut at different places from team
ownership; the explanation of the boundary should survive that reassignment.

## Candidate design transformations

Each row gives an entanglement, an actual change and its resulting contract.
The costs and counterexamples are deductions unless a source case is named.
The AI column explicitly identifies the human-era premise and a possible changed
argument. None of these adaptations is established merely by the historical
source. Row identifiers are local reference handles, not a catalogue taxonomy.

### Representation, computation and state

| Move; evidence strength | Entanglement → design change | Resulting contract | Costs and counterexamples | Human premise → AI hypothesis |
| --- | --- | --- | --- | --- |
| M1. Hide a representation decision; **argument/example**, [Parnas][parnas] | Several stages understand one layout → place representation-sensitive operations behind one owner. | Clients request domain operations without encoding the layout. | A fine-grained accessor facade can still leak structure; merge shared knowledge before extracting wrappers. | Human edit propagation is expensive → agents may patch many sites cheaply, but hidden coupling can still defeat limited-context changes. |
| M2. Return evidence in a value; **argument/example**, [King][king] | Validation establishes a fact that downstream code must remember → parse into a restricted representation. | Successful construction supplies the represented guarantee, e.g. non-emptiness. | Construction and conversion cost; an immutable value cannot guarantee a remote resource remains available. | Humans forget checks → explicit values may prevent agents from inventing undocumented preconditions. |
| M3. Derive redundant state; **argument/proposal**, [Moseley and Marks][tarpit] | Multiple stored answers must stay synchronized → retain authoritative inputs and derive results. | A result is a function of named inputs or a named snapshot. | Recalculation may be prohibitive; caches need invalidation and freshness contracts. Performance can justify stored derivations. | Humans struggle with state combinations → cheap code generation does not itself remove combinations, but may lower the cost of derived implementations. |
| M4. Separate production from acceptance; **argument/worked example**, [Hughes][hughes] | An iteration loop mixes candidate generation with termination policy → expose a lazy sequence and separate consumer. | Producer defines candidates; consumer defines acceptance and required look-ahead. | Productivity, retention and cancellation matter. A stream abstraction can obscure resource ownership. | Humans gain reusable composition mechanisms → agents may generate policy variants independently if the sequence contract is precise. |
| M5. Compute decisions as values, execute effects at an edge; **author synopsis**, [Bernhardt][bernhardt] | Calculation depends directly on I/O → supply values to a core and interpret its result in an effectful shell. | State snapshot in; decision or proposed actions out; execution outcome handled explicitly. | Snapshot staleness and partial execution remain. A shell that contains all real policy is no simplification. | Humans benefit from easy tests → cheap testing may reduce that saving, while deterministic local context may still help agents. |
| M6. Split at a genuine consistency boundary; **practitioner example**, [Vernon I][vernon1] | One aggregate unnecessarily serializes unrelated work → separate owners after identifying transactional invariants. | Each owner commits its invariant; cross-owner work has a separate policy. | Coordination, retries and compensation may replace local atomicity. Splitting shared invariants without that policy is invalid. | Human domain alignment motivates aggregates → agent-friendly size is an additional criterion, not permission to drop an invariant. |
| M7. Regroup invariant-bearing state; **counterexample**, [Vernon III][vernon3] | Proposed children jointly determine parent validity → keep that state under one owner; isolate bulky independent content separately. | One operation observes and updates the invariant-bearing cluster. | Larger local reasoning unit; payload separation introduces loading rules. Use when the rejected split merely exports consistency work. | Humans dislike oversized objects → agents might tolerate different sizes; neither benefits from unspecified consistency. |
| M8. Separate read representation from mutation ownership; **practitioner argument**, [Vernon II][vernon2] | A convenient navigation/query shape dictates mutable ownership → obtain query results through a distinct representation. | Reads declare shape and freshness; commands retain explicit owners. | Additional models, joins or projections; stale reads and duplicated definitions. A simple single-store query may need no second model. | Humans avoid duplicated models → agents may maintain them cheaply, provided their relationship remains checkable. |

Codd's abstract provides a related but narrower precedent: protecting users
from changes to internal data organization. It supports investigating logical
versus physical representation; it is not being cited as evidence for a complete
read/write separation architecture. [Codd][codd]

### Dependencies, interfaces and coordination

| Move; evidence strength | Entanglement → design change | Resulting contract | Costs and counterexamples | Human premise → AI hypothesis |
| --- | --- | --- | --- | --- |
| M9. Replace object navigation with identity and explicit resolution; **practitioner argument**, [Vernon II][vernon2] | Ownership spreads through mutable references → hold identity; resolve outside the invariant owner. | Identity names a peer without granting implicit mutation or loading. | More queries and orchestration; identities alone do not prevent hidden global lookup. | Humans struggle to track object graphs → agents might reason locally if resolution obligations are supplied. |
| M10. Put external mechanisms behind purposeful ports; **design proposal/example**, [Cockburn][cockburn] | Application decisions depend on UI, database or device details → define purpose-specific interactions and adapt mechanisms. | Port specifies application meaning; adapters translate external protocols. | Adapters and simulated tests require conformance checks. A port per operation can add ceremony without isolation. | Humans want independently testable application logic → agents may create adapters cheaply; realism of the boundary still matters. |
| M11. Move responsibilities to break cycles; **field report**, [Shopify][shopify] | Nominal components depend on each other's internals → move shared responsibilities or invert a dependency after identifying ownership. | Foundational capability has fewer outward assumptions; consumers depend on its stable role. | Relocation and indirection have costs. Moving everything into a shared utility bucket merely conceals coupling. | Team communication motivated the original work → agents change that cost, but a cycle can still demand joint context. |
| M12. Group services behind a domain boundary; **field report**, [Uber][uber] | Many consumers understand many service details → introduce domain-facing access and constrained dependency structure. | Consumers use the domain's capability while internal service organization can vary. | Gateway growth, policy leakage and bottlenecks; an indiscriminate facade can become a new dependency hub. | Human ownership and discoverability matter → generated routing lowers some effort, but semantic fan-out may persist. |
| M13. Consolidate deployment while retaining logical interfaces; **field report**, [Istiod][istio] | Units always version, scale and operate together → package them together. | Internal contracts remain; lifecycle coordination becomes local to one deployment. | Larger failure domain; unsuitable when isolation, trust or independent scaling is actually required. | Operator cost motivated consolidation → AI operations may lower it without making distribution free. |
| M14. Change the operation or merge design before demanding coordination; **formal, conditional**, [Bailis et al.][bailis] | Concurrent updates threaten an invariant → seek an operation/representation whose permitted merges preserve it. | State assumptions, allowed operations and merge semantics, plus any remaining coordination. | Some invariant/operation combinations still require coordination. Commuting updates alone do not preserve every business constraint. | Human implementation cost influences choices → cheap agents expand the alternatives worth trying; the formal condition is unchanged. |
| M15. Isolate concepts and make connections explicit; **prototype/case study**, [Meng and Jackson][concepts] | Features know each other's implementation → independent state/action concepts connected by synchronization rules. | Concepts expose actions; composition separately specifies triggering and data flow. | Framework and rule semantics become dependencies; debugging may require reconstructing distributed control flow. | Human conceptual understanding motivates the model → per-concept agent contexts are promising but need comparative trials. |
| M16. Remove an unnecessary promise, or propose a requirement change explicitly; **worked examples**, [Parnas][parnas], [Vernon III][vernon3] | A promise forces coupling → distinguish incidental constraints from required behaviour before weakening it. | Revised guarantee and affected consumers are named. | A real requirement change needs acceptance. Faster code cannot compensate for delivering a different obligation unnoticed. | Human negotiation and compatibility costs matter → agents can produce alternatives cheaply, but cannot decide which user outcome to abandon. |

### Replacement as a design move

| Move; evidence strength | Entanglement → design change | Resulting contract | Costs and counterexamples | Human premise → AI hypothesis |
| --- | --- | --- | --- | --- |
| M17. Rebuild a bounded implementation from its contract and reference; **field experiments**, [JustHTML][justhtml], [Bun][bun] | Existing structure makes a desired change costly → construct a replacement, optionally with different internals. | State preserved observations, accepted deviations and the evidence used to compare implementations. | Oracle gaps, copied defects and integration assumptions; a port can retain the same entanglement. | Human rewrite labour and delay dominate → near-free construction and testing can reverse the comparison. |
| M18. Strengthen representation-level lifetime guarantees; **field report**, [Bun][bun] | Cleanup obligations are scattered across callers → encode ownership and cleanup in types or resource objects. | Lifetime transfer and cleanup responsibility become explicit. | Foreign interfaces, unsafe operations and shared ownership can escape the guarantee. A language change alone is insufficient. | Manual review was expensive and fallible → agents may make broad conversion affordable; guarantees still need correct boundary modelling. |

M17 can apply to a whole program as well as one component. Its decomposition
value comes from freedom to choose a better internal design while preserving an
agreed exterior. It is not necessary to perform a long sequence of local edits
if a replacement satisfies the same goal at lower total cost. Equally, choosing
replacement does not by itself say which new boundaries to choose.

## Worked changes and rejected first designs

**KWIC: change the representation boundary.** Parnas contrasts processing stages
sharing storage details with modules that hide line storage and circular-shift
representation. A virtual representation can replace materialized shifts behind
operations. He also removes an unnecessary ordering promise, widening the
implementation choices. This is a constructed comparison, not a production
post-mortem. The proposed agent adaptation is to supply those operations as the
local task contract rather than repeatedly supplying the shared layout. [Parnas][parnas]

**Numerical iteration: introduce a different composition mechanism.** Hughes's
Newton example separates generation of approximations from deciding when they
are adequate. Changing absolute to relative tolerance changes the consumer.
An iterator-based analogue is this survey's adaptation; it must specify resource
and termination behaviour appropriate to its language. Extraction helps because
the computation was reformulated to expose a useful intermediate object. [Hughes, §4.1][hughes]

**Aggregate boundaries: first split, then refuse another split.** Vernon's large
Product example creates contention between otherwise unrelated work. Smaller
aggregates change the consistency boundary rather than merely adding classes.
[Part I][vernon1] Subsequently separating Task from BacklogItem would make
completion depend on state outside its owner. The example considers eventual
updates and stakeholder sign-off; the latter changes what completion means.
The final design keeps tasks together and addresses bulky content separately.
[Part III][vernon3] This supplies opposing moves under the same design approach.
For an agent, a larger invariant-bearing unit may be preferable to several
small tasks whose missing composition protocol must be invented.

**Shopify: clean wrappers were not enough.** The 2020 follow-up describes cycles
that survived componentization and interfaces that added indirection. The team
revised responsibilities and dependency direction, and reconsidered how much
interface ceremony was useful. A broadly used core such as Shop should not
acquire outward dependencies indiscriminately. This is experience from ongoing
work on an established system, not a before/after controlled study. AI could
lower wrapper-maintenance costs; that would not establish that the wrapper hides
the coupled decision. [Shopify][shopify]

**Uber: recover a useful boundary above existing services.** DOMA describes
benefits from early service independence followed by difficult dependencies and
cross-service work at greater scale. Domains, gateways and a constrained
dependency structure recover a coarser interface without requiring every domain
to become one service. Human ownership is prominent in the account; treating a
domain as an agent context unit is an untested adaptation. [Uber][uber]

**Istio: undo an operational split.** Istiod consolidated control-plane
components that were normally deployed and versioned together, while preserving
logical code boundaries and APIs. Separate data-plane and external-CA boundaries
still had reasons to exist. The failure was not proof that modular code was
undesirable: the deployment decomposition did not earn its coordination cost.
Agent automation could change that cost calculation, which must be revisited
rather than assumed. [Istiod][istio]

**AI replacement: an existing reference changes the available move.** Willison
reports a Python-to-JavaScript JustHTML port in roughly 4.5 hours using an
existing implementation and implementation-independent parser tests. The
reported run includes explicit skipped script-related cases. It demonstrates a
bounded, test-rich replacement, not production equivalence for arbitrary
libraries. [JustHTML][justhtml]

Sumner reports Bun's AI-assisted Rust rewrite reaching the existing suite on all
platforms in 11 days, at roughly $165,000 in API-equivalent cost before merge.
The intended mechanical port retained familiar architecture; attempted crate
separation still required dependency-cycle repairs. Human monitoring and later
validation continued. This makes replacement a credible option while providing
no controlled incremental alternative or long-term outcome. The author's
employment by the model supplier is disclosed. [Bun][bun]

These reports support considering replacement positively. They do not imply
that it must be chosen, or that cheap reproduction automatically produces a
better decomposition.

## Design freedom, required behaviour and replacement economics

The method needs a preservation account before it can judge a transformation.
The following distinction is this survey's proposed synthesis of the examples:

| Kind of obligation | What a designer may change | What must remain visible |
| --- | --- | --- |
| Required user outcome | Implementation, representation and internal organization | The outcome and its relevant failure, timing and consistency conditions |
| External compatibility constraint | Internals behind the constrained surface | Which clients, persisted data and protocols depend on it |
| Incidental implementation choice | Freely, subject to the actual obligations | Why it was classified as incidental; examples alone may not settle this |
| Proposed requirement revision | Only as an explicit alternative for acceptance | The changed user outcome, benefits and affected consumers |

The source examples expose a consequential distinction: weakening an unnecessary
internal promise and changing the meaning of a domain outcome are different
acts. Their permissibility cannot be inferred from how much simpler the new
design looks. See M16 and the KWIC and aggregate cases.

For the rewrite hypothesis, a useful **conceptual cost decomposition**, not a
measurement model, is:

`total = discover required behaviour + construct + test + transition + coordinate + future upkeep`

Compare that total for incremental modification, component replacement and
whole-system replacement against the same desired outcome. Past implementation
effort is sunk cost. An implementation that already works is also an asset: it
supplies examples, algorithms, boundary cases and potentially an executable
comparison oracle. Its availability changes the feasible strategies, not just
the speed of typing code.

Under the human's limiting assumption, set **both construction and testing costs
near zero**. If “testing” includes establishing all the required equivalence,
set that cost near zero too; do not reintroduce it under a new name. Rebuilding
can then be preferable whenever it produces a better target without greater
remaining discovery, transition or coordination costs. There is no general
reason in that scenario to favour a succession of small edits. A stateless
library with a stable exterior is an especially plausible replacement unit;
a stateful system can also qualify when its remaining transition obligations
are small or cheaply solvable. These are hypotheses for comparison, not
prescriptions against whole-system replacement.

For current empirical cases, distinguish what the available oracle actually
observes. Matching a reference on a tested input set does not logically establish
all other inputs, resource bounds or concurrent histories. Nor does it decide
whether an existing defect is required compatibility or something to fix.
This is a limit of the inference from observations, not a claim that producing
better tests must stay expensive. The reference and independent specifications
can complement one another.

Cheap replacement also changes a traditional modularity argument. Hiding a
decision need not primarily save the cost of editing consumers; it can define
what is safe to replace independently. On the other hand, if whole-system
reproduction and checking become cheaper than maintaining many contracts,
larger replacement batches might win. High internal decomposition and large
replacement batches are compatible. Trials should not conflate patch size,
replacement scope and component granularity.

## What the AI evidence actually tests

These are documented results from the inspected versions, with this survey's
inferences bounded to the intervention. “Supports” below does not mean an
independent replication was performed here.

| Source and intervention | Reported evidence | What it does and does not support |
| --- | --- | --- |
| [FunCoder, 2024][funcoder]: recursive function decomposition, recomposition and generated-test consensus | The HumanEval ablation separates one-pass and two-pass decomposition from consensus; the tested combinations improve over direct generation while using more tokens. | Positive evidence for a generation procedure on coding benchmarks. It does not isolate long-lived architectural granularity or show small modules always win. Human decomposition is not the matched control. |
| [Kang, Seo and Kim, 2024][modularity]: modular versus inlined **few-shot examples** | APPS and CodeContests experiments with specified CodeLlama and DeepSeek models find no consistent modular-prompt advantage. Their modularity measure relates function count to cyclomatic complexity. | A useful counterexample to “modular examples always improve generation”. It does not manipulate a target repository's invariant ownership, contracts or architecture. It therefore cannot settle the human's architectural claim. |
| [CodePlan, 2023][codeplan]: dependency-aware planning for repository edits | The abstract reports evaluation on interdependent changes spanning multiple files and improved completion relative to planning-free baselines. | Evidence that dependencies can matter beyond a local coding task. Abstract-level inspection only; it is not an experiment that first makes the repository more decomposed. |
| [Meng and Jackson, 2025][concepts]: concept-local generation plus explicit synchronizations | The Conduit case uses restricted concept contexts; synchronization testing exposes omitted conditions, including an invalid creation sequence. The authors discuss fragmented control flow and state that systematic comparison remains future work. | Directly relevant AI architecture case, with explicit composition failures. Supports feasibility and a mechanism to test, not a comparative productivity or correctness advantage. Its synchronization semantics are part of the trusted design. |
| [Repo0, August 2026 preprint][repo0]: requirements and components represented as aligned DAGs, then architecture evolution | Uses add/split/merge/revise moves before generation with a common TDD scaffold. Evaluates six Python repository-reproduction tasks; the inspected main text details three and refers to supplementary results for three. Ablations examine evolution, ordering and related context. Unguided repeated revision can worsen the reported outcomes. | More direct architectural evidence than function-count studies. Limits: one recent preprint; thresholds tuned on held-out examples; semantic scoring and adapted tests involve model judgments; only specified backbones and tasks. Supports testing constrained redesign, not maximizing decomposition. No matched human comparison. |
| [Lost in the Middle, 2023/2024][lost-middle]: position of information in long contexts | Retrieval and question-answering experiments show performance can depend on where relevant information appears. | A motivation for contextual isolation, **not** evidence of a code-module size threshold. Applying it to agent architecture is a hypothesis. Abstract inspected. |
| [Carlini's C compiler experiment, 2026][compiler]: parallel agents implementing a compiler with test feedback | Agents stalled on the same kernel failure until a harness mixed reference-GCC and new-compiler outputs to isolate work. The author still reports interacting failures and an incomplete drop-in replacement, despite compiling substantial projects. | A working reference can create independently actionable tasks as well as check output. The author describes extensive harness work; this is a capability experiment, not a controlled rewrite-versus-refactor comparison or a proof that implementation and testing are already free. |
| [JustHTML][justhtml] and [Bun][bun]: reproduce an existing implementation with reusable tests | See the worked cases rather than counting them again as independent studies. | Positive replacement evidence. Shared model-provider involvement in Bun and the compiler report makes their evidential independence limited. Neither measures long-term architectural maintenance against an incremental alternative. |

Taken together, these sources warrant trials of explicit interfaces, restricted
contexts, architecture revision and replacement. They do not warrant treating
“more components” as the treatment. To assess “even more than for humans”, the
evaluation needs comparable goals and must separate a human learning/coordination
cost from an agent's context, tool and recombination costs. This is an evidence
requirement for that comparative claim, not a demand that every useful move await
a human-subject study.

## Disagreements and failure mechanisms to carry forward

**Small implementation units versus deep public interfaces.** Ousterhout's 2016
lecture even offers a rough human-oriented class-size range while emphasizing
depth over size. That numeric advice has no demonstrated agent optimum here.
Its deeper concern is the cost of exposed obligations. Agents could make extra
APIs cheaper to learn and keep synchronized; the possibility strengthens the
case for testing finer internal decomposition without assuming every internal
unit should become a public interface. [Ousterhout][ousterhout]

**Generality versus useful specialization.** Lampson's hints deliberately resist
a universal rule. His Pilot/Alto comparison illustrates how an ambitious,
generalized interface can complicate the implementation and its dependencies.
The proposed AI question is whether cheaper construction changes the value of
several specialized implementations relative to a difficult generic one.
Runtime coupling and the observable interface remain separate costs. [Lampson, §§1–2][lampson]

**Coordination avoidance versus preservation of obligations.** The formal
coordination result is conditional on invariants, operations and merge behavior;
it does not license deleting an inconvenient condition. A counter that merges
updates still needs a separate argument for a bound on its value. This remains
true when agents write the implementation, though they may make alternative
representations cheaper to explore. Verification mechanisms are a handoff.
See [Bailis et al.][bailis] and the [author exposition][bailis-blog].

**Isolation versus too many adapters.** Cockburn organizes ports by purpose and
does not derive a universally correct port count. Isolating an application from
devices can help, but mechanically placing an adapter around each call is not
the same design. The human cost of writing adapters may fall sharply with AI;
checking that simulated and real interactions agree remains a distinct question. [Cockburn][cockburn]

Across the cases, four failure mechanisms deserve explicit counterexamples in
the later catalogue: a wrapper that exposes the same shared representation;
a split that exports an invariant to callers; a service boundary that adds
operational coordination without independence; and isolated generation whose
composition omits required behavior. Each has a concrete source above. These
are reasons to change the design, potentially by regrouping, rather than
reasons to stop pursuing decomposition.

Chattiness is another possible consequence to check, rather than a synonym for
module count. As a deduction from M8–M13, replacing one complete operation with
many small interactions can transfer sequencing and intermediate-state handling
to the caller; across a network it also changes communication costs. Cheap
agent-written orchestration can reduce authoring effort without reducing those
interactions. A coarse operation, batching, moving computation to its data, or
regrouping are candidate responses, depending on which obligation actually
causes the exchanges. This paragraph proposes alternatives, not a measured
outcome from the field reports.

## Assessment of the existing skill corpus

The local [codebase-design skill][local-skill] already distinguishes interface
depth from internal entanglement, includes ordering/lifetime/failure obligations
in an interface, and treats shared knowledge as a reason to group code. Its
[examples][local-examples] include separating report calculation from effects
and replacing a caller's check-then-act sequence with an owner operation. Those
are useful candidate moves, not independent empirical evidence. The
[provenance file][local-provenance] distinguishes the borrowed principles from
the local synthesis.

The gap for this grove is not another statement that boundaries should be good.
It is a sourced choice among transformations, including changing representation,
regrouping and replacement, followed by an account of the resulting composition.
The current skill's human-era motivations should be re-evaluated under cheap
agent implementation and testing rather than either copied or discarded.
No verdict on the full `simplify-project` or `model-led-development` guidance is
claimed here; their detailed subjects belong to other surveys.

## Walk-away check: what survives the tool or method?

These are reasoned assessments of the described artifacts, **not uninstall or
reproduction experiments**. “Legible” is weaker than “can run without its
dependencies”. A proposal earns no portability claim merely by using text.

| System or approach examined | What remains inspectable | What would still be needed |
| --- | --- | --- |
| KWIC, Hughes's numerical examples, King's parsing examples | Operations, values and algorithms in the publications | Language semantics and a concrete implementation; the examples are not deployed products. |
| ProjectOvation aggregate examples | Domain objects, invariants and proposed messages | Persistence and delivery behavior for a runnable system. |
| Cockburn's example; Bernhardt's client | Application logic and purpose of external interactions | Real adapters and their environment; the latter assessment is limited to the synopsis. |
| Shopify and Uber | Published boundary/dependency rationale | Private implementation and operational knowledge are not supplied by the reports. |
| Istio | Published contracts and consolidation rationale | The actual runtime and deployment dependencies; this survey did not rebuild it. |
| Conduit concepts and synchronizations | Concept definitions and connection rules as described in the paper | The synchronization engine's semantics; rules alone do not remove that dependency. |
| FunCoder and CodePlan | Generated source can be retained independently of its generator | Reproducing the generation result requires models, prompts and orchestration; validation must survive separately. |
| Repo0 | Requirements, component relationships and generated code are explicit artifacts | Scoring/evolution procedures and model-dependent evaluation are not replaced by a diagram. |
| JustHTML port, Bun rewrite, C compiler experiment | Ordinary implementation source and the reported testing artifacts | Their languages, build dependencies and the validation environment; abandoning the coding agent does not eliminate those. |

For other papers in the corpus, the surviving artifact is primarily an argument
or example. No proprietary tool adoption is a premise of the representation,
information-hiding or interface-depth moves. Their application still requires
recording the resulting contracts in an inspectable form.

## Search silences, access limits and downstream use

- The search found concrete reversals at Shopify, Uber and Istio, but this is
  not a representative census of unsuccessful decompositions. Team/process
  narratives dominate; long-term invariant-level measurements are sparse in the
  inspected sources. Field claims have not been independently reproduced.
- The original [Segment “Goodbye, Microservices” page][segment] was located via
  primary-site search excerpts, but full-page retrieval timed out twice. It is
  not used here to establish the technical remedy. Searches for the much-cited
  Prime Video cost-reduction account did not recover an inspectable primary
  original; the headline is deliberately not evidence in this survey.
- Full books were not inspected. The Parnas HTML transcription has its host's
  accuracy caveat; Hughes was read in the authorized Kent-hosted reprint.
  Codd, CodePlan and Lost in the Middle were inspected at abstract level;
  Bernhardt at the author's synopsis. These limits constrain the claims above.
- A 2026 [architectural-documentation/implementation-plan study][architecture-docs]
  was found in its authors' institutional record, but the full proceedings page
  was inaccessible. It is a lead for evaluation research, not a main finding.
- No retrieved study in this bounded corpus establishes the optimum component
  granularity for humans and agents on equivalent tasks. The August 2026 Repo0
  study does provide direct architectural evidence; absence of a universal
  comparison must not be misreported as absence of architectural experiments.
- English-language sources, publicly accessible reports and the chosen search
  vocabulary bias coverage. AI experiments mostly concern code tasks and current
  scaffolds, not years of operating the generated designs. Failures omitted by
  their authors remain unknown.

For **method design**, carry M1–M18 as alternatives with a named obligation that
each changes. For the **catalogue**, retain source strength, counterexample and
human/AI premise alongside each move; these rows are content seeds, not a decided
schema. For **evaluation design**, probe whether interface information and
dependency closure explain outcomes better than component count, and compare
replacement with incremental modification under explicit cost assumptions.

Cross-theme handoffs are deliberately narrow: `design-iteration` should inspect
Repo0's revision process; `compositional-reasoning` should inspect the
coordination result and synchronization semantics; `existing-system-recomposition`
should pursue the rewrite reports and their transitions; `design-representations`
should assess whether the dependency views communicate obligations; and
`strategy-catalogues` should organize, rather than inherit, these local row
identifiers. No migration procedure, formal proof method or stopping algorithm
is established by this survey.

## Primary-source register

The links below identify the inspected sources and editions/sections where
material. Dates identify the report, not an assertion that its outcomes still
describe the latest implementation.

- [D. L. Parnas, *On the Criteria To Be Used in Decomposing Systems into Modules*
  (1972), KWIC example and comparison][parnas].
- [John Hughes, *Why Functional Programming Matters*, 1990 reprint, §4.1][hughes].
- [Alexis King, *Parse, don't validate* (2019)][king].
- [Ben Moseley and Peter Marks, *Out of the Tar Pit* (2006), derived state and
  functional relational proposal][tarpit].
- [E. F. Codd, *A Relational Model of Data for Large Shared Data Banks* (1970),
  IBM abstract][codd].
- [John Ousterhout, CS190 *Modular Design* lecture (2016)][ousterhout].
- [Butler Lampson, *Hints for Computer System Design* (1983), §§1–2][lampson].
- [Alistair Cockburn, *Hexagonal Architecture* (2005)][cockburn].
- [Gary Bernhardt, *Functional Core, Imperative Shell* (2012), synopsis][bernhardt].
- [Vaughn Vernon, *Effective Aggregate Design*, Part I][vernon1],
  [Part II][vernon2], [Part III][vernon3] (2011).
- [Shopify Engineering, *Under Deconstruction: The State of Shopify's Monolith*
  (2020)][shopify]; [Adam Gluck, Uber, *Introducing Domain-Oriented Microservice
  Architecture* (2020)][uber]; [Craig Box, *Introducing istiod* (2020)][istio].
- [Peter Bailis et al., *Coordination Avoidance in Database Systems*][bailis]
  and [Bailis's explanation of when consistency requires coordination][bailis-blog].
- [Chen et al., *Divide-and-Conquer Meets Consensus: Unleashing the Power of
  Functions in Code Generation* (2024), v1, especially Table 3][funcoder].
- [Kang, Seo and Kim, *Revisiting the Impact of Pursuing Modularity for Code
  Generation* (2024), v1][modularity].
- [Bairi et al., *CodePlan: Repository-level Coding using LLMs and Planning*
  (2023), abstract][codeplan].
- [Meng and Jackson, *What You See Is What It Does: A Structural Pattern for
  Legible Software* (2025), v1, §§2–3 and 6–7][concepts].
- [Chen et al., *Repo0: Design-Driven Zero-to-All Code Generation* (2026), v1,
  architecture evolution and main-text evaluation/ablations][repo0].
- [Liu et al., *Lost in the Middle: How Language Models Use Long Contexts*,
  abstract][lost-middle].
- [Simon Willison, *I ported JustHTML from Python to JavaScript…*
  (15 December 2025)][justhtml]; [Nicholas Carlini, *Building a C compiler with
  a team of parallel Claudes* (5 February 2026)][compiler]; [Jarred Sumner,
  *Rewriting Bun in Rust* (8 July 2026)][bun].

[parnas]: https://www.cs.lafayette.edu/~gexia/cs301/resources/parnas.html
[hughes]: https://www.cs.kent.ac.uk/people/staff/dat/miranda/whyfp90.pdf
[king]: https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/
[tarpit]: https://curtclifton.net/papers/MoseleyMarks06a.pdf
[codd]: https://research.ibm.com/publications/a-relational-model-of-data-for-large-shared-data-banks
[ousterhout]: https://web.stanford.edu/~ouster/cgi-bin/cs190-spring16/lecture.php?topic=modularDesign
[lampson]: https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/acrobat-17.pdf
[cockburn]: https://alistair.cockburn.us/hexagonal-architecture
[bernhardt]: https://www.destroyallsoftware.com/screencasts/catalog/functional-core-imperative-shell
[vernon1]: https://www.dddcommunity.org/wp-content/uploads/files/pdf_articles/Vernon_2011_1.pdf
[vernon2]: https://www.dddcommunity.org/wp-content/uploads/files/pdf_articles/Vernon_2011_2.pdf
[vernon3]: https://www.dddcommunity.org/wp-content/uploads/files/pdf_articles/Vernon_2011_3.pdf
[shopify]: https://shopify.engineering/shopify-monolith
[uber]: https://www.uber.com/au/en/blog/microservice-architecture/
[istio]: https://istio.io/latest/blog/2020/istiod/
[bailis]: https://www.vldb.org/pvldb/vol8/p185-bailis.pdf
[bailis-blog]: https://www.bailis.org/blog/when-does-consistency-require-coordination/
[funcoder]: https://arxiv.org/html/2405.20092v1
[modularity]: https://arxiv.org/html/2407.11406v1
[codeplan]: https://arxiv.org/abs/2309.12499
[concepts]: https://arxiv.org/html/2508.14511v1
[repo0]: https://arxiv.org/html/2608.19854v1
[lost-middle]: https://arxiv.org/abs/2307.03172
[justhtml]: https://simonwillison.net/2025/Dec/15/porting-justhtml/
[compiler]: https://www.anthropic.com/engineering/building-c-compiler
[bun]: https://bun.com/blog/bun-in-rust
[segment]: https://www.twilio.com/en-us/blog/developers/best-practices/goodbye-microservices
[architecture-docs]: https://researchdiscovery.drexel.edu/esploro/outputs/conferenceProceeding/Improving-LLM-assisted-code-generation-through-the/991022193998204721
[local-skill]: ../../plugins/linkuistics/skills/codebase-design/SKILL.md
[local-examples]: ../../plugins/linkuistics/skills/codebase-design/references/design-examples.md
[local-provenance]: ../../plugins/linkuistics/PROVENANCE.md
