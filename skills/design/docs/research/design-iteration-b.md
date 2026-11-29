# Decomposition as a design iteration objective — survey B

Research date: 2026-09-23. Independent survey for the decomposition method and
its evaluation design. The paired survey and its producer's notes were not read.
This is a bounded literature and experience survey, not a systematic review.

The useful unit of progress is a demonstrated reduction in the knowledge,
state or coordination that must be considered together, with the requested
system still accounted for. Merely producing another arrangement is not progress.
That is this survey's **synthesis**, to be tested; the sources below supply
different parts of it, not an established unified method.

Three judgments need separate evidence: whether a candidate still delivers the
required behaviour, whether its decomposition improved, and whether further
search is worthwhile. A passing test suite, a lower graph score and an iteration
budget answer different questions.

## Coverage and evidence map

Labels used below: **method** means an author's prescription; **experience**
means a first-hand report of use; **experiment** means an empirical investigation;
**model** means a result conditional on a mathematical abstraction. **Synthesis**
and **hypothesis** identify this survey's contribution. These labels do not rank
all experiments above all experience: applicability and measurement matter.

| Question | Traditions and primary sources examined | Coverage and limit |
|---|---|---|
| Find and prioritise entanglement | Evolutionary code analysis [T], design-process dynamics [W], architecture evaluation [A], Shopify retrospectives [S], [P] | Change history, recurring rework, scenarios and dependency mistakes; no universal ranking formula. |
| Generate and compare alternatives | Spiral development [B], NASA decision analysis [N], set-based design [L], QOC studies [Q], search-based refactoring [H] | Risk-led experiments, elimination, explicit rationale and nondominated choices. |
| Judge the recomposed design | [A], [H], [S], [P], [G] and existing corpus [C] | Whole-system consequences and moved complexity; no general scalar measure of decomposability. |
| Progress and stopping | [B], [N], [W], refactoring practice [F], [D], measured agent loops [R], [I], [E], [M] | Risk, value of information, locality, stability and budgets; empirical thresholds are context-specific. |
| New and existing systems | [B], [N], [T], [F], [G] | How evidence and constraints differ. Migration details belong to [existing-system-recomposition](existing-system-recomposition-a.md), not this survey. |
| AI-assisted iteration | Readability trajectories [R], refactoring repair [I], repair budgets [E], DSM optimisation [M] | Direct iteration evidence, including oscillation and failed repairs; mainly bounded tasks and recent preprints. |
| Current guidance | Repository `grove-design` and `codebase-design` [C]; ADD authors' overview [ADD] | Assessed as prior work, not binding conclusions. ADD slide retrieval failed; only its accessible overview is used. |

Search routes included `design iteration oscillation Smith Eppinger`,
`Attribute-Driven Design 3.0`, `ATAM experience`, `Questions Options Criteria
empirical`, `set-based concurrent engineering`, `Pareto search refactoring`,
`hotspots prioritize refactoring`, `Shopify componentization retrospective`,
`Segment goodbye microservices`, and `LLM iterative refactoring stopping`.
Primary repositories, author sites, institutional reports and engineering teams'
own accounts supplied the retained evidence. Search-engine crawl dates were not
treated as publication dates.

Detailed transformation catalogues, notation surveys, proof-composition theory
and migration recipes are deliberately left to the other research subjects.
Hardware process research is included for its iteration mechanisms, with its
transfer limits stated. Agent feature-development benchmarks such as
SlopCodeBench were discovered but not appraised here; they are not evidence for
this survey's conclusions. No commercial dashboard or unpublished production
dataset was available to inspect.

## Finding the next entanglement

**Start with an observable consequence.** Tornhill's ASP.NET MVC investigation
uses change activity and complexity to narrow from architecture to a test
package, a file, then an overloaded setup method. Inspection finds control
coupling and mocks tied to implementation details. This is an author/tool-vendor
worked diagnosis, not a controlled demonstration of the proposed refactoring's
payoff. It supports using history to decide where to inspect, followed by source
reasoning. Human maintenance effort is the economic premise; agent edit counts
need not have the same meaning. [T]

**Look for rework circuits.** Smith and Eppinger model residual work as
`u(t+1) = A u(t)`. Slowly decaying modes identify interacting tasks that sustain
iteration. Their assumptions include parallel work, linear rework and fixed
coefficients; convergence follows when the spectral radius is below one.
They explicitly put specification changes and problem restructuring outside
that model. This is useful evidence about coupled *design work*, not a formula
for software verification cost or a law governing agents. [W] (§§3.1–3.3)

**Probe a scenario through the architecture.** The Wargame 2000 ATAM case
prioritised stakeholder scenarios and examined the mechanisms satisfying them.
It exposed performance/reliability trade-offs and a neglected parameter-file
management problem. Time prevented analysis of every scenario; follow-up work
continued afterward. It demonstrates discovery and reprioritisation, not a
completed redesign with measured modularity gains. [A] (§§4.5–4.11)

**Proposed prioritisation, not a sourced formula:** describe each candidate
entanglement as “changing or checking X requires knowing/coordinating Y because
of Z,” with one concrete trace or proposed scenario. Rank by consequence for
required behaviour, expected recurrence, breadth of knowledge required, and
uncertainty that blocks other decisions. Record effort separately. A dangerous
but rarely edited invariant can outrank a busy file; a high fan-out utility may
have a deliberately stable contract. Neither history nor graph degree should
make that decision alone.

For an initial brief there is no authentic change history. Use representative
operations, failures and plausible changes as **probes**, recording that their
importance is assumed. For existing code, trace shared state, hidden I/O,
ordering and failure recovery in addition to static references. A useful next
question may be “what representation makes these decisions independent?” rather
than “which package should own the current code?” This extension from diagnosis
to redesign is synthesis; the transformation catalogue is a separate input.

## Generating alternatives and choosing a change

**Risk-led exploration.** Boehm's spiral account makes objectives, constraints,
alternatives and risk resolution recurring work, with effort proportional to
risk rather than identical activity in every cycle. Its digital-library example
abandons an elaborated Windows-oriented product after the other user platforms
prove unsupported. Missing stakeholders made the initial commitment premature.
Its stopping argument balances residual risk against additional investigation
cost; it does not prescribe a fixed number of iterations. [B] (§§2.2–2.3)

**Eliminate with evidence before selecting a favourite.** Sobek's set-based
prescription keeps alternatives, studies them at suitable fidelity, and rejects
those shown infeasible or inferior. It also permits learning to inform
requirements. The manufacturing premise is expensive late rework; it should not
be imported as an invariant software cost curve. For this workstream,
requirements changes remain explicit choices, not a way to make an awkward
obligation disappear. [L]

**Use a decision question with discriminating criteria.** NASA distinguishes
mandatory criteria from preferences, records rejected options, and asks whether
uncertainty could change the ranking. Its guidance allows closely ranked
alternatives to remain in the recommendation and requires operational meanings
for scales and weights. This is institutional guidance, not evidence that a
weighted score measures decomposability. [N] (§§6.8.1.2.1–6.8.1.2.6)

**Keep rationale proportional.** The QOC authors' empirical account reports
benefit when elaborating poorly understood spaces, but distraction for already
constrained ones. Thus a question/options/criteria record is a candidate aid to
exploration, not mandatory ceremony for every edit. The observed burden concerns
human cognition and meetings; whether cheaper agent-produced rationale remains
useful, faithful and reviewable is untested here. [Q]

**Compare multiple objectives without concealing the trade-off.** Harman and
Tratt experiment with refactoring sequences and Pareto fronts on three Java
systems. A candidate can improve one metric while worsening another; retaining
nondominated alternatives exposes that choice. Their objectives and available
transformations delimit what the search can find. A front over sampled designs
is not proof of global optimality or behavioural equivalence. [H] (§§1, 6–8)

**Synthesis for the method designer:** for a consequential entanglement, compare
the current design with materially different moves. Examples of distinct
questions are changing ownership, changing representation, removing a protocol,
or combining responsibilities that share an invariant. Two differently named
partitions are not necessarily alternatives. For each option, sketch one normal
and one failing composition, list new caller obligations, and identify the
cheapest observation likely to change the preference. Do not demand an arbitrary
option count once alternatives cease to differ materially.

Keep two kinds of uncertainty separate: uncertainty about what the user needs,
and uncertainty about whether a design can deliver it. Investigate the latter
with evidence or another design; an infeasibility finding can motivate a proposed
requirement change, but does not authorise it. Record an option's rejection reason so an agent can distinguish
new information from merely revisiting a previously losing arrangement.

## Judging an iteration: what real redesigns expose

These are longitudinal accounts by the teams involved, with the attendant
selection and attribution limits. They provide stronger evidence of failure
mechanisms than of comparative causal effect sizes.

| System and experience | What happened; implication and boundary |
|---|---|
| Shopify componentisation [S] | Public interfaces initially left dense, cyclic component dependencies and sometimes merely added indirection. The team also reports that enforced interface patterns could distort problems to fit the proposed solution. Its revised approach paired encapsulation with dependency design and local developer needs. This supports checking composition after a local cleanup. Human organisational change was central to this effort; an agent-only project may have different adoption costs. |
| Shopify Packwerk [P] | Privacy checks diverted attention from the dependency graph and were removed in version 3.0. A “billing settings” model was placed by its name despite being needed on general request paths. The retrospective says the tool cannot choose good boundaries; it also considered, but did not enact, removing Packwerk entirely. This is a documented abandoned mechanism and revised strategy, not evidence that all boundary enforcement failed. |
| Segment destination pipeline [G] | Separate services and queues relieved head-of-line blocking, but growing service/repository overhead and dependency-version divergence prompted consolidation. Centrifuge changed the queue architecture; recorded HTTP interactions helped stabilise tests. The result was not just undoing a split. Read the case as a changed composition mechanism that retained an isolation need, not a general endorsement of monoliths. Team operations and flaky external tests shaped its economics. |

**A proposed acceptance record:** evaluate the same obligation before and after
the change, at both the component and system levels. This is synthesis from the
trade studies and experience above, not a validated measurement instrument.

| Dimension | Evidence to retain | What would defeat the claimed improvement |
|---|---|---|
| Required behaviour | Normal, boundary and failure scenarios; compatibility constraints; evidence scope | A guarantee was weakened, omitted or silently treated as unnecessary. |
| Knowledge locality | Decisions hidden by each interface; actual caller knowledge; impact of a representative change | The same knowledge is repeated in callers, configuration or orchestration. |
| State and coordination | Owners, permitted transitions, ordering, retries, consistency and lifetime obligations | Local simplicity requires a larger or less explicit global protocol. |
| Composition cost | A complete execution/failure path, integration setup and relevant runtime/resource cost | The appealing component works only under unstated cross-component assumptions. |
| Verification and explanation | Properties checked, assumptions left open, model boundary, explanation to a fresh reader | A smaller model or shorter explanation simply omits a difficult obligation. |
| Transition, where applicable | Behaviour of intermediate states, compatibility and rollback/forward conditions | Only the final picture is coherent. |

These are accounting categories, not an instruction to sum incomparable values.
The evaluation design should establish which ones matter and how evidence is
collected before comparing trials. A design may accept a local increase in
complexity in exchange for a simpler public contract; that trade-off should stay
visible rather than being averaged away.

A **hypothesis worth testing** is that every accepted iteration should name at
least one removed coupling and the obligations introduced in exchange. It is
stronger than claiming a nicer diagram, but it could still encourage trivial
coupling removal unless the consequence is tied to a required scenario. Module,
service, file and method counts can describe an outcome; they do not constitute
the outcome's value. The Shopify and Segment cases supply concrete cautions
against interpreting more boundaries as improvement. [S], [P], [G]

## Progress and stopping

Fowler's opportunistic refactoring guidance couples improvements to ongoing
work, keeps tests green and explicitly warns about following one cleanup into
another indefinitely. It leaves the stopping judgment to the practitioner.
His design-stamina essay calls its payoff curve a hypothesis and its crossover
time a judgment. Neither provides a measured universal economic stopping point.
Both rely on the cost of human development and future change. [F], [D]

For decomposition-led design, the following are **candidate stop decisions**.
The sources motivate them; the precise policy is synthesis for trials.

| Decision | Observable evidence and source basis | Conditions and failure mode |
|---|---|---|
| Continue a productive line | A relevant entanglement shrank; required scenarios remain credible; the next move addresses a named remaining problem. [A], [F] | Requires comparable before/after evidence. Activity or churn alone can masquerade as progress. |
| Choose between close alternatives | Record an unresolved trade-off and whether a feasible experiment could reverse the preference. [N], [H] | Stop collecting information when it is unlikely to affect the choice; this is not proof no better design exists. |
| Accept a sufficient design | The declared iteration purpose is met; material residual obligations and accepted costs are explicit. Risk-led commitment is the precedent. [B] | “Sufficient” needs a scenario and scope, not an agent's unqualified satisfaction. |
| Stop a plateau or cycle | No material improvement in the declared observations, or a previously seen responsibility/contract arrangement recurs without new evidence. [W], [R] | A plateau can reflect a poor search representation or objective. Reframe before interpreting it as an optimum. |
| End a bounded search | The predeclared time, cost or trial budget is exhausted. [E], [M] | Report the best validated candidate and unresolved questions; budget exhaustion is termination, not success. |
| Reject a direction | Evidence defeats an option's required behaviour or its reason for existing. [B], [L] | Keep the rejection reason and reopen condition. It does not authorise silently changing the requested system. |

The cycle detector and plateau observations above are proposals, not thresholds
established by these papers. The numerical convergence result in [W] depends on
its work model. Repeatedly changing interfaces or ownership invalidates a fixed
matrix assumption, so it cannot certify convergence of this proposed method.

For trials, retain the best validated candidate separately from the latest
candidate. Allow speculative exploration to get worse temporarily, but record
that as exploration, not accepted progress. A monotone rule on every tiny edit
could reject a useful multi-step transformation; judge a coherent redesign
increment. Test a bounded patience rule against fixed-budget and purpose-based
stopping rather than inventing a universal “three passes” rule.

## New-system design, existing systems and cheaper replacement

**Synthesis from the preceding methods, under the root brief's constraints:**

| Input | How the iteration changes | Evidence obligation |
|---|---|---|
| Brief without an implementation | Treat candidate boundaries and change scenarios as hypotheses. Explore responsibilities, representations and algorithms before committing to a partition. | Preserve the brief and demonstrate how components compose to realise its behaviour; expose design freedom and unresolved requirements. |
| Existing design without reliable execution | Challenge its assumptions and interfaces, but mark behavioural examples as proposed rather than observed. | Preserve the initial design and show which revision made separation possible. |
| Working implementation | Use traces, tests and history to discover constraints; compare local refactoring, bounded replacement and broader replacement. | Distinguish required contracts from incidental existing behaviour; account for intermediate states. Detailed transition evidence belongs to the linked recomposition survey. |

The human's near-free coding/testing hypothesis changes the economics and must
be allowed to win. Compare at least these separate costs: discovering the
required behaviour, producing the alternative, establishing the required
equivalence, and moving state/users to it. Do not bundle all four into “rewrite
cost.” Nor should small agent edits be assumed cheaper than regenerating a
bounded component behind an explicit contract.

If the limiting assumption includes effectively free *establishment of required
equivalence*, validation cost cannot be smuggled back in as a reason to prefer
incremental modification. Under that assumption broader replacement may be the
better candidate. If it includes only cheap test execution, running examples is
not the same premise. An implementation can supply a differential oracle for
observed inputs without specifying which behaviours are required.

These are conditional arguments, not findings that replacement generally wins.
Whole-system replacement and replacing one component have different state,
external dependency and transition boundaries. The trial should compare both
where relevant; neither human-era rework costs [L], [D] nor operational experience
[G] settles the new economics in advance.

## What AI-assisted iteration has actually demonstrated

The following studies were read at the linked arXiv versions. They provide
reported experimental evidence, not independently reproduced results in this
survey. Their tasks and stopping rules differ materially.

| Study | Loop, result and termination | What it supports and does not establish |
|---|---|---|
| Peitek, Hess and Apel, 2026 [R] | 230 Java snippets, variants and three prompting strategies underwent five readability refactoring iterations with GPT-5.1. Early restructuring tended toward stability; naming-focused prompts could oscillate. Correctness follow-up used available tests for 154 snippets, with adaptations for renaming. | Direct evidence of both stabilisation and oscillation. Five iterations is the experiment's bound, not a validated architecture stopping rule. Textual stability is not demonstrated human readability or decomposability; correctness coverage was partial. |
| RefactorAssist, 2026 [I] | Compile/test failures feed diagnosis, context, diffs and repair. Stop on passing associated tests or after ten repairs. Reported pass rate rises from 68.4% initially to 80.3% after static fixes and 93.4% after the combined pipeline. Most repair gains arrive early; some failures remain. | Feedback can recover failing refactorings. “Correct” is operationalised by compilation and selected tests, not semantic equivalence. The result cannot be attributed entirely to iteration because static fixes contribute. It is repair evidence, not an architectural decomposition comparison. |
| Kiecker and colleagues, 2026 [E] | Compare repair budgets across code generation, test generation and translation workflows. Most observed gain occurs in the first three or four repairs. Harnesses were adapted, including model compatibility and per-iteration evaluation. | Budget and feedback design are experimental variables. Diminishing average returns do not imply every task should stop at three, and the study does not cover open-ended architecture design. |
| Jiang and Luo, 2026 [M] | Propose DSM partitions, validate and score them externally, retain ranked prior candidates, repeat within 30 iterations. Five engineering cases and three models show differing convergence. Domain descriptions sometimes hurt structural scores; the authors propose semantic misalignment as an explanation. | Direct evidence for bounded, externally evaluated agent search. It partitions fixed elements/dependencies; it does not redesign them or preserve software behaviour. Its reference is best-of-many simulated annealing, not a proven global optimum. A better structural score cannot establish a better engineering design. |

**Premises that AI may change — hypotheses for evaluation, not extrapolated
results:**

| Human-era premise | Possible agent difference | Trial that would discriminate |
|---|---|---|
| Exploring options and documenting rationale consumes effort. [Q], [L] | Agents might make candidate production cheaper while generating redundant options or weak rationale. | Compare materially distinct candidates and evidence quality per unit of total review effort. |
| Source edits are a useful proxy for effort. [T] | Generated churn, retries and formatting may inflate history without corresponding design work. | Compare history-only selection with scenario-based diagnosis; classify bot and mechanical activity. |
| Interface conventions spread through training and organisational adoption. [S] | A shared instruction can spread immediately, including a bad convention. | Test whether agents revise a counterproductive rule when composition evidence contradicts it. |
| Local comprehension improves as knowledge is reduced. [C] | Smaller contexts may help, while assembling many contracts may offset the benefit. | Vary component size while measuring caller assumptions and recomposition correctness; do not merely vary file count. |
| Design effort is justified by savings in later development. [D] | Cheap generation, and possibly cheap equivalence establishment, changes the preferred search move. | Run the replacement-versus-incremental comparison under the separately stated cost assumptions above. |

The specific claim that LLM development benefits *more than human development*
from small modules remains unresolved by this corpus. The fixed-graph experiment
[M] does not manipulate software reasoning boundaries, and snippet repair [I]
does not compare component granularity. A stronger claim about lower formal
verification cost needs matched properties and assumptions; these studies do
not supply it.

## Candidate loop structures for method design

These are **new combinations of the surveyed ideas**, not descriptions of a
published method or instructions to change the skill corpus now.

| Candidate | Loop and conditions of use | Progress, stopping and principal risk |
|---|---|---|
| Risk-led redesign | Name a blocking scenario → locate the entanglement → compare different design moves → run the discriminating experiment → recompose and reassess. Useful when uncertainty dominates. [B], [A], [N] | Progress is resolved uncertainty plus a better-supported composition. Stop at sufficient evidence for the declared purpose. Risk: choosing only easy-to-test concerns. |
| Set-based redesign | Keep several feasible responsibility/contract arrangements → probe their constraints → eliminate with evidence → select when the trade-off is meaningful. Useful when early commitment is costly. [L], [Q], [H] | Progress is informative elimination and improved feasible options. Stop when evidence supports a choice or remaining distinctions do not justify further search. Risk: expensive or superficial alternatives. |
| Bounded candidate search | Preserve the incumbent → generate a candidate change → check validity and declared objectives externally → retain useful candidates → repeat under a stated budget. Useful with executable or modelled checks. [H], [I], [E], [M] | Progress is validated improvement under those checks. Distinguish target satisfaction from exhaustion. Risk: optimising the checked proxy while ignoring real obligations. |

A minimal iteration record could contain: the required scenario; the current
entanglement and evidence; options with changed responsibilities and contracts;
the reason for choosing; before/after component and composition evidence; costs
introduced; and the continue/stop reason. Preserve rejected options only when
their rationale prevents repeated unproductive search. Exact record shape and
thresholds should be tried, not legislated from this survey.

For evaluation, compare equivalent starting briefs/designs, keep criteria fixed
before scoring, retain intermediate candidates, and record which move changed
the reasoning boundary. A useful negative case is an apparently cleaner split
whose orchestration obligations grow. Another is a redesign that becomes simpler
only after a representation change. Include a case where consolidation wins.
These are proposed trial probes; no result is claimed.

## Assessment of current prior work

The repository's `grove-design` delegates interface/state/seam reasoning to
`codebase-design` and defines design artifacts and visual discussion. It does
not itself specify entanglement prioritisation or an iterative stopping policy.
`codebase-design` already supplies obligations, representative paths, ownership,
consequential alternatives, counterexamples, caller burden, composition costs
and task-scoped stopping. Its applicability across module scales is a useful
starting point. [C]

**Assessment:** the gap is a repeatable transition from one design candidate to
the next, with retained evidence about progress and a reason to stop. The
existing instruction to make the smallest coherent change should be assessed
against cheap replacement, rather than interpreted as a universal preference
for incremental implementation. The proposed trial observations could fit its
current evidence format without inventing a competing status artifact.

The ADD authors' accessible overview describes iterated design decisions and
reports expanding ADD 2.0's emphasis on patterns/tactics to include frameworks,
reference architectures and agile use. That is relevant method evolution. The
overview alone is insufficient to evaluate ADD 3.0's detailed stopping rule;
the linked slides could not be fully retrieved. [ADD]

## Walk-away checks

These are this survey's **artifact-based inferences**, not uninstall tests.
For methods with no required application, “uninstalled” means the notation's
editor, analysis implementation or agent harness is gone. Legibility and the
ability to rerun an analysis are distinct.

| Method, tool or system | What remains legible; what must be retained |
|---|---|
| Spiral, ATAM, NASA trade studies and ADD | Saved scenarios, alternatives, decisions and feasibility/risk arguments can be ordinary documents. A tool is unnecessary for reading them; an unsaved workshop is not a durable record. [B], [A], [N], [ADD] |
| QOC and set-based design | An exported argument diagram/table and evidence for eliminated alternatives remain readable. Links trapped in an unavailable editor and tacit elimination reasons do not. [Q], [L] |
| Work Transformation Matrix | The matrix, element definitions, units and assumptions remain inspectable; reproducing numerical results still needs calculation. [W] |
| Pareto refactoring search | Source, candidate transformation sequences, metric definitions and result tables survive if exported. The selected endpoint alone loses the trade-off history. [H] |
| Tornhill's Empear/CodeScene analysis | Source and version history survive; preserve component mappings and measured observations if dashboard views will be unavailable. [T] |
| Shopify componentisation and Packwerk | Ruby source, directories, package declarations and todo YAML remain legible. Automated dependency enforcement disappears with the checker. [S], [P] |
| Segment pipeline | Source, queue/protocol documentation and checked-in test traffic are readable artifacts; they do not substitute for a running delivery system. [G] |
| Fowler's practices | Code, tests and version history survive; no special application is inherent in the method. [F], [D] |
| Readability experiment | Saved snippet versions, prompts, tests and replication data remain inspectable. A fresh model call is not reproduction of the original trajectory. [R] |
| RefactorAssist | Saved patches, tests, diagnostic logs and prompts permit review; the agent service is needed for further generated repairs. [I] |
| Repair-loop comparison | Dataset versions, harness changes and per-iteration outcomes need preservation; a final pass rate loses the stopping evidence. [E] |
| LLM DSM search | Matrices, candidate partitions, scoring code and scores preserve the search subject and results independently of a model endpoint. [M] |
| Grove/codebase-design | Plain Markdown guidance and committed designs are legible without the skills installed. Automatic invocation and loop operation are separate capabilities. [C] |

## Silences, disagreements and confidence limits

- **Balance found:** normative guidance is broader than measured experience.
  Shopify and Segment supply concrete revised or abandoned approaches; the ATAM
  report supplies discovery and follow-through, not a complete redesign trial.
  The LLM studies supply bounded failures and trajectories. This is not a
  representative sample of industry successes or failures.
- **Stall evidence is uneven.** Searches found direct observations of recurring
  agent renaming [R] and incomplete repair [I], plus documented architectural
  reversals [P], [G] and an abandoned product choice [B]. No primary source found
  in this search follows a complete autonomous, decomposition-led architecture
  loop from initial brief through justified stopping and independent human
  acceptance. This is a bounded search result, not a claim that none exists.
- **No universal granularity target found.** No retained source establishes an
  optimal module count, component size or fixed iteration limit for this task.
  Nor does it establish the stronger human-versus-LLM or proof-cost claims.
- **Different notions of improvement remain in tension.** Set-based guidance
  postpones selection [L]; opportunistic practice favours useful local action
  [F]. Partition search rewards a declared structural objective [M]; production
  accounts judge operational and dependency consequences [S], [G]. Applicability,
  evaluation cost and design freedom determine which to use.
- **Source access:** [W] is a scanned paper; downloaded PDF pages 280–281 were
  visually inspected for the assumptions and convergence claims. [B] was
  downloaded and text-read after browser retrieval failed. [ADD]'s slides timed
  out repeatedly; no detailed slide claims are made. [Q] is supported here by
  the authors' institutional report abstract, not a full-text reanalysis.
  Sobek's accessible practitioner exposition is used instead of treating
  search excerpts of the 1999 Toyota article as a full reading.
- **Fresh evidence is provisional.** The linked 2026 arXiv versions were
  available by the research date. Publication hosting, model recency and a
  replication link are not independent replication. No study was rerun here.
- **Repository evidence:** the graph project was ready at generation
  `2026-09-21T09:45:26Z`. Coverage metadata flagged changed/untracked brief/task
  metadata; those files and both assessed skills were read directly. This is
  a bounded prose assessment, not a repository-wide structural claim.

## Primary sources

Keys are stable within this survey. Section references above identify the
material supporting a claim; the links below resolve to primary sources.

- **[A]** Lawrence G. Jones and Anthony J. Lattanze (2001),
  [Using the Architecture Tradeoff Analysis Method to Evaluate a Wargame Simulation System: A Case Study](https://insights.sei.cmu.edu/documents/1980/2001_004_001_13835.pdf),
  CMU/SEI-2001-TN-022. First-hand evaluation report; §§4.5–4.11 and conclusion.
- **[ADD]** Humberto Cervantes and Rick Kazman (2015),
  [ADD 3.0: Rethinking Drivers and Decisions in the Design Process](https://www.sei.cmu.edu/library/add-30-rethinking-drivers-and-decisions-in-the-design-process/).
  Authors' presentation overview; slide access limitation stated above.
- **[B]** Barry Boehm, edited by Wilfred J. Hansen (2000),
  [Spiral Development: Experience, Principles, and Refinements](https://www.sei.cmu.edu/documents/5439/2000_003_001_13655.pdf),
  CMU/SEI-2000-SR-008. Method and reported cases, especially §§2.2–2.3.
- **[C]** Repository prior work:
  [grove-design](https://github.com/Linkuistics/DesignSkills/blob/main/plugins/design/skills/grove-design/SKILL.md) and
  [codebase-design](https://github.com/Linkuistics/DesignSkills/blob/main/plugins/design/craft/codebase-design/SKILL.md),
  read in this workspace on the research date. Assessment concerns these files.
- **[D]** Martin Fowler (2007),
  [Design Stamina Hypothesis](https://martinfowler.com/bliki/DesignStaminaHypothesis.html).
  Explicitly a hypothesis and practitioner judgment.
- **[E]** Tobias Kiecker, Eik Reichmann, Hosung Kang, Gabin An and Lars Grunske
  (2026), [Is Three the Magic Number? An Empirical Evaluation of LLM-Based Repair Loops](https://arxiv.org/html/2607.05197v1).
  Preprint v1; study setup, results and validity discussion.
- **[F]** Martin Fowler (2011),
  [Opportunistic Refactoring](https://martinfowler.com/bliki/OpportunisticRefactoring.html).
  Practice guidance, including its stopping caution.
- **[G]** Segment engineering,
  [Goodbye Microservices](https://www.twilio.com/en-us/blog/developers/best-practices/goodbye-microservices).
  First-hand destination-pipeline account hosted by Twilio; separation,
  consolidation and test-infrastructure sections.
- **[H]** Mark Harman and Laurence Tratt (2007),
  [Pareto Optimal Search Based Refactoring at the Design Level](https://tratt.net/laurie/research/pubs/papers/harman_tratt__pareto_optimal_search_based_refactoring_at_the_design_level.pdf),
  GECCO, pp. 1106–1113. Experimental design-level search.
- **[I]** [RefactorAssist: Agentic Refinement for Reliable Code Refactoring](https://arxiv.org/html/2608.00924v1)
  (2026), preprint v1. §§2.3–2.4, 3.2 and 4.3–4.4.
- **[L]** Durward Sobek (2014),
  [Front-loading Product Development](https://www.lean.org/the-lean-post/articles/frontloading-product-development/).
  Researcher's practitioner exposition of set-based innovation.
- **[M]** Shuo Jiang and Jianxi Luo (2026),
  [Design Structure Matrix Modularization with Large Language Models](https://arxiv.org/html/2604.28018v1).
  Preprint v1; §§3–5 and appendix on validation/reference search.
- **[N]** NASA, [Systems Engineering Handbook, §6.8 Decision Analysis](https://www.nasa.gov/reference/6-8-decision-analysis/).
  Institutional process guidance, especially alternative comparison and
  uncertainty; accessed on the research date.
- **[P]** Gannon McGibbon and Chris Salzberg (2024),
  [A Packwerk Retrospective](https://shopify.engineering/a-packwerk-retrospective).
  Tool authors' account, especially privacy enforcement and blind spots.
- **[Q]** Simon Buckingham Shum, Allan MacLean, Victoria Bellotti and Nick Hammond
  (1997), [Graphical Argumentation and Design Cognition](https://kmi.open.ac.uk/publications/techreport/kmi-97-05),
  KMI-TR-97-05. Authors' abstract of empirical QOC studies.
- **[R]** Norman Peitek, Julia Hess and Sven Apel (2026),
  [From Restructuring to Stabilization: A Large-Scale Experiment on Iterative Code Readability Refactoring with Large Language Models](https://arxiv.org/html/2602.21833v1).
  Version 1; methodology and §§5–6, including correctness and oscillation limits.
- **[S]** Shopify engineering (2020),
  [Under Deconstruction: The State of Shopify's Monolith](https://shopify.engineering/shopify-monolith).
  First-hand retrospective, especially developer behaviour and holistic architecture.
- **[T]** Adam Tornhill (2016),
  [Software (r)Evolution — Part 2: Novel Techniques to Prioritize Technical Debt](https://www.adamtornhill.com/articles/software-revolution/part2/index.html).
  Author/vendor worked investigation of ASP.NET MVC.
- **[W]** Robert P. Smith and Steven D. Eppinger (1997),
  [Identifying Controlling Features of Engineering Design Iteration](https://stuff.mit.edu/people/eppinger/pdf/Smith_MS_Mar1997.pdf),
  Management Science 43(3), pp. 276–293. Mathematical model; §§3.1–3.3
  inspected directly in the scanned original.

[A]: https://insights.sei.cmu.edu/documents/1980/2001_004_001_13835.pdf
[ADD]: https://www.sei.cmu.edu/library/add-30-rethinking-drivers-and-decisions-in-the-design-process/
[B]: https://www.sei.cmu.edu/documents/5439/2000_003_001_13655.pdf
[C]: #assessment-of-current-prior-work
[D]: https://martinfowler.com/bliki/DesignStaminaHypothesis.html
[E]: https://arxiv.org/html/2607.05197v1
[F]: https://martinfowler.com/bliki/OpportunisticRefactoring.html
[G]: https://www.twilio.com/en-us/blog/developers/best-practices/goodbye-microservices
[H]: https://tratt.net/laurie/research/pubs/papers/harman_tratt__pareto_optimal_search_based_refactoring_at_the_design_level.pdf
[I]: https://arxiv.org/html/2608.00924v1
[L]: https://www.lean.org/the-lean-post/articles/frontloading-product-development/
[M]: https://arxiv.org/html/2604.28018v1
[N]: https://www.nasa.gov/reference/6-8-decision-analysis/
[P]: https://shopify.engineering/a-packwerk-retrospective
[Q]: https://kmi.open.ac.uk/publications/techreport/kmi-97-05
[R]: https://arxiv.org/html/2602.21833v1
[S]: https://shopify.engineering/shopify-monolith
[T]: https://www.adamtornhill.com/articles/software-revolution/part2/index.html
[W]: https://stuff.mit.edu/people/eppinger/pdf/Smith_MS_Mar1997.pdf
