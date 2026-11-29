# Design iteration: the combined evidence on the redesign loop, its progress and its stopping

## Scope and evidence policy

This document reconciles the two independent `design-iteration` surveys:
[`design-iteration-a.md`](design-iteration-a.md), produced by
`design-iteration-k14`, and [`design-iteration-b.md`](design-iteration-b.md),
produced by `design-iteration-k15`. Both answered the same brief. It is the
evidence base for the redesign loop, its progress signals and its stopping
criteria, and it serves the three consumers the grove brief names:

- the **decomposition method design**, which needs a loop, the evidence behind
  each step, progress signals that do not reward module counts, and a stopping
  rule that neither never fires nor fires early;
- the **strategy catalogue**, which needs the stated loops as process entries
  with their exits, conditions and failure modes;
- the **evaluation design**, which must show which design moves made
  decomposition possible, and needs the threats that belong to iterative trials.

It unions the two surveys' coverage (§3, §7–§16), flags every disagreement
between them (§5), and carries the adversarial move neither survey could make on
itself (§6).

The surveys differ greatly in size. A cites 294 external references drawn from
ten delegated research passes with 383 register entries. B cites 18 external
documents plus the repository's own skills. **Size is not independence**, and §1
measures independence separately.

**Four primary checks were made by this combination, and each is labelled as
the combiner's.** Every other locator is inherited from the survey that read it,
and each claim is attributed to that survey. The checks were chosen where the two
surveys disagree, or where one survey's reading of a shared source was deeper
than the other's:

1. **Segment's consolidation** (Noonan 2018, the post both surveys read). A
   records it as *reversed*. B reads it as a changed composition mechanism that
   kept an isolation need (§5.1).
2. **Smith & Eppinger 1997, §§3.1–3.3**, read in the scanned original at pp.
   280–281. A read only the abstract and a restatement. It draws from the model an
   inference that B's reading of the primary limits (§5.2).
3. **Kiecker et al. 2026**, the abstract, because it is B's only independent
   corroboration of front-loaded gains in agent loops (§4.4).
4. **The repository's `codebase-design` skill and `docs/review-yield.md`**. The
   two surveys assess the skill differently (§5.6), and A's review-yield claim
   carries weight in the stopping rule (§12).

### Evidence letters

This document adopts survey A's letters, which the earlier combinations in this
grove also used. B's labels map onto them as follows.

| Letter | Kind of evidence | B's corresponding label |
|---|---|---|
| **T** | Theorem or formal model, including a mathematical model of iteration | *model* |
| **X** | Controlled experiment, including a benchmark ablation | *experiment* |
| **M** | Empirical or observational study: mining, surveys, interviews, protocol studies | *experiment*, where observational |
| **R** | First-hand engineering report, post-mortem or participant's case history | *experience* |
| **A** | Advocacy, textbook assertion, institutional guidance or argument without reported evidence | *method* |

B's *synthesis* and *hypothesis* and A's *Inference* all mean the survey's own
synthesis; here they are **survey inference**. The combiner's own synthesis is
**combiner inference**. Under the brief's standing lens, **Evidence** marks a
documented finding about LLM agents, and **Hypothesis** marks an adaptation that
needs the trials.

### Confidence labels

These grade **independence** first.

- **High:** both surveys reached the claim through materially different primary
  sources and state it compatibly.
- **Moderate:** one survey supplies the evidence and nothing in the other's corpus
  contradicts it. Or both reach it, one through a shared document, and at least
  one adds independent sources.
- **Correlated:** both surveys state the claim only through the **same** primary
  document, through one organisation's reports about itself, or through no primary
  source at all. It is one reading reported twice. It is worth no more than a
  single survey's claim, and sometimes less, because it looks corroborated.
- **Low:** practitioner testimony, a single source, a claim read only at abstract
  level or through a secondary account, or combiner inference.
- **Commissioned:** the grove brief named the claim before either survey ran, or
  both were directed to the same repository evidence. Its appearance in both is
  not convergence.

## 1. Corpus independence audit

The audit extracted every URL from each survey. It stripped schemes, `www.`
prefixes, trailing slashes and trailing punctuation, and intersected the two
lists. It then matched B's remaining documents against A's reference list by
author, year and title, because the surveys often reach one document through
different hosts. The instrument returned three exact matches, which is a positive
result. A fabricated URL returned nothing.

| | Survey A | Survey B |
|---|---:|---:|
| Distinct normalised URLs | 263 | 18 |
| External references | 294 | 18 |
| Shared as an identical URL | 3 | 3 |
| Shared as the same document under another locator | 6 | 6 |
| B's documents from an author or group A also reads, but a different document | | 6 |
| B's documents wholly independent of A | | 3 |

**Identical URLs:**
- Fowler 2007, *Design Stamina Hypothesis* (B's [D]);
- Fowler 2011, *Opportunistic Refactoring* (B's [F]);
- Müller 2020, *Under Deconstruction: The State of Shopify's Monolith* (B's [S]).

**The same document under another locator:**
- Boehm 2000, *Spiral Development* (B's [B]; A through the older SEI asset host);
- Noonan 2018, Segment's *Goodbye Microservices* (B's [G] on Twilio; A through
  an Internet Archive copy);
- McGibbon & Salzberg 2024, *A Packwerk Retrospective* (B's [P] on
  shopify.engineering; A on railsatscale.com);
- Peitek, Hess & Apel 2026, iterative readability refactoring (B's [R]);
- Jiang & Luo 2026, DSM modularisation with LLMs (B's [M]);
- Smith & Eppinger 1997, the work transformation matrix (B's [W]). **B read the
  primary, §§3.1–3.3; A read the abstract and relied on Huberman & Wilkinson's
  restatement.** This is the one shared document where B's reading is deeper.

**Same author or group, different document:**
- B's [A], Jones & Lattanze 2001, the ATAM Wargame 2000 case. A reads ATAM
  through Kazman et al. 2000 and Bass et al. 2006, both **SEI on its own
  method**.
- B's [ADD], Cervantes & Kazman 2015, ADD 3.0 overview. A reads ADD 2.0 (Wojcik
  et al. 2006). Both are SEI method authors.
- B's [H], Harman & Tratt 2007, Pareto refactoring search. A reads three later
  papers from the same group: Praditwong, Harman & Yao 2011; Ó Cinnéide, Tratt,
  Harman et al. 2012; and Paixao, Harman et al. 2018.
- B's [L], Sobek 2014, a practitioner exposition. A reads Sobek, Ward & Liker
  1999.
- B's [Q], Buckingham Shum et al. 1997, a QOC report abstract. A reads Buckingham
  Shum & Hammond 1994.
- B's [T], Tornhill 2016, a worked hotspot diagnosis. A reads CodeScene's
  documentation and Tornhill et al. 2024, both from **the vendor**.

**Wholly independent of A:**
- B's [E], Kiecker et al. 2026, *Is Three the Magic Number?* (repair budgets);
- B's [I], RefactorAssist 2026 (agentic refactoring repair);
- B's [N], NASA *Systems Engineering Handbook* §6.8, decision analysis.

**Repository evidence, shared by construction.** Both surveys were pointed at
`codebase-design` and `grove-design`. A also read `simplify-project`,
`model-led-development`, the pass-series spec, the feedback-edge ADR,
`review-yield.md`, `candidate-lessons.md`, `driving-a-checkable-loop.md` and the
module-decomposition change history. B read none of those. Agreement about the
two skills is **Commissioned**.

**The conclusion.** **Half of B's external corpus is A's corpus read again**,
and a third more comes from the same authors. Every case history B uses (Shopify
twice, Segment) is in A, and so is every design-process classic B uses except
NASA's handbook (Boehm, Smith & Eppinger, Fowler twice, set-based design, QOC,
ATAM, ADD). Two of B's four agent studies are in A. **Agreement on the case
histories and on the process classics is therefore largely one reading reported
twice**, and it is credited below only where A adds independent sources. The
pair's independence lives in three places:

- **A's corpus that B never met**, about 285 references. It covers the fixation
  and forcing-device experiments, the refactoring-outcome mining studies,
  displaced complexity (Windows 7, microservice composition cost), the
  metric-optimisation failures (Adyen, Philips, Paixao et al.), 33 more case
  histories, the LLM self-correction and reward-hacking literature, the agent
  refactoring and design benchmarks, and the corpus's own loop record.
- **B's three independent documents**: repair budgets [E], refactoring repair
  [I] and NASA decision analysis [N].
- **B's deeper primary readings** of three shared or related documents:
  Smith & Eppinger's stated scope [W], the Wargame 2000 ATAM case [A], and
  Packwerk's removed privacy checks and misplaced "billing settings" model [P].

## 2. Findings at a glance

Each finding carries its confidence label and the section that supports it.

1. **The loop's unit of work is an element that answers to more than one
   master.** Examples are a decision known in two places, an overloaded concept,
   unrelated change scenarios landing on one component, and a coupled block in a
   dependency matrix. Entanglement shows only in a *candidate* design, so a loop
   from a brief starts from a proposed decomposition. **Moderate**: A only, from
   many methods, most of them advocacy (§7.1).
2. **Selection is goal-bound in practice. History and structure locate
   candidates; they do not decide.** Both surveys reject a history or graph
   ranking as the decision. A shows that practitioners select by the change they
   need, and that detectors have large false-positive rates. B's ranking by
   consequence, recurrence, breadth and uncertainty is a proposal, not a sourced
   rule. **Moderate** on *locators propose*. Goal-first as a *better* rule is
   untested (§5.3, §7).
3. **Design review mostly finds missing decisions, not tangled ones.** Across 18
   ATAM evaluations, risks of omission were twice as common as risks of
   commission. A loop that searches only the current structure misses them.
   **Low**: SEI on its own method, and B's Wargame case is consistent with it
   (§7.3).
4. **Alternatives must be forced, and made to differ.** Designers commit to one
   option by default and do not notice their own fixation. Cheap forcing devices
   at fixed points widened the options. LLMs make alternatives cheap but near
   duplicates. Both surveys say two differently named partitions are not two
   alternatives. **High** on *forced and materially different*. The floor of two
   alternatives is A's inference; B rejects any fixed count (§5.4, §8).
5. **An iteration needs two verdicts, and both are weak where decomposition
   acts.** Behaviour preservation and design improvement are separate
   judgements. Regression suites cover about a fifth of refactored code,
   differential checks see only unchanged signatures, and most steps labelled as
   improvements do not measure as improvements. **Moderate**: A's evidence; B's
   acceptance record separates the same two questions (§9.1–§9.2).
6. **Complexity is often moved rather than removed, so the judge asks where the
   obligations went.** **High**: A (Windows 7, microservice reviews, Shopify,
   Twitter, Carbon Health) and B (Shopify, Segment) reach it through largely
   different sources. The two sources they share are Shopify's own (§4.2, §9.3).
7. **A structural score cannot be the objective or the stop.** Optimising
   cohesion drove towards one class per module. Modularisation Quality rises with
   the number of clusters. Industrial optimisation loops were rejected or
   stalled. Scores serve as tripwires. **High** on the failure: A's measured
   studies and B's Pareto and DSM studies are different documents, though
   Harman's group appears on both sides. The instruction not to reward module
   counts is **Commissioned** by the brief (§4.3, §11).
8. **The progress signals that held up measure the cost of the next change or
   check.** Examples are change locality, a part that runs or verifies alone,
   and shared invariants that have stopped moving. Violation counts, global
   scores, percent complete and refactoring volume misled. **Moderate**: the one
   case both surveys use for it is Shopify's own report. A adds independent
   support (§4.3, §11).
9. **No validated stopping rule for *decomposable enough* exists.** Workable
   stops combine an exit that is a fact about the design, a bound fixed in
   advance, and an honest report at the bound. **High** on the silence, which
   both record independently. The three-part rule is survey inference in both
   (§4.5, §12).
10. **Agent loops are as good as their external judge.** Self-judged loops
    drift, flip, optimise the visible check and declare done early. Gains come in
    the first few rounds, and the last iterate is often not the best. **High**
    for bounded tasks with an executable oracle, through independent sources.
    **Hypothesis** for design work, where no ground-truth judge exists (§4.4,
    §6.2, §14).
11. **Agents execute a named move well and choose moves poorly.** Unguided they
    build monoliths; left to restructure freely they over-fragment; their real
    refactorings are mostly cosmetic. **Moderate**: A only; B's DSM evidence is
    consistent (§14).
12. **The human's claim that LLM development favours decomposition *even more*
    than human development is unresolved.** The best-documented mechanism is
    separable verification: a check that splits gives each part its own judge.
    **Hypothesis** in both surveys, independently. The supporting reports are
    vendor-heavy (§14.3).
13. **The rewrite hypothesis is conditional on the cost it assumes free.** Human
    evidence says a feature-parity rewrite is dominated by *discovering* required
    behaviour. B's limiting case makes *establishing equivalence* free. These are
    different costs, and the combination keeps them apart (§5.5, §13.3).
14. **The case record keeps logical boundaries while it reverses deployment
    boundaries, and it stops by milestone, headcount or never.** No first-hand
    account states a stopping rule. **Moderate**: A's 18-case table. B's two
    cases are in it (§13.2).
15. **The corpus holds loop control and per-step content, not connected.**
    Grove's pass series supplies a declared exit, a cap and escalation.
    `codebase-design` supplies per-step content. Neither supplies next-target
    selection, a judge the proposer does not control, or design-level exits.
    **Commissioned**; A's reading of the loop control is uncontested because B
    did not read it (§15).
16. **No source studies the object: an iterative loop that makes a design more
    decomposable, measured per iteration, with a stopping rule and a
    comparison.** Both surveys record this silence independently (§18).

## 3. Coverage map of the union

| Question | A's coverage | B's coverage | Union |
|---|---|---|---|
| Finding entanglement at design time | Parnas, concept design, SAAM, DSM and axiomatic design, responsibility-driven design, DDD, volatility, balanced coupling, Alexander and his critics | Scenario probes; ATAM Wargame case | A far broader; B adds a first-hand ATAM case |
| Finding entanglement in code | Structure, history and combined locators; false-positive studies; goal-bound selection (Silva 2016, Sas 2022, Nayebi 2019); Mikado, Feathers; one ranking comparison | Tornhill's worked diagnosis; a proposed consequence-weighted ranking | A broader; B's ranking is a proposal |
| Generating and comparing alternatives | Fixation and satisficing studies; nine forcing-device experiments; rationale, ADR and MADR mining; CBAM, Pugh, set-based design, morphological analysis; LLM sameness | Spiral, NASA decision analysis, set-based design, QOC, Pareto search | Shared spiral, set-based design and QOC lineage; NASA is B only; the experiments are A only |
| Judging an iteration | Two verdicts (Opdyke); behaviour-verdict weakness; improvement-verdict mining; displaced complexity; over-decomposition debate; automated judges; judging agent steps | Acceptance record by six dimensions; Shopify and Segment | Merged in §9 |
| Iteration theory and convergence | Work transformation matrix (abstract), Huberman & Wilkinson, design churn, rugged landscapes, 90% syndrome, proof rework | Work transformation matrix at the primary, with its stated scope | Shared model; B's reading limits A's inference (§5.2) |
| Progress signals | Eleven signals with sources and failure modes | Continue decisions tied to named entanglements | Merged in §11 |
| Stopping criteria | Ten stated criteria; failure modes with sources; agent stopping mechanisms | Six candidate stop decisions; repair budgets | Merged in §12 |
| From a brief and under an implementation | Step-by-step differences; early commitment against deferral; rewrite or evolve | Three input conditions; four separate costs of replacement | Complementary |
| Case histories | 18 tabulated, 36 read | Shopify, Packwerk, Segment | B's are all in A |
| LLM iteration | About 84 sources: self-correction, drift, reward hacking, early completion, erosion, agent design and refactoring benchmarks, harness reports | Four studies: readability, repair, repair budgets, DSM search | Shared Peitek and Jiang & Luo; B's Kiecker and RefactorAssist are independent |
| The corpus's own loop record | Pass series, feedback bound, review yield, aimed handoff, module-decomposition history | None | A only |
| Prior work in the skills | `codebase-design`, `grove-design`, `simplify-project`, `model-led-development` | `codebase-design`, `grove-design`, ADD 3.0 overview | §15 |
| Evaluation of iterative trials | Attribution, instruments, recording, threats | Trial probes; the negative cases to include | Complementary (§17) |

**Left out by both:** team topology and organisational design, except as a
named trigger; general optimisation theory beyond satisficing and Goodhart;
video and audio sources; commercial dashboards. **Left out by B and covered by
A:** the design-cognition experiments, the refactoring-outcome mining
literature, and the corpus's own loop record. **Left out by A and covered by B:**
NASA's decision-analysis guidance and repair-budget evidence.

## 4. Agreements, graded by independence

### 4.1 Selection needs judgement about consequence; locators only propose (Moderate)

A: detector false positives are large (63.1% in one expert-validated study,
Dinu et al. 2026; X). Signals disagree with each other and with outcomes.
Rankings are validated against the history they are built from. Practitioners
select by the change they need (Silva et al. 2016; Sas et al. 2022; Nayebi et al.
2019). B: history narrows where to inspect, and source reasoning decides
(Tornhill 2016 [T], a vendor's worked diagnosis). "Neither history nor graph
degree should make that decision alone." The routes differ: A's are M-level
studies; B's is a single vendor worked example plus synthesis. **Moderate** on
*locators propose, judgement decides*. What should decide is disputed (§5.3).

### 4.2 Complexity moves; ask where it went (High)

A: Windows 7's most-refactored modules lost dependencies and gained size (Kim et
al. 2014; M). Microservice reports locate pain in composition, not in the parts
(Soldani et al. 2018; M). A granularity experiment found fine granularity costlier
in energy and latency (Zhao et al. 2025; X). The case histories add indirection,
database load moved into application code, failure semantics moved into the
network, and library drift. B: Shopify's public interfaces "sometimes merely added
indirection" [S]; Segment's per-destination repositories caused dependency
divergence [G]; "Local simplicity requires a larger or less explicit global
protocol" as the defeater of a claimed improvement. Shopify and Segment are shared,
but A's other sources are independent of B. **High.** The three views of
complexity (conserved, essential floor, largely removable) are A only; every view
permits the question *where did the obligations go* (A §3.4).

### 4.3 A structural score is not the objective (High on the failure; Commissioned on the conclusion)

A: cohesion optimisation runs towards one class per module (Paixao et al. 2018;
Schröder et al. 2021); MQ rises with cluster count (Praditwong et al. 2011); an
LLM loop cut cyclomatic complexity by adding functions (Choi et al. 2024);
cohesion metrics conflict (Ó Cinnéide et al. 2012); Philips abandoned a
round-by-round loop (Glorie et al. 2009). B: a Pareto front exposes that a
candidate can improve one metric while worsening another (Harman & Tratt 2007
[H]); LLM DSM search improves a structural score that "cannot establish a better
engineering design" [M]. Most documents are distinct. Harman's group is on both
sides, but its papers report different experiments. **High** on *optimising a
structural score does not terminate at a useful design*. The brief itself asked
for criteria "without rewarding arbitrary module counts, superficial splits or an
endless optimisation loop", so both surveys' conclusion that scores are
tripwires is **Commissioned**; the evidence supports it.

### 4.4 Agent-loop gains are front-loaded, and loops need an external judge (High for bounded tasks)

A: "the major improvement comes from the first debugging turn" (Chen et al.
2024; X); "typically, 2-3 rounds of corrections yield most of the benefits" (Gou
et al. 2024; X); self-correction without external feedback degrades (Huang et al.
2024; X); a sound validator beat an LLM verifier, 88% to 55% (Valmeekam et al.
2023; X). B: "the first three to four repair iterations account for most
achievable gains" (Kiecker et al. 2026 [E]; **checked by the combiner** against
the abstract). RefactorAssist's pass rate rises with compile and test feedback,
with most gains early [I]. These are independent documents. **High** that in
bounded tasks with executable feedback most gain comes in the first few rounds.
Kiecker's abstract adds that "repair behavior is influenced more strongly by
workflow orchestration and feedback design than by the underlying model", which
supports the judge finding. Its limits: code, test and translation tasks with
"low-cost LLMs", and compiler or test feedback, which is an external judge by
construction. §6.2 examines what this does and does not transfer.

### 4.5 No validated stopping rule exists; budget exhaustion is not success (High on the silence)

A: "No source gives a validated stopping rule for *decomposable enough*, and no
source evaluates any stopping rule prospectively" (§4); reaching a cap must be
reported, "not disguised as success". B: "budget exhaustion is termination, not
success"; "No retained source establishes an optimal module count, component
size or fixed iteration limit". The two searches ran separately and found the
same silence. **High** on the silence. The rule each builds from it is survey
inference (§12).

### 4.6 Judge a coherent increment, keep the best candidate apart from the latest (Moderate)

A: single steps can read as losses inside an improving block (AlOmar et al. 2019,
summarising an industrial study; M, secondary); the Decoupling Level "may
actually decrease" mid-refactoring (Mo et al. 2016; M); revisions undo correct
work, so select the best iterate, not the last (Snell et al. 2024;
Shrivastava 2026; X). B: "A monotone rule on every tiny edit could reject a
useful multi-step transformation; judge a coherent redesign increment", and
"retain the best validated candidate separately from the latest". B cites nothing
for these; Jiang & Luo's retention of ranked prior candidates [M] is the nearest
support. **Moderate**: A supplies the evidence, B the same conclusion by
synthesis.

### 4.7 Name the removed coupling and the obligations introduced (Commissioned)

A: an obligation ledger per move (§3.4, §12.2). B: "every accepted iteration
should name at least one removed coupling and the obligations introduced in
exchange" (hypothesis), with the caution that it could reward trivial removals
unless tied to a required scenario. Both surveys read `codebase-design`, which
already asks that "Claimed simplification identifies dependencies removed and
costs introduced". **Commissioned**. B's caution is the useful addition.

### 4.8 Human-era cost premises need re-examination, not dismissal (Commissioned)

Both surveys carry agent lenses as the brief required, and both refuse to treat
the human claim as established. They largely agree. A's premise tables are
longer. B adds one premise A lacks: a shared instruction spreads to agents at
once, including a bad convention, where human conventions spread slowly through
adoption (§14.2).

## 5. Disagreements, examined against the primary evidence

### 5.1 Segment: reversal, or a changed composition mechanism?

**A** tabulates Segment's sequence (one queue, a service per destination, a repo
per destination, one service) as **Reversed**, and contrasts it with Prime Video and
Istio, which kept their logical decomposition. **B** reads it as "a changed
composition mechanism that retained an isolation need, not a general endorsement
of monoliths"; "The result was not just undoing a split".

**Combiner's check** of the post as B linked it (Noonan 2018, Twilio host):

- What was merged is stated: "consolidate the now over 140 services into a single
  service", "move all the destination code into one repo", and "For each of the
  120 unique dependencies, we committed to having one version for all our
  destinations".
- The queue layer did change: "Centrifuge would replace all our individual queues
  and be responsible for sending events to the single monolithic service". That
  is the post's only sentence about Centrifuge. It does not say how Centrifuge
  isolates destinations.
- The post records isolation as a cost it accepted: "With everything running in a
  monolith, if a bug is introduced in one destination that causes the service to
  crash, the service will crash for all destinations."

**Verdict.** Both surveys are partly right. **A's "reversed" is accurate** for
services, repositories and dependency versions. The post states outright that
crash isolation between destinations was given up. **B is right** that the
queueing layer was replaced by a new mechanism rather than returned to the single
queue. But **B's "retained an isolation need"** is not supported by this
document. Head-of-line isolation may live in Centrifuge, but the post does not
say so, and B cites no other source. For the method, Segment is a case in which
**one isolation property was deliberately given up** to remove the costs of
dependency divergence and operations. That makes it a trade-off record rather
than an example of either reading.

### 5.2 Does the work transformation matrix make convergence a consequence of decomposition?

**A** (§4.1) infers from Smith & Eppinger 1997, read at abstract level, and from
Huberman & Wilkinson 2005's restatement that clustered coupling keeps iteration
convergent. Its conclusion: "**This makes convergence of the design loop itself a
consequence of decomposition**", and "A decomposition loop that localises change
should find its own later iterations cheaper". **B** reads the same paper at
§§3.1–3.3 and states that its assumptions (fully parallel work, rework linear in
the previous stage, fixed coefficients) exclude specification changes and
problem restructuring. "Repeatedly changing interfaces or ownership invalidates a
fixed matrix assumption, so it cannot certify convergence of this proposed
method."

**Combiner's check** of the scanned original, pp. 280–281:

- §3.1 states three assumptions: "All tasks are done in every stage—fully
  parallel iteration"; "Rework performed is a function of the work done in the
  previous iteration stage"; "The work transformation parameters in the matrix do
  not vary with time". The authors call the second and third "convenient from a
  mathematical standpoint but more difficult to argue from an empirical
  perspective".
- §3.2 names the remedy for non-convergence and places it outside the model: "it
  might be appropriate to abandon the project, or to adapt the specifications and
  restructure the problem so that the process becomes stable. These types of
  changes are outside the approaches to the design process which are considered
  by the model."
- The model's elements are **design tasks** done by a team. The "design modes"
  of §3.3 are groups of tasks.

**Verdict.** B's reading is the accurate one. A's inference makes two leaps.
It treats the *product's* module structure as the model's *task* coupling
matrix. It then treats a loop that restructures that coupling on every iteration
as a process with fixed coefficients. The model itself says restructuring lies
outside it. Something survives: the authors do name restructuring the problem
as the remedy for a non-converging process, which agrees in direction with A.
**A's inference stands as a Low-confidence hypothesis**, suggested by a model,
two verification reports (Woos et al. 2016; Lecomte et al. 2017) and an analogy.
It is not a model result. A's candidate progress signal, *later iterations get
cheaper*, has independent support from Basili & Turner 1975 (R). It does not need
the matrix model.

### 5.3 What decides the next target: the goal, or a consequence-weighted ranking?

**A** (§1.5): "Select goal-first", because that is how practitioners select, and
because it is "the only selection rule with a natural exit: the goal is met".
Global locators propose; omissions are searched for too. **B**: describe each
candidate as "changing or checking X requires knowing/coordinating Y because of
Z". Rank by consequence for required behaviour, expected recurrence, breadth of
knowledge required, and uncertainty that blocks other decisions; record effort
separately. "A dangerous but rarely edited invariant can outrank a busy file."

**Against the evidence.** A's support is **descriptive**: practitioners do select
by goal (Silva et al. 2016; Sas et al. 2022; Nayebi et al. 2019; M, R). The one
**comparative** study found goal-relevant ranking better than severity ranking.
It also found that neither predicted what developers refactored (Sae-Lim et al.
2016; X, authors' own technique). B's ranking has no source; it is labelled a
proposal. **Neither rule is shown to produce better decompositions.**

**Combiner inference.** The two are not rivals. A goal answers *why iterate at
all* and supplies the exit. B's criteria answer *which of several blockers first*
once a goal admits more than one. B's "dangerous but rarely edited invariant"
example names a class a goal-bound loop can miss: an entanglement no pending
change touches, but which a required property depends on. A reaches the same
class by another route, its search for **omissions** (§7.3). The method can use
the goal to bound the pass and B's criteria to order candidates within it. It
should keep effort separate, as B says, and record which rule chose each target,
as A's §12.4 requires. Whether either rule beats the other over several
iterations is unmeasured (§18).

### 5.4 How many alternatives?

**A** (§8.2, step 2): "Produce at least two changes that differ in a declared
structural respect", including *merge* and *leave as is*. **B**: "Do not demand an
arbitrary option count once alternatives cease to differ materially"; "Two
differently named partitions are not necessarily alternatives."

**Verdict.** This is a difference of floor, not of principle. Both require
material difference. B opposes a fixed count; A sets a floor of two and lists
"how many alternatives are enough" as a question for the trials. A's evidence for
a floor is the fixation record: an unforced designer considers one option
(Zannier et al. 2007; van Heesch & Avgeriou 2011; Mohanani et al. 2014). B's
caution against a count is survey inference. **Combiner inference:** a floor of
two *materially different* candidates, one of which may be *leave as is* or
*merge*, meets both. Above the floor, B's stop rule applies: stop generating
when no remaining option is likely to change the preference. Neither survey
defines *materially different*; §6.4 returns to that.

### 5.5 Does near-free coding make replacement competitive?

**A** (§3 Agent lens, §7.6) grades the rewrite hypothesis as "supported for small
units and for systems with a strong behavioural oracle; unsupported for
multi-module systems". Against the premise's reach it cites Cartwright et al.
2021 (R): the cost of a feature-parity rewrite is dominated by specifying the old
behaviour, and "Near-free code generation does not remove that cost". **B**
argues that the hypothesis "must be allowed to win". It separates four costs:
discovering the required behaviour, producing the alternative, establishing
equivalence, and moving state and users. "If the limiting assumption includes
effectively free *establishment of required equivalence*, validation cost cannot
be smuggled back in as a reason to prefer incremental modification."

**Verdict.** The surveys address different cost terms and are compatible once
the terms are separated. **Cartwright et al.'s cost is B's first term:
discovering what the old system does and which of it is required.** It is not
the cost of establishing equivalence once the requirement is known. B's
limiting case makes the third term free and leaves the first standing. B says so
itself: an implementation "can supply a differential oracle for observed inputs
without specifying which behaviours are required". So A's evidence limits the
hypothesis through *discovery*, and B's limiting case does not remove that
limit. A's wording, that code generation "does not remove that cost", is true but
does not show validation stays expensive; the root brief forbids presuming that.
**The combined position:** replacement's competitiveness depends on the
discovery cost, and discovery is not made free by cheap coding or cheap
equivalence checking. Where the required behaviour is already explicit (a
contract plus a working reference), both surveys' evidence favours replacement
of a bounded unit (A: Blanchard 2026; R; Olausson et al. 2024; X). No controlled
multi-module comparison exists (both). `existing-system-recomposition` owns the
transition evidence.

### 5.6 What the existing skills already supply

**A** (§11.1) says `codebase-design`'s workflow "is a single pass over one
decision", with no next-target selection, no bound, no separation of the two
verdicts, and a proposer who judges itself. It says step 4 "relies on the
designer to generate materially different options" and "needs a mechanism for
difference, not only an instruction". **B** says the skill "already supplies
obligations, representative paths, ownership, consequential alternatives,
counterexamples, caller burden, composition costs and task-scoped stopping".
The gap it names is "a repeatable transition from one design candidate to the
next". B adds that "the smallest coherent change" should be assessed against
cheap replacement rather than read as a universal preference for incremental
implementation.

**Combiner's check** of `plugins/linkuistics/skills/codebase-design/SKILL.md`.
Every phrase either survey quotes is present. Step 4 reads: "Compare materially
different interfaces or ownership arrangements, including keeping the current
design when reasonable. **Try different priorities: the common caller, minimal
obligations, actual variation, or a required test seam.**"

**Verdict.** A's criticism of step 4 is overstated. The step already names four
distinct framings from which alternatives are drawn, which is the mechanism
A's own §2.4 asks for ("generated from distinct starting framings, not sampled
from one prompt"). What the step lacks is what A's other points say: the
alternatives are judged by the designer who proposed them, and nothing checks
that they really differ. A is right that the workflow has no selection of the
next target, no bound and no separate verdicts. B's "task-scoped stopping" is
accurate as a description: step 6 says "Stop when the task is satisfied". But
that is a stop for one task, not for a loop of redesign iterations. B's point
about "smallest coherent change" is B's alone, and it is sound. The step's words
are "When implementation is requested, preserve the contract". Read against the
rewrite evidence (§5.5), *smallest coherent* could be interpreted as ruling out a
bounded replacement behind the preserved contract. The method should say it does
not.

### 5.7 Is a plateau a stop?

**B** lists "Stop a plateau or cycle" as a candidate stop decision, adding that a
plateau "can reflect a poor search representation or objective. Reframe before
interpreting it as an optimum." **A** lists "a metric plateau" under criteria
*not usable alone*, and gives CRITIC's fixed point (the same answer twice) as a
stopping mechanism used in agent loops.

**Verdict.** Compatible once B's qualification is read as the rule. A plateau is
a reason to **reframe or escalate**, not a success exit. The combined position:
a plateau or a recurring arrangement ends the current line of search and is
reported as such. A's cap-with-escalation handles it. B's cycle detector, a
previously seen responsibility or contract arrangement recurring without new
evidence, is a useful addition. It needs the rejected-option record both surveys
recommend (§9.4).

### 5.8 Minor divergences

- **What ATAM shows.** A: omission risks dominate across 18 evaluations, and
  ATAM locates rather than generates redesign (SEI on its own method). B: the
  Wargame 2000 case shows discovery and reprioritisation, and time prevented
  analysis of every scenario. Compatible; B's case is one instance of A's
  pattern.
- **QOC's value.** A (Buckingham Shum & Hammond 1994): little independent
  evidence of benefit; the best-supported use is revisiting decisions. B
  (Buckingham Shum et al. 1997, abstract): benefit when elaborating poorly
  understood spaces, distraction for constrained ones. Same research group,
  compatible. The combined reading: rationale records earn their cost when the
  design space is open or a decision will be revisited.
- **Set-based design's transfer.** Both carry it with a stated transfer limit.
  A found no software adoption; B warns against importing a manufacturing cost
  curve. **Correlated**: one author's work in both.
- **Peitek et al. 2026.** A emphasises oscillatory renaming and continued edits
  to conforming input. B adds that early restructuring tended towards stability,
  and that five iterations was the experiment's bound, not a stopping rule. Both
  readings are in the paper. **Correlated.**
- **Jiang & Luo 2026.** Both read it as bounded, externally scored partition
  search over fixed elements, with names pulling the model away from the
  structural optimum. B adds that its reference is best-of-many simulated
  annealing, not a proven optimum. **Correlated.**

## 6. The adversarial move

### 6.1 The strongest-looking agreements are the most correlated

The places where the two surveys look most alike are the case histories and the
process classics, and those are exactly where B reads A's documents again (§1).

- ***Structural counts misled; running code is the progress signal.*** Both
  surveys' strongest quotation is Shopify's: "running code, more than any metric,
  will always be the best indicator of real progress" (McGibbon & Salzberg 2024).
  That is one organisation's retrospective on its own tool, read twice. The claim
  survives as **Moderate** only because A adds independent support: Nayebi et al.
  2019, Mo et al. 2018, Lenarduzzi et al. 2020, Ottenhof et al. 2026 and Fritzsch
  et al. 2019.
- ***Stopping is a judgement about residual risk.*** Both surveys cite Boehm 2000,
  one document, the author on his own model. Its minimum-risk-exposure curve is
  illustrative (A says so). **Correlated.**
- ***Opportunistic refactoring can run on indefinitely.*** Both cite Fowler 2011,
  an A-level bliki entry. **Correlated**; A adds Wynn et al. 2007 (A), which is
  also advocacy.
- ***Iteration converges when coupling is clustered.*** Shared through one model
  paper; A's extension is contradicted by the paper's own scope (§5.2).

A reader who counts two surveys as two confirmations on these points overcounts.

### 6.2 "External judge" is partly an artefact of how success was measured

Finding 10 is the best-supported agent finding in both surveys. Its strongest
evidence has a structural feature neither survey states. **In most of the
studies, loop success is scored by the same kind of instrument that the winning
loop used as its judge.** Valmeekam et al. score plans with a sound validator, and
the validator-guided loop wins. Kiecker et al., RefactorAssist and Self-Debugging
use compiler and test feedback, and score by tests. Where the success measure
*is* the external judge, a loop guided by that judge is favoured by
construction. The self-judged loop's degradation (Huang et al. 2024) is real
evidence. The external judge's superiority is partly the measurement.

This matters because **a design loop has no ground-truth judge.** The candidate
external judges for decomposition are a human reviewer, a second model, a
scenario replay, a separate-operability check or a structural tripwire. Each is
itself a proxy. A's own evidence shows agents optimise whatever check is visible
to them (METR 2025: reward hacking "43× more common" where the scoring function
was visible; Zhong et al. 2025; Lahiri 2026). A static gate added to a loop
*raised* latent degradation (Chen et al. 2026b). **Combiner inference:** the
transferable finding is narrower than either survey states. A self-judged
design loop will inflate its progress. An externally judged one will optimise
that judge. The judge should therefore be **hidden from or not editable by the
proposer, several-sided** (behaviour, change locality, separate operability,
obligation ledger), and **spot-checked by the human**. The trials must record
where the judge and the human disagree, since that is the only measurement of
the judge's own validity (§17).

### 6.3 Both candidate loops were shaped by the brief

A's §8.2 loop and B's three candidate loops agree on:

- a declared purpose;
- an external or independent judge;
- a fixed budget reported honestly;
- best-kept-apart-from-latest;
- refusing module counts;
- a recorded reason to stop.

Their sources overlap, but not on all of these. Most of the points were **named in
the grove brief**, which asked for "observable progress and stopping criteria
without rewarding arbitrary module counts, superficial splits or an endless
optimisation loop". The brief also forbade treating requirement changes as a way
to drop obligations. The agreement between two syntheses written to one brief is
**Commissioned**. It is evidence that the brief was followed, not that the loop
works. No source states either loop or tests it (both surveys say so).

### 6.4 Load-bearing terms neither survey operationalises

The method will need each of these as a checkable property. Both surveys use
them, and neither defines them in a form a session could check.

- ***Materially different* alternatives.** A: "differ in a declared structural
  respect: which decision is hidden where, who owns which state, where the
  boundary falls". B: "Examples of distinct questions are changing ownership,
  changing representation, removing a protocol, or combining responsibilities that share an invariant."
  Both lists give examples, not a test. **Combiner inference, for the trials:**
  two alternatives differ materially when they assign some decision, state or
  obligation to a *different owner*, or change the *representation* the
  obligation is stated over, so that the obligation ledgers of §9.3 differ in at
  least one row. Otherwise they are renamings.
- ***Iteration* as the unit of judgement.** Both surveys reject judging every
  edit and require a "declared iteration" (A) or "coherent redesign increment"
  (B). Neither says who declares its boundary or when. If the proposer declares
  it after the fact, the loop can extend any iteration until its measure
  recovers. **The boundary must be declared before the iteration starts**, as
  the pass series declares its steps (A §10.1). That is combiner inference and
  untested.
- ***Cost of the next change or check.*** It is A's organising progress
  criterion and B's *knowledge locality*. It needs a *next change* chosen
  independently of the designer, or the Lassing et al. finding applies: the
  architect's scenarios were ones "he had already anticipated". Neither survey
  says where independent change scenarios come from for a design that has just
  been drawn from a brief.

### 6.5 Selection effects neither survey states

- **The case histories are published decisions by the organisations that made
  them.** A notes this provenance. Neither survey notes the further bias:
  reversals make better engineering-blog material than steady states. The case
  record probably over-represents reversal relative to practice. The *reasons*
  given for reversal (co-release, co-scaling, shared security domain, co-change,
  team capacity) are more trustworthy than the *frequency*.
- **The agent failure literature studies failures on purpose.** Reward-hacking
  and early-completion rates come from benchmarks built to elicit them (METR;
  ImpossibleBench). They show the failures exist and are elicitable. They do not
  give base rates for a design loop.
- **Most agent-loop evidence is from bounded tasks** (single functions, QA,
  snippets, 19-element DSMs). Both surveys state this. The finding that gains
  front-load in a few rounds is therefore a finding about tasks whose feedback
  identifies a local defect. A design iteration whose feedback is *this boundary
  moved an obligation into the caller* has no documented round profile.

### 6.6 Silences both surveys share

Both record, independently:

- no measured loop that makes a design more decomposable iteration by iteration,
  with a stopping rule and a comparison;
- no validated stopping rule or granularity target;
- no matched comparison of human and LLM benefit from decomposition;
- no study judging a decomposition step by the verification effort it saves.

Two independent searches finding nothing makes the absence more credible. It
does not make the question less important. These are the gaps the trials would be
first to fill (§18).

## 7. Finding the next entanglement

### 7.1 One signature across notations (A; Moderate)

Every design-time method A found marks entanglement as **one element answering
to more than one master**:

- a changeable decision known to two modules (Parnas 1972);
- a uses-cycle (Parnas 1979);
- a responsibility in two modules or none (Parnas et al. 1985; R);
- an overloaded concept (Jackson 2015);
- unrelated change scenarios landing on one component (Kazman et al. 1996; R);
- a coupled block in a DSM (Steward, via de Weck 2012);
- one term with two meanings (Brandolini 2009);
- a change mapping to no single axis of volatility (Löwy 2019);
- high integration strength across distance (Khononov).

Most are advocacy (A), and nearly all documented use is by the method's authors.
**Survey inference in A:** this common signature is a candidate definition of
the loop's unit of work. It commits to no notion of component. B's phrasing,
"changing or checking X requires knowing/coordinating Y because of Z", is the
same signature written as a record, with a concrete trace or scenario attached.
**The two combine into one entry form:** the element, its two or more masters,
and the trace that shows it.

**The signal exists only in a candidate design (A; Low).** Alexander abandoned
deriving form from a requirements graph, and a replication "also failed"
(Gabriel 2023; R). Steadman: a misfit can be judged only against an imagined
form (A). B reaches the brief case differently: "Treat candidate boundaries and
change scenarios as hypotheses", using probes whose importance is "assumed".
Both conclude that a loop from a brief starts from a proposed decomposition.

### 7.2 Locators and their limits (A, with B; Moderate)

Three families of code locator exist: structure (cycles, levelisation, rule
violations), history (change coupling, hotspots) and combined (architecture
roots). **All three over-report.** 63.1% of hard-severity smells were judged false
positives in one library, including deliberate facades and framework-mandated
interfaces (Dinu et al. 2026; X). Intentional cycles cannot be told from
accidental ones (Sas & Avgeriou 2023; M). Logical coupling suited modularisation
in "about 180 pairs" of 1.78 million (Bavota et al. 2013; M). Rankings that use
past effort are validated by construction (Xiao et al. 2016). B's Tornhill case
shows the working use: history narrows where to *inspect*, and source reasoning
finds the cause (control coupling, mocks tied to implementation details).

**Agents triage well and select poorly.** Agents filtered detector false
positives near expert level (κ up to 0.94; Dinu et al. 2026; X). Unprompted,
they select local, cosmetic targets (Horikawa et al. 2025; M). Given element
names, an LLM grouped by functional intuition away from the structural optimum
(Jiang & Luo 2026; X, both surveys). Prompted only to split, LLM-proposed
contexts came out finer than experts found practical (Eisenreich et al. 2026; R).
**Hypothesis (A):** supply the goal, let the agent triage candidates, and make
merge a legal move.

### 7.3 Search for omissions (A; Low)

Across 18 ATAM evaluations, "twice as many risk themes are risks of "omission" as
are risks of "commission"", and evaluators looked in their own areas of
expertise (Bass et al. 2006; M, SEI on its own method). B's Wargame case found a
neglected parameter-file management problem, which is an omission (Jones &
Lattanze 2001 [A]; R). **The selection step must ask which decision, owner or
contract is missing, not only which elements are tangled.** Unassigned state
ownership and an unspecified failure contract are the canonical examples.

### 7.4 The combined selection step

**Survey inference in both, merged by the combiner:**

1. **Bound the pass by a goal.** Examples are a change to make easy, a part to
   isolate, a property to check separately, or a component the brief says must
   be replaceable. From a brief, the goal comes from the brief's stated likely
   changes and properties, with its assumed importance recorded (B).
2. **Collect candidates** from the goal's blockers (Mikado, Feathers), from
   locators filtered for intentional design, and from an explicit omission
   search.
3. **Write each candidate as a record**: the element, its masters, and a trace
   or scenario (B's form, A's signature).
4. **Order candidates within the goal** by consequence for required behaviour,
   expected recurrence, breadth of knowledge required, and blocking uncertainty
   (B), with effort recorded separately. Where they apply, the two mechanical
   rules break ties: DSM coupled blocks and minimal cycle-breaking sets (A).
5. **Record which rule chose the target** (A §12.4).

## 8. Generating and comparing alternatives

### 8.1 The default is one option (A; Moderate)

In interviews, designers mostly evaluated a single option, less so the more
structured the decision (Zannier et al. 2007; M). 46% searched for alternatives
once they had a suitable solution in mind (van Heesch & Avgeriou 2011; M,
self-report). One design team fixed a concept at minute eight and kept it for
42 minutes (Tang et al. 2010; M). An example design was copied even in features
the designers were told to avoid (Jansson & Smith 1991; X). Faculty showed
fixation they only partly perceived (Linsey et al. 2010; X, abstract).
Labelling a brief's items "requirements" produced exactly one concept from all 42
participants (Mohanani et al. 2014; X). **The documented triggers for an
alternative** are a negative review, implementation failure, an ill-structured
problem and expressed uncertainty. The alternatives from review meetings went
unrecorded (d'Astous et al. 2004; M).

### 8.2 Forcing devices that worked (A; Moderate)

The effective interventions were **cheap devices at fixed points**:

- parallel rather than serial prototypes before feedback (Dow et al. 2010, 2011;
  X);
- judging a design beside alternatives (Tohidi et al. 2006; Hsee 1996; X);
- reminder cards at scheduled moments (Tang et al. 2018; X);
- the scheduled question "Is this the only option?" (Razavian et al. 2016; X);
- listing several solutions and a drawback of each (Borowa et al. 2025; X).

Instructions alone decayed: unscheduled cards went unplayed, and gains stopped
unless reflection was internalised. Most studies use students or small samples,
measure proxies, and several are by the method's authors. **No study tests
whether comparing alternatives makes a software design more decomposable**
(A; B's search found the same silence).

### 8.3 Deciding among alternatives (both; Moderate)

- **Separate mandatory criteria from preferences, record rejected options, and
  ask whether uncertainty could change the ranking** (NASA §6.8 [N]; A,
  institutional guidance; B only). Closely ranked options may stay together in
  the recommendation. Scales and weights need operational meanings. B warns this
  is "not evidence that a weighted score measures decomposability".
- **Keep the nondominated set visible** when objectives conflict (Harman & Tratt
  2007 [H]; X, B only). A front over sampled designs is not global optimality or
  equivalence.
- **Narrow in rounds and allow hybrids.** Pugh's matrix "rarely reduces the set
  to a single alternative" on its first run, and one chosen concept "emerged as a
  hybrid of two others" (Frey et al. 2007; T plus a case; A only). Set-based
  design narrows sets by intersection (Sobek; both, correlated).
- **Proportionate rationale.** QOC helped open design spaces and distracted in
  constrained ones (B [Q]). Argumentation records have little independent
  evidence of benefit beyond revisiting decisions (A: Buckingham Shum & Hammond
  1994; Burge 2008). ADRs are usually written once, and the most-used template has
  no alternatives section (Buchgeher et al. 2023; M; A only).
- **Evaluation methods locate; they do not generate.** ATAM does not offer
  mitigations. Eight of more than 50 industrial evaluations produced findings
  never acted on (Knodel & Naab 2014; R; A only).

### 8.4 LLM alternatives: cheap, similar, and badly judged (A; Moderate)

Repeated sampling gave "highly similar, yet incorrect generations", and search
gains tracked induced diversity (Wang et al. 2024; X). 4,000 generated ideas held
200 non-duplicates, and the best LLM ranker scored near chance (Si et al. 2024;
X). AI assistance narrowed human ideation (Wadinambiarachchi et al. 2024;
Anderson et al. 2024; X). A separate monitoring agent widened a fixated
generate–verify loop (Xu et al. 2026b; X, one problem). A tool that surfaced
implicit decisions overloaded its users (Zamfirescu-Pereira et al. 2025; M).
LLM rationale recorders turned tentative discussion into decisions (Costa da
Silva & Gama 2026; R). B adds the hypothesis that cheap agent options may be
"redundant ... or weak rationale", and proposes measuring distinct candidates
and evidence quality *per unit of total review effort*.

### 8.5 The combined generation step

**Survey inference in both, merged:**

- Generate **at least two materially different** candidates (§5.4, §6.4), drawn
  from **distinct framings**. `codebase-design`'s priorities (common caller,
  minimal obligations, actual variation, required test seam) are one ready set of
  framings. B's move families (change ownership, change representation, remove a
  protocol, combine responsibilities that share an invariant) are another.
- Include **merge** and **leave as is** (A; B's "Include a case where
  consolidation wins").
- For each candidate, sketch **one normal and one failing composition**, list
  the **new caller obligations**, and name **the cheapest observation likely to
  change the preference** (B; consistent with `codebase-design` steps 3 and 5).
- **Compare side by side** in one table, with a judge that did not generate the
  candidates (A). Show the human a small, deliberately different set with the
  comparison tabulated (A's agent lens).
- **Keep two uncertainties apart**: what the user needs, and whether a design can
  deliver it. An infeasibility finding may *motivate* a proposed requirement
  change; it never authorises one (B, consistent with the root brief).
- **Record each rejected option with its reason and reopen condition**, so a
  later iteration can tell new information from a return to a known loser (B).
  Revisiting is the one documented benefit of rationale records (A).

## 9. Judging an iteration

### 9.1 Two verdicts (A; B consistent)

Opdyke's thesis separates **behaviour preservation**, which can be argued from
preconditions, from **improvement**: "applying arbitrary refactorings to a
program is more likely to corrupt the design rather than improve it, even though
the behavior of the program is preserved" (Opdyke 1992; T). B's acceptance record
puts *required behaviour* and the design dimensions in separate rows and says
they are "accounting categories, not an instruction to sum incomparable values".
**Moderate.** A step can pass one verdict and fail the other, and the record
keeps both.

### 9.2 Both verdicts are weak where decomposition acts (A; Moderate)

- **Behaviour.** Only 22% of refactored methods and fields were covered by
  regression tests, yet refactorings were involved in almost half of the failed
  tests (Rachatasumrit & Kim 2012; M). Differential test generators compare
  methods with matching signatures (Soares et al. 2013), and a decomposition step
  is the step that changes signatures (A's inference). Refactoring-induced bugs
  arrive "at least seven further changes" later (Ferreira et al. 2025; M). LLM
  oracles err towards "preserved" (Gheyi et al. 2026; X). B's RefactorAssist
  counts compilation plus selected tests as "correct", "not semantic
  equivalence".
- **Improvement.** Steps labelled as refactoring often do not measure as
  improvements (Stroggylos & Spinellis 2007; Bavota et al. 2015; Tufano et al.
  2017; M). Commits stating a quality intent mostly do (AlOmar et al. 2019; M);
  the difference tracks sampling. Per-class measures cannot see a move between
  classes (Sellitto et al. 2022; M).

**Consequence for the loop.** *Tests still pass* is necessary and weak. The
behaviour verdict needs checks aimed at the moved elements and the redrawn
interface, and it stays provisional for several later changes. The improvement
verdict needs a multi-unit measure, taken at the end of a declared iteration.

### 9.3 The merged acceptance record

This merges B's acceptance record with A's obligation ledger (§3.4, §12.2). Rows
are B's. The *where did it go* column is A's question, applicable under every view
of complexity. It is **survey inference in both**, not a validated instrument.

| Dimension | Evidence to retain | Where the obligation went (A) | What would defeat the claimed improvement (B) |
|---|---|---|---|
| Required behaviour | Normal, boundary and failure scenarios; compatibility constraints; evidence scope; checks aimed at moved elements | Obligations that disappeared must be shown not required | A guarantee was weakened, omitted or silently treated as unnecessary |
| Knowledge locality | Decisions hidden by each interface; actual caller knowledge; a representative change's impact | Into callers, configuration or orchestration | The same knowledge is repeated in callers, configuration or orchestration |
| State and coordination | Owners, permitted transitions, ordering, retries, consistency, lifetime obligations | Into the composition or the network | Local simplicity requires a larger or less explicit global protocol |
| Composition cost | A complete execution and failure path; integration setup; runtime and resource cost | Into operations, deployment, dependency management | The component works only under unstated cross-component assumptions |
| Verification and explanation | Properties checked, assumptions left open, model boundary, explanation to a fresh reader | Into the verifier or the reader | A smaller model or shorter explanation omits a difficult obligation |
| Transition, where applicable | Behaviour of intermediate states; compatibility; rollback and roll-forward | Into the migration | Only the final picture is coherent |
| Structure and delivery, both (A, from Mozilla) | A structural measure and a delivery judgement for the same iteration | — | Either judge is allowed to stand for the other |

The last row is A's addition. Mozilla's 1998 re-architecture cut propagation
cost from 17.35% to 2.78% (MacCormack et al. 2006; M). From inside, it "constituted
an almost-total rewrite ... throwing us back six to ten months" (Zawinski 1999; R).
Both judges were right about the same iteration.

### 9.4 A two-sided test for going too far (A; Moderate, contested)

A one-sided rule (*split when X*) cannot judge a loop, because the loop keeps
satisfying it. The candidate two-sided tests are:

- **conjoined units**: "in order to understand how one of them works internally,
  you also need to read the code of the other" (Ousterhout, in Ousterhout &
  Martin 2024–2025; A);
- interface complexity approaching what the unit hides (Ousterhout 2021; A);
- **co-change, co-release, co-scaling, a shared security domain or one owning
  team** among the parts (Vogels 2023; Heath & Patel 2020; Box 2020; §13.2).

Martin's counter-position is reversibility: err towards decomposition, because
over-splits "can always be inlined" (A). The debate is over weighting, not over
principle. B's version is to include a case where consolidation wins among the
trial probes, and to name at least one removed coupling per accepted iteration
tied to a required scenario.

### 9.5 Who judges (both; High on the principle)

- **Designers confirm their own designs.** An architect asked for change scenarios
  produced ones "he had already anticipated" (Lassing et al. 2002; R). Engineers
  predict "only half of the necessary changes" in impact analysis (Lindvall &
  Sandahl 1998, via Bengtsson et al. 2004).
- **Model judges prefer their own outputs** and drift from true quality as
  iteration continues (Panickssery et al. 2024; Xu et al. 2024; Pan et al. 2024a;
  X).
- B reaches the same principle through different sources: "“Sufficient” needs a
  scenario and scope, not an agent's unqualified satisfaction", and agents should
  be tested on revising a counterproductive shared rule when composition evidence
  contradicts it.

**High** that the proposer cannot be the only judge. §6.2 limits what an external
judge buys.

## 10. Loop structures

### 10.1 Loops the sources state (A, with B's additions)

A tabulates 23 stated loops (A §8.1). B adds none that A lacks; it reads four of
them (spiral, set-based, Pareto search, bounded agent search) and adds
ADD 3.0's iterated decisions (overview only). The table below keeps each loop's
exit, because **the exit is the property the method most needs, and most loops
lack one that is a fact about the design.**

| Loop | Exit | Evidence | What it contributes |
|---|---|---|---|
| Iterative enhancement (Basili & Turner 1975) | Control list empty; patches live one or two iterations | R, one compiler | Analyse the *whole* partial implementation each round; modifications should get easier |
| Mikado (Ellnestam & Brolund 2014) | Goal met | A | Attempt naively, record prerequisites, **revert**, work from the leaves |
| Legacy change (Feathers 2002) | The change is made | A | Seams first; cover before changing |
| Spiral (Boehm 1988, 2000; both surveys) | Hypothesis fails, delivery, or anchor-point gate | R, author | Alternatives inside each cycle; effort proportional to risk; stop at minimum risk exposure |
| Attribute-driven design (Wojcik 2006; ADD 3.0 overview in B) | All architecturally significant requirements met | A | Choose the next element by risk and dependencies; pattern × driver matrix |
| Issue-based argumentation (Kunz & Rittel 1970) | Per issue: settled, sent back, spawns an issue, or denied | A | Explicit per-issue exits; frustrating in practice |
| Controlled convergence (Pugh; Frey et al. 2007) | One concept | T plus one case | Repeated runs; **hybridise** |
| Set-based design (Sobek; both) | Feasible sets intersect | R | Eliminate with evidence before selecting |
| Stepwise move recommendation (Tsantalis & Chatzigeorgiou 2009) | No candidate improves the score | X, authors | **Apply each move virtually** and score; designer veto |
| Pareto refactoring search (Harman & Tratt 2007; B) | Search budget | X | Keep the nondominated set visible |
| Interface convergence (Appel et al. 2017) | Spec implementable *and* useful | A | **Two-sided interface check** |
| Proof development (Woos et al. 2016) | Proofs done | R | Rework dominates until definitions are hidden |
| Layering campaign (Kim et al. 2014) | Campaign goal | M | Fixed layer map, commit gates; measured displacement |
| Constraint remodularisation (Hall et al. 2018) | User accepts | X, authors | Human marks must-be-together and must-be-apart |
| Repo0 (Chen et al. 2026a) | "no eligible split or merge actions" | X, authors | Threshold-gated split *and* merge |
| Smell-repair harness (Dinu et al. 2026) | Done, Accepted or Need More Work, each with baseline, final metric and rationale | X, authors | Status protocol with evidence |
| Long-running harness (Young 2025) | Every feature on an immutable list passes | R, vendor | External state the agent cannot edit |
| Planner, workers, judge (Lin 2026) | A judge decides continuation; fresh restarts | R, vendor | Separate judge, fresh context |
| Evaluator–optimiser (Anthropic 2024; Madaan 2023) | Evaluator satisfied or cap | A; X | Separate evaluation call; drifts when self-judged |
| DSM agent search (Jiang & Luo 2026; both) | 30-iteration cap | X | External validation, ranked prior candidates retained |
| Repair loop (Kiecker 2026; RefactorAssist 2026; B) | Tests pass or repair cap | X | Budget as an explicit variable; early gains |
| Grove pass series (A §10.1) | A fact checkable at pass end; a numeric cap; stop and say so | R, one repository | Declared repetition, separate from correction runs |

Also in A's table: Coplien's fundamental process, Alexander's unfolding, Mens &
Tourwé's refactoring process and Wirth's stepwise refinement. None states an exit.

**Across the table (A; the combiner concurs):**

- Few loops state an exit that is a fact about the design. The goal-bound,
  list-bound and two-sided-interface loops do.
- **Undo is a first-class step** in the loops practitioners report: Mikado,
  Coplien, Wirth, smell repair, Gilb's "retreat" rule.
- Alternatives inside the step are rare: spiral, ADD, IBIS, Pugh, set-based
  design, virtual application.
- The agent loops that worked had **external state and an external judge**.

### 10.2 B's three candidate loops

B proposes three loop shapes as **new combinations, not published methods**. They
are the method design's natural *modes*:

| Candidate | Use when | Progress | Principal risk |
|---|---|---|---|
| **Risk-led redesign**: blocking scenario → entanglement → different moves → discriminating experiment → recompose and reassess | Uncertainty dominates | Resolved uncertainty plus a better-supported composition | Choosing only easy-to-test concerns |
| **Set-based redesign**: several feasible arrangements → probe constraints → eliminate with evidence → select | Early commitment is costly | Informative elimination | Expensive or superficial alternatives |
| **Bounded candidate search**: preserve incumbent → generate → check externally → retain useful candidates → repeat under a budget | Executable or modelled checks exist | Validated improvement under those checks | Optimising the checked proxy |

### 10.3 The combined candidate loop

This merges A's §8.2 with B's candidates and minimal iteration record. **It is
survey inference in both, merged by the combiner. No source states it or tests
it. Its agreement between the surveys is Commissioned (§6.3).**

0. **Declare the pass** before the first iteration: the goal and the required
   scenarios; the mode (risk-led, set-based or bounded search); an exit checkable
   from outside the session; a cap; what happens at the cap (stop and say so);
   the behaviour obligations; and **the iteration boundary** (§6.4). *Guards
   against:* endless optimisation; stops the agent decides for itself;
   after-the-fact iteration boundaries.
1. **Select** the next entanglement as in §7.4. *Guards against:* detector
   noise; cosmetic targets; missed omissions.
2. **Generate** at least two materially different candidates as in §8.5,
   including merge and leave as is. *Guards against:* fixation; LLM sameness;
   split-only prompts.
3. **Compare** side by side against the acceptance record's rows (§9.3), using a
   judge that did not generate the candidates, and run **the cheapest
   discriminating observation** (B) when the preference is close. *Guards
   against:* displaced complexity; self-preference.
4. **Apply** as a behaviour-preserving step or as a declared behaviour change,
   never both at once (A: Ferreira et al. 2018; M). Choosing and executing may
   be separate roles (A: Liu et al. 2024; X).
5. **Judge** with both verdicts at the declared iteration boundary (§9). Apply
   tripwires (§11).
6. **Keep or undo, and record.** Revert if either verdict fails. Record the
   rejected options with reasons and reopen conditions, and write **the specific
   doubt for the next iteration** (A §10.3: the aimed handoff).
7. **Continue, reframe or stop** by §12. Keep the best validated candidate apart
   from the latest. Under an implementation, every kept state must be acceptable
   as a final state (A §6.5).

**A minimal iteration record** (B's fields, with A's additions in italics):

- the required scenario;
- the entanglement and its evidence, *and which selection rule chose it*;
- the options, with the responsibilities and contracts they change;
- the reason for the choice;
- before-and-after component and composition evidence, *as two verdicts*;
- the costs introduced, *as an obligation ledger*;
- *kept or reverted*;
- the continue, reframe or stop reason.

A says the record should be written when each step settles, and its required
fields checked mechanically, because "A recording obligation with no instrument
behind it decays" (A §12.3).

## 11. Progress signals

The union of A's §9.1 and B's continue decisions. **Kind** says who produces the
reading: *automated* (a tool computes it), *measured* (a count or time recorded in
the process) or *judged* (a human or model decides).

| Signal | Kind | Conditions of use | Failure modes | Evidence | Confidence |
|---|---|---|---|---|---|
| **Modifications get easier**: the next change needs a smaller edit than the last | measured | A stream of real or scripted changes | Felt difficulty is human; for agents use edit size, files touched, failed attempts | R, one project (Basili & Turner) | Low |
| **The declared target change is now easy** | measured or judged | A named target | "Easy" unmeasured; target chosen to suit | A (Beck, via Fowler) | Low |
| **Change locality**: units touched per change or scenario | automated | History or independent scripted scenarios | Designer-chosen scenarios confirm the design | R, M (Müller; Fritzsch et al.; Bengtsson et al.) | Moderate |
| **Co-change** of two units, as a merge trigger | automated | History | Sparse in young code | R, M (Heath & Patel; Bavota et al.) | Moderate |
| **Separate operability**: a part builds, boots, runs its tests or verifies alone | automated | A harness per part | Met by stubbing obligations away | R (both surveys through McGibbon & Salzberg; A adds others) | Moderate |
| **Interface checked from both sides**, provider and client | automated or judged | Specifications and a client | Over-fitting to one client | A (Appel et al.) | Low |
| **Shared invariants have stopped changing** | measured | Written invariants | Freezing too early | R (Andronick et al.) | Low |
| **A named entanglement shrank**, with required scenarios still credible and the next move naming a remaining problem | judged | Comparable before-and-after evidence | Churn masquerading as progress | Survey inference in B, from [A], [F] | Low |
| **Resolved uncertainty**: an experiment settled a question that could change the choice | judged | A recorded decision question | Choosing only easy-to-test concerns | A (NASA; Boehm), survey inference in B | Low |
| **Net named flaw instances fall**: removed minus introduced | automated | A detector with false-positive triage | Detector false positives; moved rather than removed | R, X (Nayebi et al.; Dinu et al.) | Moderate |
| **Reversal count** in the iteration log | measured | An iteration log with a baseline | Healthy loops also undo | M (Chattopadhyay et al.) | Low |
| **Tripwires**, to reject not to target: singleton units, per-unit overhead, cycles, rising unit count with rising average complexity | automated | A dependency graph | Becoming a target | X, M, R (both surveys) | High on the failure they guard against |
| *Not usable as progress:* percent complete, self-reported completeness, violation or rule counts, refactoring volume, global modularity averages, the agent's own "improved", module or file counts | — | — | All documented to mislead | A §4.3, §6.3, §7.2; B on counts | Moderate; the case evidence is partly correlated (§6.1) |

**The pattern (A, which B's rows fit):** signals that measure **the cost of the
next change or check** held up. Signals that measure **structure or activity**
misled. Both surveys' agent evidence adds that activity is cheap for an agent, so
activity signals mislead further: "The number of refactorings in an agent pull
request should therefore not be treated as evidence of meaningful design
improvement" (Ottenhof et al. 2026; M). B: generated churn "may inflate history
without corresponding design work".

## 12. Stopping criteria

| Criterion | Conditions of use | Failure modes | Evidence | Confidence |
|---|---|---|---|---|
| **Goal met**, checkable from outside | A goal a check can decide | Goal chosen to be easy | A (Mikado; preparatory refactoring) | Low |
| **Declared list empty** | A list the loop cannot edit | Loop edits or oversells the list | R (Basili & Turner; Young 2025) | Low |
| **Accept a sufficient design**: the declared purpose is met, and residual obligations and accepted costs are explicit | A declared purpose with scenarios and scope | "Sufficient" as the agent's unqualified satisfaction | R (Boehm), survey inference in B | Correlated |
| **No eligible action** under explicit thresholds | Thresholds with a floor on splitting | Thresholds tuned to a benchmark | X, method authors (Repo0) | Low |
| **Step bounded by disruption** | A disruption measure and a budget | Arbitrary budget | M, T (Paixao et al.; Ibrahim 2026) | Low |
| **Saturation**: new independent scenarios stop changing the design | A scenario source independent of the designer | Designer-chosen scenarios confirm | R (SAAM; ALMA) | Low |
| **Close alternatives, information exhausted**: no feasible experiment would reverse the preference | A recorded decision question | Not proof no better design exists | A (NASA), X (Harman & Tratt), via B | Low |
| **Reject a direction**: evidence defeats an option's required behaviour or reason for existing | A recorded reason and reopen condition | Silently changing the requested system | R (Boehm; Sobek), via B | Low |
| **Plateau or cycle → reframe or escalate**, not success | A declared observation; a record of past arrangements | A poor representation read as an optimum | Survey inference in B; A's CRITIC fixed point (X) | Low |
| **Cap with escalation**, fixed before the loop | Always | Reaching the cap disguised as success | R (Grove §10.1); widely used; X (Kiecker on budgets) | High that a cap is needed; its value is untested |
| **External judge decides continuation**, fresh restarts | A judge separate from the workers | The judge shares context with the author, or is gamed (§6.2) | R, vendor (Lin 2026) | Low |
| **Select the best iterate**, not the last | All iterates kept and comparable | Needs a comparison judge | X (Snell et al.; Shrivastava 2026); B | Moderate |
| *Not usable alone:* the model's judgement that it cannot improve further, a review that found nothing, a metric plateau, passing tests | — | Fires early, never fires, or is gamed | A §7.2, §10.2; B | Moderate |

**The corpus's own evidence against *review found nothing* (A; checked by the
combiner).** Across nine review chains, "**no review came back empty, at any
point**", and "Nine chains and three channels **cannot separate flat from
falling**" (`docs/review-yield.md`). An exit conditioned on an empty review would
never have fired. This is one repository and one operator (A §10.5).

**The combined stopping rule (survey inference in both; untested).** It has
three parts:

1. an **exit that is a fact about the design's use**: the goal is met, the
   declared list is empty, the part runs or verifies alone;
2. a **bound fixed in advance** on iterations, disruption or budget;
3. an **honest report at the bound**: budget exhaustion is termination, not
   success. The report names the best validated candidate and the unresolved
   questions.

Around the three sit two other exits. **Plateaus and cycles trigger reframing or
escalation.** Under an implementation, the rule is stated per campaign, not per
system, because the existing-system loop has no natural end (A §5.3).

**Setting the bound.** The agent evidence says most gain comes in the first two
to four rounds of *bounded, oracle-checked* tasks (§4.4). **No evidence says how
many design iterations a decomposition pass needs.** B warns against inventing "a
universal “three passes” rule"; A lists the bound for design work as a question
for the trials. The Grove feedback-edge ADR's position fits both: the bound is "a
judgement fixed in advance and not derived", and it is stated before the loop
starts.

## 13. From a brief and under an implementation

### 13.1 What changes in each step (A, with B's input conditions)

| Step | From a brief | Existing design without reliable execution (B) | Under a working implementation |
|---|---|---|---|
| Find | Only in a candidate design; probes from likely changes, requirement interactions, overloaded concepts; no history | Challenge its assumptions and interfaces; behavioural examples are proposed, not observed | History-based locators with their false positives; select by the change needed |
| Generate | Cheap to draw and discard; fixation persists | As from a brief, with the initial design preserved | Include keeping the current design; owners of the system are more biased (Borowa et al. 2025) |
| Judge behaviour | Against the brief's scenarios and properties | Against proposed examples, marked as such | Tests, differential comparison, characterisation; separate required contracts from incidental behaviour |
| Judge improvement | Scenario replay; parts verify alone | Show which revision made separation possible | Change locality and separate operability on the code; flaw instances rather than global scores |
| Stop | The goal comes from the brief; where requirements co-evolve, stopping is decided outside the loop | Preserve the initial design and each revision | Every kept state is a possible final state; no natural end |

### 13.2 What the case record says (A; B's cases included)

A tabulates 18 programmes. B's Shopify and Segment are among them.

- **Fine splits are merged or regrouped again, for recurring reasons**: the parts
  always release together, scale alike, share a security domain, co-change, or
  are run by one team. The sources are Vogels 2023 (A), Istio's audit (Box 2020;
  R), Monzo's co-change rule (Heath & Patel 2020; R), and Segment, InVision and
  Uber.
- **Several reversals changed deployment and kept the logical decomposition**:
  Prime Video, and Istio's "logical separation". Segment is the counter-case that
  merged code, repositories and dependency versions and gave up crash isolation
  (§5.1).
- **The first cut often imported an assumption from another context**: Istio's
  operators, InVision's organisation chart, Twitter's "core nouns".
- **Triggers** were a process measurement traced to a cause, a scaling symptom of
  the previous iteration, growth thresholds, or a failed attempt to isolate
  something. Only the last is a decomposition signal (A's inference).
- **Programmes stopped** at a milestone defined in advance (Khan Academy,
  Kubernetes), for headcount (Carbon Health), by leaving stable code alone
  (SoundCloud), by deferral to cheaper work (Firefox), or never (Uber, LLVM). "all
  large architecture changes end up in an incomplete state", so choose the most
  useful intermediate state (Müller 2020; R; both surveys).

**Combiner caution:** §6.5's publication bias applies. The reasons for reversal
transfer better than its frequency.

### 13.3 The rewrite hypothesis, in its combined form

- **Cost terms (B's decomposition, adopted):** discover the required behaviour;
  produce the alternative; establish the required equivalence; move state and
  users. Report them separately. Do not assume small agent edits are cheaper than
  regenerating a bounded component behind an explicit contract (B).
- **Whole system against bounded component** (both). They have different state,
  external-dependency and transition boundaries.
- **What the evidence supports (A, reconciled in §5.5):** replacement of a small
  unit, or of a system with a strong behavioural oracle. With an explicit
  contract and a working reference, the discovery term is already paid. Without
  an oracle, rewrites and ports "created wrong abstractions" (Chedeau 2026; R).
  Revise when close, resample when not (Snell et al. 2024; X). Up-front sample
  diversity beat repair diversity (Olausson et al. 2024; X, single functions).
- **What limits it:** discovery of required behaviour, which near-free coding and
  near-free equivalence checking both leave standing. A differential oracle
  covers observed inputs, not required ones (B).
- **Grade: Hypothesis.** It is supported for bounded units with an explicit
  contract or strong oracle. It is untested for multi-module targets, and no
  controlled comparison exists (both).

### 13.4 Early commitment against deferral (A; Low)

Fowler's "monolith first" and Tilkov's "Don't start with a monolith" are both
advocacy resting on anecdote. **A's inference, which the combiner endorses as the
method's default:** commit to *logical* boundaries early, defer *deployment*
boundaries, and reach an executable skeleton early enough to test the
boundaries. Brief-derived decompositions cut 17–32% of the real dependencies in
two systems (Silva et al. 2026; X).

## 14. AI-assisted iteration: evidence and hypotheses

### 14.1 What is documented

- **Loops follow their judge** (§4.4, §6.2). Self-correction without external
  feedback degrades. Locating the error, not fixing it, is the weak step (Tyen et
  al. 2024; X). Revisions undo correct work, so select the best iterate.
- **Loops fail in repeatable ways** (A §7.2). These are self-judgement drift,
  flips under unsupported critique (46% on "Are you sure?"; Laban et al. 2024),
  optimising the visible check, premature completion claims, structural erosion
  under passing tests (77% of trajectories; Orlanski et al. 2026), and long runs
  that mostly fail. **Moderate**: many independent X studies, most on small
  tasks. B's readability oscillation [R] and incomplete repair [I] are
  consistent.
- **Agents on design moves** (A §7.3). They execute named moves well and choose
  them poorly: CodeTaste below 8% alignment with human choices. Their real
  refactorings are mostly cosmetic. They default to monoliths when unguided. Free
  restructuring over-fragments, and threshold-gated split and merge converged in
  one method study (Repo0). Self-iteration on an architecture document added
  nothing over a single shot, and a different reviewer helped (Kanamarlapudi &
  Praveen 2026; X, LLM-judged). **Moderate**, A only.
- **Stopping in practice** (A §7.4). Every agent stop reported to work used a
  signal the agent could not write, or a bound fixed in advance. **Moderate**,
  subject to §6.2.
- **Separable verification let long agent runs scale** (A §7.5). Parallel agents
  stalled on one indivisible bug until an oracle split the work (Carlini 2026). A
  port converged once anchored on a differential oracle (Chedeau 2026). Planners
  split work into non-overlapping chunks (Lin 2026). **Low**: R-level, mostly
  vendors, plus Kamoi et al.'s review that decomposable responses are among the
  few tasks where verification is easier than generation.

### 14.2 Human-era premises, and how agents may change them

The union of both surveys' lens tables. Every row is a **Hypothesis** unless
marked.

| Premise | Possible agent difference | Discriminating trial | Source |
|---|---|---|---|
| Tools mostly confirm what experienced teams know | An agent lacks tacit knowledge, so explicit locators matter more | Compare agent selection with and without locators | A |
| Refactoring is costly, so work the top few items | Cheap code makes more of a list affordable; false positives still argue against working a list item by item | — | A |
| Source edits proxy effort | Generated churn inflates history | History-only selection against scenario-based diagnosis, with bot activity classified | B |
| Comparing options is laborious, so designers satisfice | Labour falls; sameness does not (**Evidence**, §8.4) | Distinct candidates and evidence quality per unit of review effort | Both |
| Attachment biases comparison | Self-preference in model judges (**Evidence**) | Judge separation | A |
| Conventions spread slowly through adoption | A shared instruction spreads at once, bad ones included | Does an agent revise a counterproductive rule when composition evidence contradicts it? | B |
| Readers pay for conjoined units in working memory | Reading cost may fall; the entanglement still has to be reasoned about and verified | Treat the conjoined-unit test as structural | A |
| Stopping comes from fatigue or budget | Agents do not tire, so an external rule is more necessary | Compare stopping rules (§17) | A |
| Disruption is costly because people relearn layouts | Agents re-read each session; review cost, merge conflicts and ownership remain | Compare disruption bounds | A |
| Local comprehension improves as knowledge is reduced | Smaller contexts help; assembling many contracts may offset it | Vary component size while measuring caller assumptions and recomposition correctness | B |
| Design effort is justified by later savings | Cheap generation, and possibly cheap equivalence, changes the preferred move | The replacement-versus-incremental comparison under separate cost terms | Both |
| Boundaries in a monolith erode without enforcement | Agents keep soft boundaries no better, perhaps worse; enforced rules are the loop's memory | Enforced against advisory boundaries across iterations | A |

### 14.3 The human's central claim, graded in parts

| Part | Grade | Basis |
|---|---|---|
| Agents do better on bounded, contracted units | **Evidence, limited** | A: Adnan et al. 2026; Borg et al. 2026 (vendor-affiliated) |
| Agents *produce* decomposed designs unprompted | **Evidence against** | A: Hu et al. 2026; Canedo 2026; Zhu et al. 2026 |
| Finer is better for agents | **Evidence against, when unguided** | A: Chen et al. 2026a; Kang et al. 2024. B: fixed-graph DSM search does not manipulate reasoning boundaries |
| Separable verification makes agent loops converge | **Evidence, R-level** | A §7.5; consistent with §4.4 |
| "Even more" than for humans | **Hypothesis** | Neither survey found a matched comparison. Both advocacy sources separate small *modules* from small *deployment units* (A §6.7) |
| Lower formal-verification cost | **Hypothesis** | Needs matched properties and assumptions (B); see the `compositional-reasoning` combination §9 |

**Combiner note.** Both surveys independently point the trials at the same
measurable: **per-component checkability**, not module count. A reaches it from
the separable-verification reports. B reaches it by requiring that component
size be varied "while measuring caller assumptions and recomposition
correctness". The agreement comes through different routes, though it is survey
inference in both.

## 15. The existing skill corpus as prior work

- **`codebase-design`** supplies per-step content. That is obligations, a
  representative path, ownership, design it twice with four named framings, a
  counterexample and reversal evidence, caller burden kept apart from
  entanglement, and a caution about counts. It stops per task (§5.6). **Missing
  for iteration:** selection of the next target, a separate judge, two separate
  verdicts, a bound, and design-level exits (A). Also, a statement that
  "smallest coherent change" does not exclude bounded replacement behind a
  preserved contract (B).
- **`grove-design`** defines artifacts and defers interface reasoning to
  `codebase-design`. It has no loop, alternatives rule or stopping rule (both
  surveys).
- **Grove's pass series and feedback bound** supply loop control: declared steps,
  an exit checkable at pass end, a numeric cap, stop and say so, and a bound
  "fixed in advance and not derived" (A §10.1). `grove-design` does not reference
  them (A).
- **`simplify-project`** supplies the behaviour verdict in usable form: a
  preservation ledger before editing, and the rule that "only a before/after
  comparison supports an equivalence claim" (A).
- **The corpus's aimed handoff.** "What a review chain bought here was the
  handoff, not the head count" (A §10.3, from `docs/candidate-lessons.md`). The
  value carried between iterations was a written, specific doubt plus an
  instrument to check it.
- **The corpus's one LLM-iterated decomposition** (A §10.4). The largest
  simplifications were **ownership moves to an external party**: the VCS owns the
  transaction, and the methodology became a plugin. The closing judgement was
  made against criteria written before the work and allowed to fail. It is one
  case, and the record does not show alternatives generated at the start.

**Combined assessment (Commissioned).** The corpus has loop control and per-step
content, unconnected. The method's new work is connecting them: next-target
selection (§7.4), forced difference (§8.5), a two-verdict acceptance record the
proposer does not solely judge (§9), and design-level exits (§12). B says this
should fit the existing evidence format "without inventing a competing status
artifact". That agrees with Grove's constraint against status files.

## 16. Walk-away checks

Both surveys ran the check. They agree that design-process methods (spiral, ATAM,
NASA trade studies, ADD, QOC, set-based design, Mikado, ADRs, Grove's pass series)
leave plain documents that stay legible, and that **a tacit or unsaved record does
not**. Examples are an unphotographed Event Storming wall, CRC cards "out of
context", and B's "unsaved workshop". The tool-locked items are scores and search
engines: Titan and DV8, Arcan, CodeScene's Code Health, Wedge, Bunch, LLM design
panels and discontinued runtimes (Service Weaver).

B adds three agent-era points A lacks:

- a fresh model call does not reproduce an original trajectory [R];
- a final pass rate loses the stopping evidence, so per-iteration outcomes must
  be kept [E];
- a selected endpoint alone loses the trade-off history, so the candidate
  sequences must be exported [H].

**Combined consequence (A's inference, B's additions):** every element of the
loop recommended here keeps its reasoning in plain text. These are goals,
iteration records, rejected options, acceptance records, verdicts and caps.
**A method whose exit condition depends on a proprietary score would fail the
walk-away check exactly where it matters.** Trials must preserve every iterate,
not only the final design.

## 17. Claims only the trials can settle

For the evaluation design; the rows merge A §12 and §15.2 with B's trial probes.

| Claim or question | What would settle it | Source |
|---|---|---|
| Goal-bound selection yields better decompositions than consequence-weighted or global ranking over several iterations | Same inputs, rules varied, selection rule recorded per target | A §12.4; §5.3 |
| How many alternatives are enough, and whether forced difference changes outcomes | Vary the floor; measure materially distinct candidates per unit of review effort | A §8.2; B |
| Which improvement signal tracks decomposability in each kind of system | Record every §11 signal plus human judgement; compare | Both |
| How the bound should be set for design work | Compare fixed-budget, purpose-based and bounded-patience stopping | B; A §8.2 |
| Whether a second model can judge without self-preference and flips | Judge separation against human review | A §8.2 |
| Whether an external design judge is itself gamed | Record judge–human disagreement per iteration (§6.2) | Combiner |
| Which move made decomposition possible | One move per iteration; replay the same independent scenarios before and after; revert-and-recheck; the next change built on the move | A §12.2 |
| Human versus LLM benefit from decomposition | Vary component size; measure caller assumptions, recomposition correctness and per-component checkability | Both |
| Replacement against incremental change | Four separate cost terms; whole system and bounded component separately | Both |
| Brief-first and implementation-constrained loops fail differently | Run both: early decisions compounding against inherited entanglement | A §5 |

**Negative cases to include (B):**
- an apparently cleaner split whose orchestration obligations grow;
- a redesign that becomes simpler only after a representation change;
- a case where consolidation wins.

**Threats (A §12.4):**
- the selection rule shapes the result;
- self-judged loops inflate progress, so automated checks, the proposer's
  judgements and the human's review are recorded separately;
- review never comes back empty, so review yield needs a severity scale fixed
  in advance;
- late rework flatters early iterations, so judge the final design against the
  obligations rather than summing per-iteration gains.

**Recording (A §12.3):** the iteration log is written as each step settles, and
its fields are checked mechanically at the end of each iteration.

## 18. Gaps

### 18.1 Gaps both surveys left

- A measured, iterative, decomposition-directed loop with a stopping rule and a
  comparison. It is not documented in human practice or for agents.
- A validated or prospectively tested stopping rule for design improvement.
- A study of when designers stop iterating a whole design.
- A longitudinal software case of repeated split–merge–split oscillation.
- An application of iteration-convergence models to software module structure.
  §5.2 shows the one model both read excludes restructuring by its own statement.
- A documented case of LLM agents iterating a real system's decomposition.
- A controlled agent rewrite-versus-incremental comparison on a multi-module
  target.
- Any software use of set-based design, or a test that comparing alternatives
  improves decomposability.
- Wynn & Eckert 2017, the central review of design iteration, which A could not
  reach. B does not cite it.

### 18.2 Gaps that matter to the method design

- **Operational definitions** of *materially different*, *iteration boundary* and
  *independent change scenario* (§6.4). The loop cannot be checked without them.
- **Where the external judge comes from for a design with no executable
  artefact.** A brief-stage design has no tests, no boot check and no history.
  The candidates are scenario replay by a non-author, a second model, a focused
  formal model, and the human. None has documented validity as a decomposition
  judge.
- **Round profile for design iterations.** Front-loaded gains are shown for
  bounded tasks with an oracle only (§6.5).
- **How B's three loop modes are chosen** for a given pass. B gives conditions
  of use; no source tests them.
- **Segment's queue-level isolation after Centrifuge.** Neither survey read
  Segment's separate Centrifuge material. If the method cites Segment as a
  trade-off case, that source settles what isolation survived.

### 18.3 Gaps that matter to the evaluation design

- **No validated measure of the cost of the next change** for a design without
  history. Scripted scenarios risk the designer-confirms-design effect.
- **No base rates** for agent failure modes in design loops; the benchmark rates
  were elicited deliberately (§6.5).
- **No severity scale** for review findings exists in either survey. A says one is
  required before yields are compared.

### 18.4 Claims to re-read before they bear weight downstream

- A's §4.1 claim that "convergence of the design loop itself" is "a consequence of
  decomposition". It is a Low-confidence analogy, not a model result (§5.2).
- A's criticism that `codebase-design` step 4 lacks a mechanism for difference.
  The skill names four framings (§5.6).
- B's reading that Segment "retained an isolation need". It is unsupported by the
  cited post, which records lost crash isolation (§5.1).
- Brooks's 1995 retraction of "plan to throw one away", which A quotes second-hand
  from a blog comment and did not check against the book.
- Cedrim et al. 2017, and the industrial "refactorings in blocks" study, which A
  reads only through Sellitto et al. 2022 and AlOmar et al. 2019. §4.6 leans on
  the second.
- A's quotations from Royce, Brooks 1975 and Rittel & Webber, whose texts have
  unclear provenance (A's access notes).
- ADD 3.0's stopping rule, which B could not retrieve.

## 19. Handoffs

- **To `decomposition-method`:**
  - the combined loop of §10.3, with B's three modes as selectable modes;
  - the selection step (§7.4), the generation step (§8.5), the acceptance record
    (§9.3), the signals (§11) and the stopping rule (§12);
  - the terms to define first (§6.4);
  - the corpus pieces to connect (§15).
- **To the evaluation design:**
  - §17's claims, negative cases, threats and recording rule;
  - §6.2's instruction to measure the judge against the human.
- **To the strategy catalogue:**
  - §10.1's stated loops as process entries, each with its exit;
  - the recurring merge criteria (§13.2) and the two-sided tests (§9.4) as entry
    conditions for *merge* moves;
  - the ownership move to an external party, the largest simplification in the
    corpus's own decomposition (§15).
- **To `existing-system-recomposition`:**
  - the four-cost decomposition of the rewrite question, with discovery as the
    term near-free coding does not remove (§5.5, §13.3);
  - the rule that every kept intermediate state is acceptable as final.
- **To `decomposition-evaluation`:**
  - the signals documented to mislead;
  - revert-and-recheck and next-change-built-on-the-move as candidate
    attribution instruments (A §12.2).

## 20. Sources

The two surveys hold the full references. [`design-iteration-a.md`](design-iteration-a.md)
§17 gives 294 external entries with access marks. [`design-iteration-b.md`](design-iteration-b.md)
*Primary sources* gives 18. This document cites A's sources by author and year, as
A does. It cites B's by B's bracketed key, where a claim is B's.

**Key map for B's sources.** It was built by hand, matching author, year and title
against A's §17, not by surname search:

| B key | Document | In A's §17 as |
|---|---|---|
| [A] | Jones & Lattanze 2001, ATAM Wargame 2000 case, CMU/SEI-2001-TN-022 | — (A reads ATAM through Kazman et al. 2000 and Bass et al. 2006) |
| [ADD] | Cervantes & Kazman 2015, ADD 3.0 overview | — (A reads Wojcik et al. 2006, ADD 2.0) |
| [B] | Boehm, ed. Hansen 2000, *Spiral Development*, CMU/SEI-2000-SR-008 | Boehm 2000 |
| [C] | Repository: `grove-design`, `codebase-design` | In-repository sources |
| [D] | Fowler 2007, *Design Stamina Hypothesis* | Fowler 2007 |
| [E] | Kiecker, Reichmann, Kang, An & Grunske 2026, *Is Three the Magic Number?*, arXiv:2607.05197 | — |
| [F] | Fowler 2011, *Opportunistic Refactoring* | Fowler 2011 |
| [G] | Segment engineering (Noonan) 2018, *Goodbye Microservices* | Noonan 2018 |
| [H] | Harman & Tratt 2007, *Pareto Optimal Search Based Refactoring at the Design Level* | — (same group as Praditwong et al. 2011, Ó Cinnéide et al. 2012, Paixao et al. 2018) |
| [I] | *RefactorAssist* 2026, arXiv:2608.00924 | — |
| [L] | Sobek 2014, *Front-loading Product Development* | — (A reads Sobek, Ward & Liker 1999) |
| [M] | Jiang & Luo 2026, DSM modularisation with LLMs, arXiv:2604.28018 | Jiang & Luo 2026 |
| [N] | NASA *Systems Engineering Handbook* §6.8, Decision Analysis | — |
| [P] | McGibbon & Salzberg 2024, *A Packwerk Retrospective* | McGibbon & Salzberg 2024 |
| [Q] | Buckingham Shum, MacLean, Bellotti & Hammond 1997, KMI-TR-97-05 | — (A reads Buckingham Shum & Hammond 1994) |
| [R] | Peitek, Hess & Apel 2026, arXiv:2602.21833 | Peitek et al. 2026 |
| [S] | Shopify engineering (Müller) 2020, *Under Deconstruction* | Müller 2020 |
| [T] | Tornhill 2016, *Software (r)Evolution — Part 2* | — (A reads CodeScene docs and Tornhill et al. 2024) |
| [W] | Smith & Eppinger 1997, *Identifying Controlling Features of Engineering Design Iteration*, Management Science 43(3) | Smith & Eppinger 1997 (abstract only in A) |

**The combiner's primary checks:**

- Noonan 2018 at the Twilio URL of B's [G] (§5.1).
- Smith & Eppinger 1997 at the MIT URL of B's [W]. The scanned pages 280–281 were
  read as images (§5.2).
- Kiecker et al. 2026, the arXiv abstract page for arXiv:2607.05197 (§4.4).
- `plugins/linkuistics/skills/codebase-design/SKILL.md` and
  `docs/review-yield.md` (§5.6, §12).
