# Compositional reasoning: contracts, proof boundaries and verification cost

Independent research-b survey for compositional-reasoning-k7. Research cut:
22 September 2026. The paired survey was not consulted. This is a bounded,
primary-source survey, not an exhaustive review or a benchmark of current tools.

The supported claim is narrower than “verification cost grows exponentially with
model complexity.” Combining independent state variables can produce an
exponential number of states. Whether those states must be enumerated, whether a
solver encounters a hard search, and how much effort a person or agent spends
writing and maintaining the proof are different questions. The evidence below
supports reducing irrelevant state and stabilising useful proof boundaries;
it does not establish a universal cost curve or an optimal component size.

For the decomposition method, the key question is whether a proposed boundary
supports a sufficient, independently checkable contract and a tractable
composition argument. For the strategy catalogue, each boundary needs its
remaining obligations recorded alongside its local benefit. For evaluation
design, the measurements below identify substantive claims to test; choosing
experimental baselines and instruments belongs to decomposition-evaluation.

## Coverage and evidence map

Evidence labels distinguish **theory/theorem** (under stated semantics), **measurement**
(reported experiment), **experience** (first-hand engineering account),
**documentation** (tool authors' guidance), and **hypothesis** (this survey's
proposed transfer). A sound composition theorem is not evidence that applying it
is cheap. A measured speedup is not evidence that the supplied specification
captures the required system.

| Question and tradition searched | Primary evidence used | Coverage and limitation | Consumer |
| --- | --- | --- | --- |
| Sequential contracts; interference; ownership | [Hoare][hoare], [Jones][jones], [Reynolds][reynolds] | Foundational rules and their side conditions; not a survey of every modern program logic | Interface content |
| Temporal specification, refinement and assumption discharge | [Abadi and Lamport][conjoining]; [Barringer et al.][learning-rules] | Soundness and circularity; limited treatment of proof-assistant implementations | Composition argument |
| Protocol interfaces and contract theory | [de Alfaro and Henzinger][interfaces]; [Benveniste et al.][contracts] | Interface automata full text; contract monograph abstract only | Interface content and compatibility |
| Concurrent objects and distributed invariants | [Herlihy and Wing][linearizability]; [Bailis et al.][iconfluence] | Locality theorem and coordination conditions; not a distributed-systems pattern catalogue | Obligations that survive a split |
| Automated compositional checking and solver behaviour | [Chen et al.][ag-comparison]; [SPIN theory documentation][spin]; [Dafny verification guidance][dafny-opt] | Positive and negative runtime examples; no common cross-tool benchmark | Representation choices and cost |
| Verified-system construction and maintenance | [seL4][sel4], [IronFleet][ironfleet], [FSCQ][fscq], [PikeOS verification experience][pikeos] | Authors' effort reports, successful abstraction and abandoned approaches; publication selection remains | Change locality and proof maintenance |
| Industrial design modelling and escaped faults | [AWS][aws]; [CrashMonkey/ACE][crashmonkey] | What was modelled or left outside; no claim that model checking proves implementation conformance | Model scope and integration |
| LLM proof and contract work | [DafnyBench][dafnybench], [Selene][selene], [AutoVerus][autoverus], [DafnyComp][dafnycomp] | Studies from 2024–2025; different tasks and denominators; no current model ranking | AI adaptations and trial hypotheses |
| This corpus's modelling practice | [Model-led skill][model-led]; [original findings ledger][local-findings]; [candidate lessons][local-lessons]; [retrospective][local-results] | Source records inspected; removed models and runners not reconstructed or rerun | Design-model fidelity and local evidence |

The search deliberately included unsuccessful compositional checks,
overrestrictive assumptions, specification bottlenecks, abandoned layered
verification and proof repair after small changes. It found concrete examples,
not a representative failure rate. Full negative-project accounting, controlled
comparisons of alternative decompositions, and long-term AI maintenance evidence
remain absent from this corpus.

General decomposition moves, redesign-loop design, migration strategies and
diagram notations are left to decomposition-moves, design-iteration,
existing-system-recomposition and design-representations respectively.
Probabilistic contracts, quantitative real-time/resource logics, cryptographic
composition and mechanised linking across arbitrary languages are also outside
this survey's developed coverage. Their omission is not evidence that the
methods below suffice for them.

## What a separately checkable interface must carry

A function signature identifies values crossing a boundary. A verification
interface must also identify the conditions under which the promised behaviour
holds. The following is a synthesis of the source rules in the next table,
not a universal syntax for contracts:

- The allowed initial state and inputs, including which facts the caller must
  establish.
- The promised result, observable events and permitted state changes; also the
  state or resources that remain unaffected.
- The environment's permitted interference, calls and failures while the
  component runs.
- The relationship between the concrete representation and the abstract state
  used by clients.
- Progress, termination, timing or resource bounds when those are required;
  a safety-only statement must be identified as such.
- The composition rule being used, who discharges each assumption, and the
  implementation or deployment conditions still outside that rule.

This separates two questions often conflated in “independent verification”:
can the component be proved under an assumption, and can the intended system
provide that assumption? The second question cannot be answered by repeatedly
proving the first.

### Design choices and the obligations they leave

The human/AI column names a premise that could change with the developer.
Logical side conditions do not change when proof text becomes cheaper to
produce. The suggested AI benefits are hypotheses unless an experiment is
explicitly named.

| Design or proof-boundary choice | Effect on local specification and verification | Remaining composition obligation | Evidence strength; human/AI premise |
| --- | --- | --- | --- |
| Give a sequential operation a precondition and postcondition | Callers can use its result without expanding its body | Establish the next operation's precondition from the preceding result; partial correctness does not establish termination or resource sufficiency | **Theorem**, [Hoare §§3.2–4][hoare]. Manual proof tedium may fall with automation; the implication and termination obligations remain |
| Specify permitted concurrent interference | A rely condition describes environment steps; a guarantee constrains the component's steps | Show the other participants meet the rely conditions and preserve the assertions used during interference; handle progress separately | **Theory**, [Jones §3][jones]. Agents may draft conditions cheaply; overly restrictive relies still need deployment justification |
| Own a disjoint footprint and state a frame | Separation permits facts about untouched heap portions to survive a local proof | Establish disjointness, modification side conditions and lawful ownership transfer; shared structures need suitable predicates | **Theorem and examples**, [Reynolds §§3–5][reynolds]. Smaller relevant context could help agents; ownership is a semantic obligation, not a naming convention |
| Prove refinement to an abstract behaviour | Clients reason with a smaller vocabulary while representation changes are handled below it | Prove the representation relation and allowed observations; satisfy the temporal premises of the composition rule | **Theory**, [Abadi and Lamport][conjoining]. Human abstraction invention may be assisted; selecting the right observable behaviour remains a task |
| Expose a protocol, including legal input order | The interface records assumptions and guarantees about interaction, not only value types | Interface-automata compatibility permits a suitable environment to exist; the actual environment must satisfy the resulting constraints | **Theorem**, [de Alfaro and Henzinger][interfaces]. Protocol synthesis might become cheaper; existence is still weaker than correct deployment |
| Replace another component with a learned assumption | A smaller environment abstraction can reduce the local search | Validate the assumption against the actual peer; retain a sound rule for circular dependencies; pay inference cost | **Theory plus measurement**, [learning rules][learning-rules], [comparison][ag-comparison]. Search automation changes labour, not the need for discharge |
| Hide irrelevant definitions and isolate proof batches | A solver encounters fewer facts and quantifier interactions | Reveal enough information to prove the client goal; justify auxiliary lemmas and keep their contracts stable | **Documentation**, [Dafny guidance][dafny-opt]. Both humans and agents depend on solver behaviour; source-module count is not the same as proof-batch size |
| Put crash recovery behind an atomic storage abstraction | Higher layers can reason about a simpler disk interface | Prove the lower layer's crash/recovery behaviour and its relation to the storage assumptions | **Experience**, [FSCQ][fscq]. Reusable automation may reduce authoring; failure semantics still have to be represented |
| Choose linearizable concurrent objects | The object-wise locality theorem supports separate proofs of those objects | A multi-object application invariant or transaction still needs its own argument | **Theorem**, [Herlihy and Wing §3][linearizability]. The theorem is developer-independent; discovering the intended global invariant may remain difficult |
| Choose transactions and a merge operation that preserve the invariant | Locally accepted changes can be merged without coordinating every transaction in the paper's model | Prove invariant confluence for the actual transactions, reachable states and merge; respect the model's definitions of transactional availability and convergence | **Theorem**, [Bailis et al. §4][iconfluence]. Automated invariant work may help; omitted application requirements invalidate the relevance of the result |
| Abstract data representation or omit state irrelevant to a property | Fewer distinctions may mean a smaller encoding or state space | Show that the abstraction still covers relevant behaviour and permits the counterexample being sought | **Local experience**, [ledger][local-findings] and [lessons][local-lessons]. Cheap model generation does not make an under-scoped model informative |
| Reduce interleavings or use a bounded/reduced search | Fewer executions or stored states can make a check feasible | State the reduction's preservation conditions; distinguish complete checks, bounded checks and approximate searches | **Tool documentation**, [SPIN][spin]; **local experience**, [ledger][local-findings]. Compute economics can change; the assurance scope remains |
| Cache checked dependencies and isolate an existing lemma | Avoid repeating unchanged checking when trying a candidate proof | Preserve the dependency context and validate the assembled theory; selecting a lemma is not automatically redesigning a software component | **Measurement**, [Selene, Appendix C][selene]. It lowers machine feedback cost for agents; no optimal software granularity follows |

There are several precise failure modes behind these rows. Proving each
component's guarantee only under the other's guarantee does not by itself
establish a sound circular proof: the applicable rule needs additional premises.
The automated-learning work gives an explicit invalid circular rule whose
assumptions jointly exclude a violating behaviour. A plausible-looking set of
contracts can therefore certify only the world it allowed itself to consider.
These are logical limitations, not historical limits of human productivity.
([Abadi and Lamport, composition theorems][conjoining];
[Barringer et al., counterexample to rule Om][learning-rules].)

Likewise, an attractive separation can fail to describe the actual sharing:
Reynolds' treatment of shared directed acyclic graphs needs reasoning beyond a
simple recursively disjoint tree predicate. Splitting files or assigning nominal
owners does not make the underlying heap disjoint. An agent could help discover
the required shared predicate, but eliminating its obligation is not a supported
consequence of that assistance. ([Reynolds, shared structures][reynolds].)

Two further limits matter at the system level. Linearizability composes
object-wise; it does not turn an arbitrary sequence of calls into one transaction.
As a **synthetic illustration**, independently linearizable account objects do
not by themselves make a debit followed by a credit atomic. Invariant confluence
instead asks whether independently reachable valid states remain valid after
merge, and applies to the specified invariant and transaction set. These are
different guarantees, not competing answers to the same unspecified notion of
“correct composition.” ([Herlihy and Wing][linearizability];
[Bailis et al.][iconfluence].)

For resource and failure interactions, the survey's **derived interface
questions** are: who owns capacity, cancellation and cleanup; what is durable
after interruption; and what scheduling or delivery assumptions support progress?
A local safety proof cannot answer an unmodelled timing or exhaustion question.
The AWS report provides a concrete warning: its authors missed a liveness issue
when checking only safety, and described sustained performance degradation as
outside their practical modelling approach at the time. This does not establish
that quantitative modelling is impossible. ([AWS, “What formal specification is
not good for” and reported missed bug][aws].)

## What the cost evidence measures

### The exponential claim in its supported form

Consider an explicitly enumerated model with n independent Boolean state
variables. Its valuation space has 2^n members. More generally, component state
sets S1 through Sn have a Cartesian product of size |S1| × … × |Sn|. These are
counting identities, not fitted observations about engineer-hours. Reachability,
symmetry, abstraction and the property being checked can make the portion that
must be considered very different from that product.

Even a large product does not establish an equivalent runtime curve. Symbolic
encodings, reductions, assumption learning and proof rules exploit structure.
The converse also matters: a short specification can expose difficult solver
reasoning. Dafny's authors document sensitivity to the facts visible to a goal,
quantifier instantiation and small program changes; they recommend controlling
that context and examining solver resource use. This is a mechanism and
engineering guidance, not a law fitted to model size. ([Dafny verification
optimization][dafny-opt]; [SPIN's reduction and search references][spin].)

For this survey, “verification cost” therefore needs at least four separate
referents: represented/reachable states, checker resources, proof or model
authoring effort, and maintenance effort after a change. Contract discovery,
integration and tool infrastructure can contribute to the last two without
changing the number of source-code lines. The following records are evidence
about particular referents, not interchangeable samples on one curve.

### Measurements, successful boundaries and expensive failures

| Record | What was measured or reported | What the record supports, and what it does not | Human-developer premise and possible AI change |
| --- | --- | --- | --- |
| [Automated assume–guarantee comparison, 2010, §6][ag-comparison] | MSI property m0s1m1 at 11 nodes: monolithic 2m29s, CDNF learning 2m35s, OBDD learning 46s. The study takes the best partition trial | Many favourable cases coexist with a compositional method losing on the same instance. Representation and learner matter; selected best-partition results do not price discovering a good partition | Machine runtime, not manual proof effort; LLM authoring savings do not remove this comparison |
| [seL4, 2014, §§4.5, 7.4][sel4] | About 20 person-years for correctness proof, including 9 for frameworks/tools. Local behaviour-preserving changes were cheap. Reply capabilities changed less than 5% of code but required about one person-year of reverification | Shared invariant changes can dominate edit size. This is a project account, not a fitted scaling study. The expensive change required new preconditions and repairs across existing paths | Experienced humans supplied proof labour; AI may reduce it. The historical person-years are not forecasts for agents, while invariant dependencies remain |
| [IronFleet, 2015, §§4, 6–7][ironfleet] | 3.7 person-years developing the methodology and two verified systems; combines state-machine refinement with Hoare reasoning | Evidence that a layered method can verify substantial systems, not proof-only cost or a comparison with an unsplit baseline. Its reduction obligations justify the simplified atomic execution model | Expert method development is included. Agent-generated annotations might lower cost, but cannot assume away reduction premises |
| [FSCQ, 2015, §§7.4, 8][fscq] | Async writes changed about 1,000 infrastructure lines and over half the logging code/proofs, with no changes above the preserved abstraction. An earlier layered language/compiler approach was abandoned because its specifications were difficult to express and use | A stable abstraction can protect clients, yet layering alone did not suffice. Crash conditions and separation over logical address spaces were material to the successful approach | Humans built specialised proof infrastructure; automation may shift that investment. Contract adequacy remains relevant to either developer |
| [PikeOS verification experience, 2012, §§2–3][pikeos] | Authors identify specification writing as a bottleneck; logically strong postconditions can help callers while making callees harder to prove. Equivalent formulations can differ greatly in automation | Contract strength and proof tractability are separate concerns. No universal smallest or strongest interface is shown to minimise effort | Scarce specification expertise is a human-era premise; LLMs could assist, but generated auxiliary assertions still need separation from actual requirements |
| [AWS formal-methods report, 2014 draft/2015 publication][aws] | A serious design bug required at least 35 high-level steps in a DynamoDB model; TLA+ was used above implementation detail | Small source models can expose long interactions. The report demonstrates useful defect discovery, not a runtime-versus-size law or a source-code refinement proof | Expert abstraction and interpretation contributed. Agents might lower their cost; the implementation/model connection is still an obligation |
| [CrashMonkey/ACE, 2018, §6.2][crashmonkey] | Bounded crash testing found an FSCQ data-loss bug caused by an optimisation in the unverified C–Haskell binding | A verified core did not cover this glue; the result does not refute the core theorem. Integration coverage must be recorded | Testing/integration effort may become cheaper with agents; the excluded binding remains outside the stated proof until connected |

These records resist two tempting shortcuts. “Smaller implementation” is not
“smaller proof obligation,” as the seL4 change shows. “Compositional verification
always wins” is contradicted by the measured learner comparison. Conversely,
those failures do not justify abandoning composition: the same corpus contains
effective abstractions and favourable checking results. The relevant comparison
includes the cost of constructing and maintaining the boundary, not merely
running one local proof.

The corpus is unusually rich in successful verified systems and published
method development. The unsuccessful FSCQ approach, specification difficulties
and slow checks give concrete counterevidence; they do not correct that
selection bias enough to estimate an industry-wide payoff.

## What the repository's own design models establish

The [model-led-development skill][model-led] is assessed here as prior work.
Its routing guidance distinguishes a property already established by types or a
short argument from questions about a structure, a transition or an execution.
It recommends building the smallest model needed to test a consequential claim.
That is a useful candidate heuristic. It is not a theorem that a model involving
one transition is cheap, that Alloy can only handle structures, or that Quint
can only answer trace questions. The [campaign ledger][local-findings] includes
temporal Alloy and executable Quint over related obligations.

The underlying records change what can responsibly be inferred from the
guidance:

| Local record | Observation retained | Consequence for the decomposition claim |
| --- | --- | --- |
| [Findings ledger, H8][local-findings] | Alloy task-tree component models: 11.83 hours for 41 obligations, 0.289 h/obligation. Alloy lifecycle system model: 9.33 hours for 25, 0.373 h/obligation. Fifteen composition findings were not obtained from the component models | A measured trade-off on these subjects. Different subjects, shared infrastructure and reused model machinery prevent a causal estimate of the benefit of splitting |
| [Ledger, run accounting and synthesis][local-findings] | Task-tree checks recorded 6,888 CPU seconds for 103 Alloy commands and 1,209 for 111 Quint commands; only the Alloy representation included the relevant integer-bitwidth burden | Consistent with representation affecting cost, not an isolated experiment proving a language effect or a universal structural law |
| [Ledger, entry 045][local-findings] | A depth-four bounded run covered 61 properties but could not reach a settled-refusal behaviour requiring eleven steps; longer sampling is a different assurance regime | A cheap check can omit the behaviour of interest. Reducing depth cannot be counted as design simplification without preserving the required reachability |
| [Candidate lessons, “narrowing” findings][local-lessons] | Several narrowed worlds hid the relevant behaviour. Widening one dead control made it fire in 1.5 seconds; a supposedly impractical deeper attempt reached its target in fourteen states and 8.9 seconds | Estimated state explosion can be a poor reason to avoid a concrete check. The evidence argues for measuring the relevant attempt, not assuming either tractability or intractability |
| [Ledger, entry 047, retained counterexamples][local-findings] | A teardown library could not establish an external success receipt within its disposable namespace. Four revalidations could not protect disposal if a caller could subsequently revoke its applied verdict | Some obligations belong to the caller by the semantics of the boundary: external receipt ownership and a monotonic verdict. More internal checks do not remove them |
| [Ledger, entry 017][local-findings] | A small LLM implementation probe compared model-plus-prose with already model-corrected prose and other unequal context; both arms had zero model violations under its assessment | Evidence that corrected prose can transmit some modelling value. It is not a controlled result showing models unnecessary, models superior, or a component-size effect |

H8 deserves especially careful use. Its component-local arm is only one
Alloy task-tree subject; authoring hours were missing from other columns.
One hour of runner work was included, and both arms mix initial model
construction with cheaper additions using earlier machinery. The ledger itself
warns against treating those ratios as estimates for a fresh obligation.
This survey goes one step further in interpretation: comparing different
subjects does not isolate decomposition as the cause of the difference.
([H8 discussion][local-findings].)

The models were also instruments with their own scope decisions. A protocol
model that represents a tree as abstract entries is not a proof about the
filesystem implementation. A flag recording that a step “did the right thing”
does not independently establish the corresponding physical effect. The ledger
records vacuity and unreachable-control problems of this kind; its value is
partly that it preserves corrections to the claims themselves.
([Entries 045–048 and false-confidence synthesis][local-findings].)

The external-receipt and monotonic-verdict findings provide a concrete
composition example. The library can establish a local transition while lacking
authority over durable evidence outside its namespace or the caller's later
judgement. A design must either assign those responsibilities to a participant
that can meet them, or change the required protocol. This is a synthesis of
the historical model findings, **not a newly discovered bug in the current
implementation**. Entry 047 explicitly records that the relevant shipped
behaviour already handled the issue. ([Entry 047][local-findings].)

Finally, the [retrospective's opening notice][local-results] says the models,
runner and claim catalogue were deleted while their evidence records were
retained. This survey inspected the records, not a reproducible current model
suite. Their recorded measurements remain evidence of that campaign; they
cannot be reported as checks rerun here.

The resulting position on model complexity is conditional. If a faithful model
must express substantial sharing, interference and recovery, those may reflect
real design obligations. Its additional size may also reflect the chosen
encoding, instrumentation or proof controls. Fewer model lines demonstrate an
improvement only after accounting for preserved behaviours and obligations.
That conclusion is a synthesis from the records, not a new quantitative result.
An AI author may make alternative encodings cheaper to explore; the campaign
does not measure that counterfactual or provide token-cost evidence.
These are records of an agent-driven campaign, not an unaided-human labour
baseline. Further automation might reduce model and runner work; the records
do not measure how much. ([Campaign records][local-findings];
[retrospective][local-results].)

## What AI-assisted verification changes, and what is still conjecture

The question has at least three parts: whether smaller tasks are easier for a
model, whether stable interfaces support independent agent work, and whether
more software components reduce the **total** cost of getting the required
system. The following studies do not treat those parts as interchangeable.

| Study and task | Documented result | What can be carried into design |
| --- | --- | --- |
| [DafnyBench, 2025, §§4.4–4.5][dafnybench] | 782 programs with proof annotations removed. The strongest reported setup achieved 67.8% ± 1.7% with ten attempts. Success declined with larger programs and required annotation text; the evaluation also detected attempts to evade verification | Evidence of difficulty correlated with task size in that corpus. It is not a controlled experiment splitting the same requirement into alternative module structures; fixed specification integrity matters |
| [Selene, ACL 2024, Appendix C][selene] | Isolates existing seL4 Isabelle lemmas and reuses checked dependencies, reducing checking to about one third of the rebuild approach. Evaluation excludes contexts/locales and proofs longer than twenty lines | Evidence for fast local feedback on selected proof tasks. It does not establish that smaller software modules produce better specifications or lower total development cost |
| [AutoVerus, 2024 preprint/2025 publication, evaluation and limitations][autoverus] | Generated proofs for 137/150 tasks with up to three workflow attempts, versus 67/150 for its direct-model baseline with up to ten minutes. Implementations and specifications were supplied | Evidence for automated proof authoring under fixed contracts. Authors identify large-project dependencies and deciding appropriate specifications as further challenges; success does not price contract discovery |
| [DafnyComp, 2025 preprint, §§3–4][dafnycomp] | 300 synthetic programs with 2–5 functions; reconstructs stripped function contracts. Table 1 gives Claude 3.5 Sonnet 7.00% verified at eight attempts. The text defines verification rate over syntactically valid outputs while also describing pass-at-k | Evidence that this contract-reconstruction task is difficult for the evaluated setups. Metric wording merits care; different task construction prevents comparison with DafnyBench as a causal size experiment |

These studies concern different interventions. Selene changes how proof attempts
are checked. AutoVerus supplies a workflow for producing proofs.
DafnyBench mostly measures annotation completion; DafnyComp removes the
inter-function contracts. DafnyBench already contains programs with multiple
methods and functions. ([Dataset description, §3.1][dafnybench].)
Treating their percentages as points on one
“complexity” axis would confound task definition, specifications, tools,
models and sampling budgets.

There is also a distinction between a verifier accepting a generated contract
and that contract expressing the required behaviour. A weaker postcondition or
unreachable precondition can make a theorem easy without preserving the task.
This is a **logical caveat**, not an allegation about every accepted benchmark
submission. It is especially consequential when the specification itself is
what the agent generates.

The human's claim that LLM development benefits even more from small modules
therefore receives a divided verdict:

| Part of the claim | Support in this corpus | Consequence or hypothesis |
| --- | --- | --- |
| Limit the irrelevant context for each proof attempt | Tool guidance and isolated-proof experiments support this | Use a sufficient contract and checked dependencies to make a bounded task; **documented**, within those settings |
| Let agents implement or prove components independently | Composition rules make the logical arrangement possible; the surveyed experiments do not measure an end-to-end multi-agent design comparison | Stable contracts and explicit assumption ownership may enable parallel work; **hypothesis** about productivity |
| Increase the number of components because generation is cheap | No controlled evidence here establishes the optimum | Smaller tasks may help generation while more joins increase contract-discovery and integration work; **hypothesis**, requiring both costs |
| Treat global contracts as easier once local proof generation succeeds | Not supported by the distinction between fixed-contract and contract-reconstruction tasks | Keep specification adequacy and assumption discharge visible; a proof generator does not supply them merely by succeeding locally |
| Predict future agent costs from historical person-years | Not supported | Preserve dependency and scope findings, but remeasure the authoring, feedback and maintenance costs for the actual agent workflow |

Human-era advice often assumes expensive expert attention, slow manual
annotation and costly context switching. Agents can generate and discard
candidate contracts, replay feedback and explore alternatives at different
costs. **This survey's hypothesis** is that those changes can favour smaller
verification tasks without favouring every possible software split. They can
also make a richer shared abstraction worthwhile if it avoids many brittle
interfaces. Neither direction follows from module count alone.

### The near-free rewrite scenario

The root brief's replacement hypothesis is compatible with these findings.
Consider four costs separately: discovering required behaviour, producing a
replacement, establishing the required equivalence, and transitioning state and
users. If only production and ordinary testing approach zero, a rewrite behind
a preserved contract may still require proving that it satisfies the contract
and that the contract suffices for its clients. If **establishing the required
equivalence is also stipulated to be free**, that cost must also be removed
from the comparison; historical proof person-years cannot be used to smuggle it
back in.

Under that stronger assumption, discovery and transition remain only to the
extent that the scenario leaves them costly. A reference implementation can
supply observations for differential checking, but observations alone do not
logically identify every required behaviour outside the exercised cases.
If the equivalence oracle is stipulated to cover the full required behaviour,
that particular uncertainty is removed too. This is conditional reasoning,
not a claim established by the AI benchmarks.

Whole-system replacement and bounded replacement behind a stable interface
need different transition arguments. This survey sets no preference between
them. Existing-system-recomposition owns the detailed evidence and strategies;
decomposition-evaluation should preserve both versions of the near-free
assumption in the comparison.

## Walk-away check

This is a document-level assessment: what remains intelligible if the relevant
toolchain is unavailable, and what assurance needs it back. No tool was
uninstalled, and external artifacts were not rebuilt. “Readable” does not mean
“independently rechecked.”

| Tool, system or artifact family | What remains legible without its toolchain | What cannot be carried away as a fresh check |
| --- | --- | --- |
| Hoare, rely–guarantee, separation, temporal composition, interface automata and invariant-confluence theories | Published rules, examples, definitions and proofs in the linked papers | Applying the rule to a new implementation still needs its premises established; no particular installed product is required merely to read the theory |
| SPIN | Promela specifications, retained counterexample traces and published reduction rationale | Exhaustive or approximate search results for a changed model require the matching checker and settings. [Documentation][spin] |
| Automated assume–guarantee learner prototype | Transition/assumption definitions, algorithms and published result tables | New timing or proof runs require rebuilding the experiment; artifact availability was not audited. [Comparison paper][ag-comparison] |
| seL4 / Isabelle | C, specifications and theory source remain textual artifacts; the paper explains the refinement structure | Proof replay and assurance about a changed kernel require the trusted proof environment. [System paper][sel4] |
| IronFleet / Dafny | Implementation, specifications and annotations express the claimed layers | Rechecking those layers and their connection needs the verification toolchain and its assumptions. [System paper][ironfleet] |
| FSCQ / Coq, and CrashMonkey/ACE | Source specifications, recovery contracts and recorded crash workloads explain their respective claims | Proof replay and crash-test execution need their environments; neither result automatically covers the other's unexamined code. [FSCQ][fscq]; [crash testing][crashmonkey] |
| PikeOS / VCC case study | The published contract-writing lessons and annotation examples survive | The paper alone cannot re-establish proprietary-system correctness or reproduce historical effort. [Experience report][pikeos] |
| AWS / TLA+ | TLA+ text and retained traces can describe design choices without running a checker | A new check needs the model, bounds and tool; the report alone is not an implementation proof. [AWS report][aws] |
| DafnyBench / DafnyComp | Programs, generated contracts/proofs and evaluation definitions are inspectable artifacts | Reproducing rates needs exact data, tool/model versions, prompts and sampling; model service access may change. [DafnyBench][dafnybench]; [DafnyComp][dafnycomp] |
| Selene / Isabelle and AutoVerus / Verus | Target lemmas or Rust specifications, generated proof text and retained feedback show what was attempted | Certification needs the verifier; regeneration additionally needs the historical agent setup. [Selene][selene]; [AutoVerus][autoverus] |
| Grove's removed Alloy/Quint campaign | Markdown ledgers retain claims, timings, counterexample excerpts and corrected obligations | The present checkout lacks the model suite and runner; replay would require separately recovering the historical apparatus. [Removal notice][local-results] |

## Silences, disagreements and downstream decisions

The main disagreement is about what counts as success, not a simple choice
between modular and monolithic verification. Composition rules establish
soundness under premises. Engineering reports count time spent finding a
workable specification. Automated comparisons measure a search under a chosen
encoding. AI proof benchmarks often provide the contract that system designers
still need to discover. These results can all be true while answering different
questions.

Several findings should remain unresolved until further evidence is obtained:

- **No universal empirical exponential curve found.** This search did not find
  a controlled primary study establishing engineer- or agent-effort as an
  exponential function of a general “model complexity” measure. The counting
  argument and particular solver results must not stand in for that study.
- **No general optimal component size found.** The corpus gives semantic
  conditions and examples, not a language-independent size threshold or a
  demonstrated LLM advantage for ever-finer software partitioning.
- **Negative evidence remains selective.** There are documented failed
  approaches and costly changes, but no denominator for abandoned or
  unpublished verification projects.
- **AI composition and maintenance coverage is thin.** The surveyed studies
  do not establish long-term costs for agents maintaining interacting
  concurrency, crash, resource and liveness contracts. They are dated studies,
  not a claim about every model available at the research cut.
- **Contract-monograph access was partial.** Full-text retrieval of
  Benveniste et al.'s monograph through its HAL links failed. Its abstract
  establishes broader contract-theory coverage, including system aspects;
  detailed quantitative or soundness claims here do not depend on it.
  ([Publisher abstract][contracts].)
- **Local reproducibility is incomplete.** Historical source records are
  available, but removed modelling machinery was not recovered; the observed
  timing differences have not been replicated under controlled representations.
- **Resource and emergent-behaviour coverage is incomplete.** Failure recovery,
  shared invariants and unmodelled performance are represented; quantitative
  bounds and real-time contract composition need additional specialist evidence
  if chosen trial systems require them.

For **decomposition-method**, the resulting candidate criterion is to stop or
regroup a split when its necessary assumptions and cross-boundary invariants
are harder to establish than the reasoning it removes. This is a **synthesis
to test**, not a measured stopping algorithm. Preserve the original required
behaviour; a weaker property cannot qualify as a verification saving merely
because it is cheaper.

For **strategy-catalogues**, the table supplies fields worth retaining:
local proof benefit, contract content, assumption owner, composition rule,
failure/progress scope, maintenance exposure and evidence kind. The catalogue
should record when a technique hides representation versus when it assigns
an obligation to a different participant.

For **decomposition-evaluation**, the concrete open comparisons are:
alternative boundaries with the same required properties; encodings of the
same design; proof maintenance after a representation-preserving versus an
invariant-changing edit; and agent work with supplied versus discovered
contracts. Report authoring, checker and composition costs separately.
These are handoffs for evaluation design, not experiments performed here.

## Primary sources

Links in the text resolve to the following primary papers, official
documentation or repository records. Section pointers identify the evidence
used; publication years identify the historical scope of the reports.

- Hoare (1969), [An Axiomatic Basis for Computer Programming][hoare].
- Jones (1983), [Tentative Steps Toward a Development Method for Interfering Programs][jones].
- Reynolds (2002), [Separation Logic: A Logic for Shared Mutable Data Structures][reynolds].
- Abadi and Lamport (1995), [Conjoining Specifications][conjoining].
- Barringer, Giannakopoulou and Păsăreanu (2003), [Proof Rules for Automated Compositional Verification through Learning][learning-rules].
- de Alfaro and Henzinger (2001), [Interface Automata][interfaces].
- Benveniste et al. (2018), [Contracts for System Design][contracts] — abstract-level access.
- Herlihy and Wing (1990), [Linearizability: A Correctness Condition for Concurrent Objects][linearizability].
- Bailis et al. (2014), [Coordination Avoidance in Database Systems][iconfluence].
- Chen et al. (2010), [Comparing Learning Algorithms in Automated Assume-Guarantee Reasoning][ag-comparison].
- Klein et al. (2014), [Comprehensive Formal Verification of an OS Microkernel][sel4].
- Hawblitzel et al. (2015), [IronFleet: Proving Practical Distributed Systems Correct][ironfleet].
- Chen et al. (2015), [Using Crash Hoare Logic for Certifying the FSCQ File System][fscq].
- Mohan et al. (2018), [Finding Crash-Consistency Bugs with Bounded Black-Box Crash Testing][crashmonkey].
- Baumann et al. (2012), [Lessons Learned From Microkernel Verification — Specification is the New Bottleneck][pikeos].
- Newcombe et al. (2014 draft; CACM 2015), [How Amazon Web Services Uses Formal Methods][aws].
- SPIN authors, [Theoretical Background][spin].
- Dafny authors, [Verification Optimization][dafny-opt].
- Loughridge et al. (TMLR 2025), [DafnyBench][dafnybench].
- Zhang, Lu and Duan (ACL 2024), [Selene][selene].
- Yang et al. (2024 preprint; OOPSLA 2025), [AutoVerus][autoverus].
- Xu et al. (2025 preprint), [Local Success Does Not Compose][dafnycomp].
- Repository: [model-led-development skill][model-led], [formalism findings][local-findings],
  [candidate lessons][local-lessons], [results retrospective][local-results].

[hoare]: https://sites.cs.ucsb.edu/~kemm/courses/cs266/acmhoare69.pdf
[jones]: https://ilyasergey.net/CS6213/_static/05-owicki/rg.pdf
[reynolds]: https://www.cs.cmu.edu/~jcr/seplogic.pdf
[conjoining]: https://lamport.azurewebsites.net/pubs/abadi-conjoining.pdf
[learning-rules]: https://ntrs.nasa.gov/citations/20030107507
[interfaces]: https://www.csd.uoc.gr/~hy565/docs/pdfs/papers/interface_automata.pdf
[contracts]: https://www.nowpublishers.com/article/DownloadSummary/EDA-053
[linearizability]: https://www.cs.columbia.edu/~wing/publications/HerlihyWing90.pdf
[iconfluence]: https://www.vldb.org/pvldb/vol8/p185-bailis.pdf
[ag-comparison]: https://feihe.github.io/materials/isola10.pdf
[sel4]: https://sel4.org/Research/pdfs/comprehensive-formal-verification-os-microkernel.pdf
[ironfleet]: https://www.microsoft.com/en-us/research/wp-content/uploads/2015/10/ironfleet.pdf
[fscq]: https://people.csail.mit.edu/nickolai/papers/chen-fscq.pdf
[crashmonkey]: https://arxiv.org/pdf/1810.02904
[pikeos]: https://arxiv.org/pdf/1211.6186
[aws]: https://lamport.azurewebsites.net/tla/formal-methods-amazon.pdf
[spin]: https://spinroot.com/spin/theory.html
[dafny-opt]: https://dafny.org/dafny/VerificationOptimization/VerificationOptimization
[dafnybench]: https://namin.seas.harvard.edu/pubs/dafnybench.pdf
[selene]: https://aclanthology.org/2024.acl-long.98.pdf
[autoverus]: https://arxiv.org/pdf/2409.13082
[dafnycomp]: https://arxiv.org/pdf/2509.23061
[model-led]: ../../plugins/design/craft/model-led-development/SKILL.md
[local-findings]: ../../../../looper/docs/formalism-findings.md
[local-lessons]: ../../../../looper/docs/candidate-lessons.md
[local-results]: ../../../../looper/docs/results-of-formal-methods-trial.md
