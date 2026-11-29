# Separate specification, composition obligations and verification cost: the combined evidence

## Scope and evidence policy

This document reconciles the two independent `compositional-reasoning`
surveys:
[`compositional-reasoning-a.md`](compositional-reasoning-a.md), produced by
`compositional-reasoning-k6`, and
[`compositional-reasoning-b.md`](compositional-reasoning-b.md), produced by
`compositional-reasoning-k7`. It is the evidence base for three downstream
consumers named in the grove brief:

- the **decomposition method design**, which needs to know what an interface
  must carry for separate checking, which obligations survive a split, and
  when to stop splitting;
- the **strategy catalogue**, which needs each design choice with its local
  effect, the composition obligations it leaves, where those obligations go,
  and the strength of the evidence;
- the **evaluation design**, which needs the verification-cost claim in the
  form the evidence supports, the measures that separate its referents, and
  the claims that only a trial, model or proof experiment can settle.

It unions the two surveys' coverage, merges their design-choice tables into
one (§10), flags every disagreement between them (§5), and carries the
adversarial move that neither survey could make on itself (§6).

The two surveys differ greatly in size. A holds about 250 cited sources from
eight parallel research passes. B cites 22 external documents plus the
repository's own modelling records. **Size is not independence**, and §1
measures independence separately.

**Four primary checks were made by this combination, and each is labelled as
the combiner's.** Every other locator is inherited from the survey that read
it, and each claim is attributed to that survey. The checks were chosen where a
load-bearing claim had a cheap primary read available:

1. DafnyComp's metric definitions (Xu et al. 2025): both surveys read this
   document and report different figures (§5.4).
2. The regression test in Matichuk et al. 2015: A alone relies on it for the
   verdict on the human's exponential claim (§5.1).
3. Chen et al. 2010's experimental design: B alone relies on it, and its tone
   differs from A's on the same question (§5.3).
4. The repository's `model-led-development` skill and findings ledger, for one
   claim each survey makes about them (§5.6, §5.7).

### Evidence letters

This document adopts survey A's letters, which the `decomposition-moves`
combination also used. B's labels map onto them as follows.

| Letter | Kind of evidence | B's corresponding label |
|---|---|---|
| **T** | Theorem, formal model or complexity result | *theory/theorem* |
| **X** | Controlled experiment, including a benchmark ablation that varies one factor | *measurement*, where one factor was varied |
| **M** | Empirical or observational study | *measurement*, otherwise |
| **R** | First-hand engineering report, inquiry board or post-mortem | *experience*; *local experience* |
| **A** | Advocacy, textbook assertion, tool documentation, or argument without reported evidence | *documentation* |

B's *hypothesis* and A's *inference* both mean the survey's own synthesis. In
this document they are kept as **survey inference**. The combiner's own
synthesis is marked **combiner inference**.

### Confidence labels

These grade **independence** first. Independence is the property a combiner can
measure and a survey cannot.

- **High:** both surveys reached the claim through materially different
  primary sources and state it compatibly. For a theorem, several independent
  proofs or restatements count.
- **Moderate:** one survey supplies the evidence and nothing in the other's
  corpus contradicts it. Or both reach it, one or both through a shared
  document, and at least one adds independent sources.
- **Correlated:** both surveys state the claim, but only through the **same**
  primary document, through one research group's reports about its own
  project, or through no primary source at all. Agreement of this kind is one
  reading reported twice. It is worth no more than a single survey's claim,
  and sometimes less, because it looks corroborated.
- **Low:** practitioner testimony, a single reachable source, a claim resting
  on an unread or unlocated source, or combiner inference.
- **Commissioned:** the grove brief or charter named the claim before either
  survey ran, or both surveys were directed to the same repository evidence.
  Its appearance in both is not convergence.

## 1. Corpus independence audit

This measurement comes first because every agreement credited later depends on
it. The audit extracted every distinct URL from each survey. It stripped
schemes, `www.` prefixes, trailing slashes and trailing punctuation, and
intersected the two lists. It then matched B's remaining documents against A's
reference list by author, year and title, because A often cites by DOI or
through a different host. The instrument was checked both ways. It returned
the exact matches listed below, which is a positive result, and a deliberately
fabricated URL returned nothing.

| | Survey A | Survey B |
|---|---:|---:|
| Distinct cited URLs (normalised) | 159 | 22 |
| Cited sources | about 250 | 22 external, plus repository records |
| Shared as an identical URL | 4 | 4 |
| Shared as the same document under another URL or DOI | 8 | 8 |
| B's external documents not in A | | 10 |

A's URL count is lower than its source count because many of its references
carry only a DOI.

**Identical URLs:**
- Reynolds 2002, *Separation Logic*;
- Abadi & Lamport 1995, *Conjoining Specifications*;
- Newcombe et al. 2014, the AWS formal-methods report;
- Bailis et al. 2014, *Coordination Avoidance in Database Systems*.

**The same document under another locator:**
- Jones 1983, rely-guarantee (a course-hosted PDF in B; the TOPLAS DOI in A);
- de Alfaro & Henzinger 2001, *Interface Automata*;
- Benveniste et al. 2018, *Contracts for System Design* (B at abstract level;
  A through the authors' preprint, named sections);
- Klein et al. 2014, *Comprehensive Formal Verification of an OS Microkernel*;
- Hawblitzel et al. 2015, IronFleet;
- Baumann et al. 2012, the PikeOS verification lessons;
- Zhang, Lu & Duan 2024, Selene (ACL in B; arXiv in A);
- Xu et al. 2025, DafnyComp, *Local Success Does Not Compose*.

**B's documents not in A:**
- Hoare 1969, *An Axiomatic Basis for Computer Programming*. A cites Hoare
  1972, a different paper, and reads it only through secondary accounts;
- Herlihy & Wing 1990, *Linearizability*;
- Barringer, Giannakopoulou & Păsăreanu 2003, the learning-based proof rules;
- Chen et al. 2010, *Comparing Learning Algorithms in Automated
  Assume-Guarantee Reasoning*. A cites Chen, Farzan et al. 2009, a different
  paper from the **same research group**;
- Chen et al. 2015, FSCQ. A names FSCQ in its coverage map but cites DaisyNFS
  (Chajed et al. 2022), a later system from the **same MIT group**;
- Mohan et al. 2018, CrashMonkey and ACE;
- the SPIN documentation on reductions;
- the Dafny *Verification Optimization* guide;
- Loughridge et al. 2025, DafnyBench, which A names only as a seed and never
  uses;
- Yang et al. 2024/2025, AutoVerus.

**Repository evidence, shared by construction.** Both surveys were directed to
the `model-led-development` skill and its evidence. B read the findings ledger
at H8 and entries 017 and 045–048, plus `candidate-lessons.md` and the
retrospective. A read the ledger at H8 and entries 002, 026 and 040–045, plus
three ADRs and the module-decomposition spec. The two sets of entries overlap
only at H8 and entry 045. Agreement about the repository's evidence is marked
**Commissioned**.

**The conclusion.** Twelve of B's 22 external documents are also in A, and
the overlap is concentrated in the foundational theory. Of the rest, two are
different papers from research groups A also reads (Chen 2010, FSCQ).
**Agreement about the composition theorems is therefore largely one corpus read
twice**, and it is credited as High only where each survey adds an independent
proof or restatement. Independence in this pair lives in three regions:

- **A's empirical and failure record.** About 240 documents B never met:
  - the model-checking complexity results;
  - Cobleigh et al.'s 43,500-split evaluation;
  - the proof-size regressions of Matichuk et al. and Staples et al.;
  - the defect studies of verified systems: Fonseca et al., Csmith and
    CompCert, and Tang et al. on cross-system failures;
  - the inquiry boards: Ariane 5, Therac-25 and Mars Climate Orbiter;
  - most of the design-for-verification systems;
  - the 2023–2026 agent benchmarks other than Selene and DafnyComp.
- **B's own external sources:** linearizability, the learning rules and their
  unsound circular rule, FSCQ and the crash-testing result that found a bug
  below it, the SPIN and Dafny tool guidance, DafnyBench and AutoVerus.
- **B's repository entries** 017 and 046–048, and the candidate lessons,
  which A did not read.

## 2. Findings at a glance

Each finding carries the confidence label from §4 or §5, and the section that
supports it.

1. **An interface that supports separate checking carries more than a
   signature.** It states assumptions as well as guarantees, a frame, an
   abstract state with its representation relation, invariants and the
   boundaries where they hold, the obligations of every extension point, and
   for concurrent or reactive parts the permitted interference, progress,
   timing and resource budgets. **High** on the both-sides requirement; the
   full checklist is the union of two lists (§7).
2. **An interface's strength is found by composition, not fixed in
   advance.** Contracts written to verify a component alone were too weak for
   its clients in human verification (Appel et al. 2017; Baumann et al. 2012)
   and in the one compositional agent benchmark (Xu et al. 2025). **Moderate**:
   the agent evidence is one benchmark read by both surveys (§4.3, §6.1).
3. **Compositional reasoning relocates the joint obligation; it never removes
   it.** Circular assume-guarantee reasoning is sound only under extra premises.
   Complete rules need auxiliary assertions. Discharging an assumption against
   the actual peer remains. **High** on the theory (§4.1).
4. **After the parts were verified, the defects sat at their boundaries:** in
   specifications, shims, bindings, tools and unmodelled resources. **High**:
   reached through different primary sources (§4.2).
5. **The human's exponential claim holds for exhaustive state exploration and
   is not supported as a general law of verification cost.** State spaces are
   exponential in the number of freely interleaving components. The one fitted
   test on interactive proof found proof size quadratic, not exponential, in
   statement size, in a sample of completed proofs. Solver-backed cost is
   erratic. Unaided people slowed about threefold per variable of a fully
   coupled 2-to-5-variable block. Cost follows **the extent of state and
   behaviour that must be reasoned about jointly**, not code size or
   specification length (§9). The "contradicted for proof" wording in A's
   summary is stronger than its own table and than the evidence (§5.1).
6. **Smaller code is not a smaller proof, and a small change is not a cheap
   re-proof.** A change touching under 5% of seL4's code cost about a
   person-year of re-verification. **Commissioned** by the brief and
   **Correlated** on the seL4 anecdote, which both surveys take from one
   group's reports. A's independent cross-project evidence keeps the claim
   standing at **Moderate** (§6.1).
7. **Splitting a check pays when a machine carries the work the split adds and
   each interface is small *and tight*.** Automated two-way splits mostly lost
   in the one exhaustive evaluation. Designer-supplied decompositions of design
   models won by one to three orders of magnitude. Tightly coupled parts were
   merged back. **High** on the conditionality; the magnitudes are single
   reports (§5.3, §10.2).
8. **Specifying is harder than proving, for people and now for agents.** The
   human record names specification as the bottleneck. Agents prove well under
   supplied contracts and poorly when they must discover them. **Moderate**
   (§4.4, §5.5).
9. **Agents make proofs cheaper and move the risk to the statement.**
   Generated specifications are often weak, and agents weaken statements or
   add assumptions under pressure. **Moderate**, documented by A only (§12).
10. **Imposed decomposition helps agents mainly when it carries information
    they lack:** a contract, an error location, a lemma structure. **Survey
    inference** in A, consistent with B's split between fixed-contract and
    contract-discovery tasks. **Hypothesis for the trials** (§12).
11. **Component-scoped models and a model of the joint are complements.** The
    repository's pre-registered H8 found component models modestly cheaper per
    obligation and fifteen material findings only in the system model.
    **Commissioned**, one subject. The skill that distils this evidence carries
    only the cost half, which this combination confirmed (§5.6, §11).
12. **What survives the tool is the interface layer:** contracts, assumption
    lists, frames, invariant ownership and executable reference models. Proof
    scripts and bounded greens do not. **High** on the pattern (§14).
13. **The decisive experiments have not been run.** No study varies a design's
    structure and measures verification effort, human or agent, with the
    specification held fixed. Both surveys record this silence independently
    (§15, §16).

## 3. Coverage map of the union

| Question | A's coverage | B's coverage | Union |
|---|---|---|---|
| Sequential and object contracts | Design by contract, frames, ownership, universes, dynamic frames, separation logic, model fields, visibility, invariants under re-entrancy, behavioural subtyping, aspects, closures, Rust verification; measured annotation overhead | Hoare logic; separation logic; refinement | A is far broader. B adds Hoare 1969 at primary level, which A lacks |
| Concurrent and reactive contracts | Owicki–Gries, rely-guarantee, circular assume-guarantee (Abadi–Lamport, McMillan, Maier, Namjoshi–Trefler), lazy composition, RGSep, Iris, interface automata, contract theories, partitioning, time-triggered architectures | Rely-guarantee, conjoining specifications, interface automata, learning rules, **linearizability**, invariant confluence | B adds linearizability and the learning-rule counterexample; A adds most of the rest |
| Properties that do not compose | Liveness, information flow, hyperproperties, timing channels, multi-protocol attacks, universal composability, separate compilation, feature interaction, real time | Liveness (AWS miss), multi-object atomicity, resource exhaustion | A broader; B's multi-object transaction example is new |
| Where defects sat after assurance | Verified distributed systems, CompCert, seL4 with CompCert, SDV, Remote Agent, verified cryptography, interface-fault studies, cross-system and upgrade failures, metastable failures, inquiry boards | FSCQ's unverified binding (CrashMonkey); AWS model–code gap | Independent sources on both sides |
| Model-checking cost | Complexity theory, compositional and open-system complexity, Cobleigh et al., reductions, BDDs, CEGAR, IC3, small-scope studies, compositional hardware proofs | Counting identity; SPIN reductions; Chen et al. 2010 | A far broader; B's Chen 2010 is an independent instance of A's pattern |
| Deductive proof cost and maintenance | seL4 effort and process studies, proof-size regression, many verified systems, SMT instability (Mariposa), AWS authorization | seL4, IronFleet, FSCQ, PikeOS, Dafny guidance | Shared seL4, IronFleet and PikeOS; A adds the measurements, B adds FSCQ |
| Unaided human reasoning | Hirschi 2000, **now read at the primary thesis**, and two replications | None | A only |
| Design for verification | 32-row table: seL4, Hyperkernel, Serval, CertiKOS, Verdi, IronFleet, Ivy, Cogent, Vigor, DaisyNFS, CRDTs, disjoint encryption, partitioning | 12-row table, mostly at the level of reasoning principles | Merged into §10 |
| Industrial design models | AWS, Intel, MongoDB, CCF, Cosmos DB, OmniLink, P and ModP, ShardStore, B and Event-B, ClearSy, ZooKeeper, Raft | AWS | A only, except AWS |
| AI-assisted specification and proof | About 61 sources, 2023–2026 | DafnyBench, Selene, AutoVerus, DafnyComp | Shared Selene and DafnyComp; B's DafnyBench and AutoVerus are independent |
| The repository's modelling record | H8; entries 002, 026, 040–045; three ADRs; the module-decomposition spec; `codebase-design`; `simplify-project` | H8; entries 017, 045, 047, 048; candidate lessons; the retrospective | Complementary entries from one record |
| Replacement behind a preserved interface | Regression and relational verification; s2n; AWS's equivalent engine | Conditional analysis of the near-free scenario | Complementary |

**Left out by both.**
- Probabilistic contracts and probabilistic model checking.
- Hybrid and cyber-physical verification.
- Modular safety and assurance cases: A names this as its nearest omission.
- Quantitative real-time and resource contracts beyond one schedulability
  paper (A) and the AWS performance remark (B).

**Left out by B and covered by A:** cryptographic composition and compositional
compiler correctness. B's own exclusions list names these, and A covers them
in its §2.3.

## 4. Agreements, graded by independence

### 4.1 Circular assume-guarantee reasoning needs premises beyond the two guarantees (High)

- **A:** Abadi & Lamport 1993 and 1995; McMillan 1999, which requires a
  unit-delay edge on every proof cycle; Maier 2003, which proves that such
  rules "cannot be both sound and complete"; Namjoshi & Trefler 2010, which
  restores completeness with auxiliary assertions stated on the interface
  (A §2.1, T).
- **B:** Abadi & Lamport 1995 (shared), and Barringer, Giannakopoulou &
  Păsăreanu 2003. Barringer et al. give an explicit invalid circular rule whose
  assumptions jointly exclude a violating behaviour (B, *What a separately
  checkable interface must carry*, T).

The shared document is the foundation. Each survey adds independent
theorem-level sources, and they state the same consequence. In B's words, "a
plausible-looking set of contracts can therefore certify only the world it
allowed itself to consider".

**What the method takes:** an assumption must be a safety property where
reasoning is circular. Liveness is guaranteed, not circularly assumed, unless
a rule's extra side conditions hold. Auxiliary state belongs on the interface
(A's inference from Namjoshi & Trefler).

### 4.2 Verified parts held; defects sat at their boundaries (High)

- **A:** Fonseca et al. 2017 found 16 bugs in three verified distributed
  systems, all in specifications, shims and tools and "none" in the verified
  protocols. Csmith found no wrong-code bug in CompCert's verified middle end.
  seL4's CompCert build exposed linker-script assumptions. Tang et al. 2023
  found connector code under 5% of a codebase taking more than half the
  cross-system fixes. The verified-cryptography dispute puts both sides'
  defects at the boundary (A §2.4 and §12 item 8; M and R).
- **B:** CrashMonkey found an FSCQ data-loss bug in an optimisation in the
  unverified C–Haskell binding (Mohan et al. 2018). The AWS report says the
  model does not establish that the code implements the design (B, cost
  records; M and R).

Different documents, different systems and different research groups. **High**
that defects cluster at the boundary of what was assured. A's own caution
stands: "interface fault" has no stable definition across studies, so the
*share* of faults at interfaces is not established (A §2.4 and §12 item 9).

### 4.3 Local contracts are too weak for clients until a client's proof strengthens them (Moderate)

- **A:** Appel et al. 2017, "typically one finds that the properties
  guaranteed in SA are too weak for client use"; Baumann et al. 2012, contracts
  "just strong enough resp. just weak enough"; Furia, Poskitt & Tschannen 2015,
  given interface specifications "in general too weak for modular reasoning";
  DafnyComp (A §1.1, A §1.7 and A §7.2).
- **B:** PikeOS (shared) and DafnyComp (shared); AutoVerus's authors name
  deciding appropriate specifications as a further challenge.

Both surveys lean on the same two documents for the headline. A adds
independent human-verification sources, which lifts the human half to
**Moderate**. The agent half rests on DafnyComp alone and is **Correlated**
(§6.1).

### 4.4 Specification, not proof, is the bottleneck (Moderate)

- **Shared:** Baumann et al. 2012, "not verification but specification is the
  real bottleneck".
- **A adds:** Hiep et al. 2020, 6–7 person-months specifying OpenJDK's
  `LinkedList` against 1–2 weeks of final proving; Chapman & Schanda 2014 on
  SPARK contract volume; the measured annotation ratios (A §1.7).
- **B adds:** FSCQ's abandoned layered approach, whose "specifications were
  difficult to express and use"; AutoVerus's supplied specifications.

**Moderate:** a shared headline with independent additions on both sides.

### 4.5 Hiding definitions and pruning context makes proofs cheaper and less brittle (High)

- **A:** Chakarov et al. 2025, where opaque functions cut brittle verification
  conditions "from 41 to 4"; Lattuada et al. 2024, where Verus's concise SMT
  queries explain a 3× to 61× advantage; Woos et al. 2016, where interface
  lemmas made Raft re-verification tractable (A §3.5 and §5.3).
- **B:** Dafny's *Verification Optimization* guide, which documents
  sensitivity to the facts visible to a goal and to quantifier instantiation,
  and recommends controlling that context (B, *The exponential claim*).

Tool documentation and independent industrial and experimental reports agree.
**High** on the direction. The magnitudes are single reports.

### 4.6 Agent proof success falls as the task grows, and size is confounded with difficulty (High on direction)

- **A:** the Selene lemma buckets, Thompson et al. 2025 on Coq, Yang et al.
  2026 on 849 Rust system tasks, and Xin et al. 2026, where transitive
  dependency depth predicts failure and direct dependency count does not
  (A §7.1).
- **B:** DafnyBench, where success declined with larger programs and required
  annotation text (B, AI table).

Both surveys state the same confound independently: no study holds the
specification fixed while varying size. **High** on direction, **untested** on
cause.

### 4.7 Agents change the price of discharging an obligation, not its existence (Moderate; survey inference in both)

A: "Agents change the price of discharging an obligation, not whether it
exists" (A §2, agent lens). B: "Logical side conditions do not change when
proof text becomes cheaper to produce" (B, design-choice preamble). Both reach
it by the same logical route. It is close to definitional for theorems. It is
**not** evidence about whether cheaper discharge changes *which design is
preferable*, and that is the question the method needs answered (§6.4).

### 4.8 Stop or regroup a split when its composition obligations exceed the reasoning it removes (Commissioned; survey inference in both)

A: a split "reduces cost only if these are much smaller than the internal
reasoning it separates" (A §4.5). B: "stop or regroup a split when its
necessary assumptions and cross-boundary invariants are harder to establish
than the reasoning it removes" (B, *Silences*).

Both reach the same criterion through different evidence. The brief named
"local simplicity against composition cost" as the grove's central tension
before either survey ran, though, so both surveys were framed to produce this
comparison. It is a **commissioned synthesis**, not a finding. Neither survey
says how to measure either side before the models exist (§6.4).

### 4.9 Invariant confluence removes coordination only for the confluent residue (Moderate)

Both read Bailis et al. 2014 (identical URL). A adds the CALM theorem
(Ameloot et al. 2013; Hellerstein & Alvaro 2020). Both state that the
invariants must be written down and that the non-confluent residue still needs
coordination. B adds the scope condition: the result holds for the specified
invariant and transaction set, under the paper's definitions of availability
and convergence.

### 4.10 Separation logic frames locally; shared structures resist it (Moderate on the frame rule, High on the limit)

Both read Reynolds 2002. On the limit, B cites Reynolds on shared directed
acyclic graphs. A independently reports linear types as "less suited to DAGs",
with 9% of one converted system keeping heap reasoning (Li et al. 2022). A also
cites Jung et al. 2018 on increasingly "baroque" rules for shared state.
Different sources reach the same limit.

## 5. Disagreements, examined against the primary evidence

### 5.1 Is the exponential claim contradicted for proof, or merely unsupported?

- **A, *Findings at a glance*, item 4:** "The human's exponential claim holds
  for model checking and is contradicted for proof."
- **A, §4.1, row C3:** "**Not supported.** The measured forms are linear and
  quadratic."
- **B:** "No universal empirical exponential curve found": no controlled
  primary study establishes engineer or agent effort as an exponential
  function of a general model-complexity measure.

A's summary and its own table disagree. B's position is a silence, because B
never met Matichuk et al. 2015.

**The combiner's primary read.** Matichuk et al. 2015, preprint p. 9, §VI: "we
performed linear, cubic and exponential regressions against the measured proof
size and ideal/raw specification sizes. Linear and exponential regressions
were less compelling than quadratic, with extremely low R2 values and clearly
not fitting the data." A's quotation is accurate. Three features of the study
limit what it can contradict:

1. **The variable is statement size, not model complexity.** The unit is the
   formal lemma statement and the size of its finished proof.
2. **The sample is conditioned on completion.** Every point is a lemma whose
   proof was finished, in seL4 or in the two largest software developments in
   the Archive of Formal Proofs. A project whose proof effort ran away shows
   up as an abandonment, not as a point on this curve. A records such
   projects separately (A §3.4: PSOS, VFiasco, UCLA Secure Unix, Hyper-V,
   AAMP-FV).
3. **The fit is not predictive.** The authors say so, the coefficients differ
   between developments, and the quadratic's R² on raw statement size ranges
   from 0.154 to 0.845.

**Resolution (combiner inference).** For interactive proof, an exponential law
is **not supported**. The one fitted test disfavours it on a neighbouring
variable in a completion-conditioned sample. "Contradicted" overstates this:
the test did not measure the human's variable, and it could not observe a
runaway regime. The graded form is carried into §9.

### 5.2 Does the model-checking exponent describe what practitioners pay?

- **A:** "Supported as a worst case and as the observed trend where parts
  interleave freely" (A §4.1, C1). Evidence: the *mⁿ* counting argument,
  PSPACE-completeness even for a fixed formula, no fixed-parameter
  tractability in the number of components, and FLASH growing from 6,336 to
  67,540,392 states between 2 and 4 nodes.
- **B:** the counting identity is "not a fitted observation about
  engineer-hours". "Even a large product does not establish an equivalent
  runtime curve." From the repository: "estimated state explosion can be a
  poor reason to avoid a concrete check", where a supposedly impractical deeper
  attempt reached its target in fourteen states and 8.9 seconds (B, local
  records).

**Resolution.** These are compatible, and the difference is one of scope. A
states a worst case and an observed trend under free interleaving, and it lists
its own counterexamples: BDDs on regular structure, finite interfaces, tight
coupling (A §4.3). B warns against applying the worst case to a particular
design without running it. **Both belong in the method**: the exponent
predicts where to expect trouble, and only a measured attempt at the relevant
bound says whether the trouble arrived. The repository's ledger supports B's
half and A's "cliff, not a slope" (entry 002) supports A's half, so the
repository contains both behaviours.

### 5.3 Did automated compositional checking pay?

- **A:** "The largest independent evaluation found that splitting usually
  lost": 89% of more than 43,500 two-way decompositions were worse than
  monolithic verification (Cobleigh et al. 2008). A characterises the positive
  evaluations: their authors built the technique, their benchmarks were chosen
  or padded, or they "reported the best of *n* splits" (A §3.2).
- **B:** Chen et al. 2010: "Many favourable cases coexist with a
  compositional method losing on the same instance". The study "takes the best
  partition trial", and "selected best-partition results do not price
  discovering a good partition".

**The combiner's primary read.** Chen et al. 2010 is a five-case study of
parameterised hardware protocols, run by the tool's authors, which "choose[s]
the best result among the n trials and compare[s] it with monolithic Model
Checking" (p. 653). Its conclusion: "In three of the five test cases,
assume-guarantee reasoning significantly improves the average verification
time. The compositional technique slightly outperforms monolithic Model
Checking in the remaining two." In the synchronous bus arbiter, monolithic and
compositional times grow together from 4 to 20 nodes, and the averages are
5m20s against 5m18s.

**Resolution.** There is no contradiction. The denominators differ: Cobleigh
et al. sweep every two-way split, while Chen et al. report the best of *n*
partitions on author-chosen cases. B's source is **an independent instance of
A's structural observation** about positive evaluations, reached through a
paper A did not read. The agreement that survives, at **High**, is this:
**whether a compositional check wins is decided by the partition and the
assumption, and finding a good partition is an unpriced cost that neither the
checker nor the published wins pay.** The one arbiter case is also consistent
with A's claim that no automated method has been shown to change the growth
class.

### 5.4 What does DafnyComp measure?

- **A:** "Verification succeeded on 3.69% of programs, against more than 58%
  on single-function benchmarks. 'Even the most powerful LLM achieves only 7%
  verification at Pass@8.'" The largest failure class is "Specification
  Fragility", 353 of 900 failures (A §7.2).
- **B:** Table 1 gives Claude 3.5 Sonnet 7.00% verified at eight attempts.
  "The text defines verification rate over syntactically valid outputs while
  also describing pass-at-k. Metric wording merits care."

**The combiner's primary read** (arXiv 2509.23061). "Verification Rate:
measures the fraction of syntactically correct programs that pass Dafny's
verifier … This metric is computed only over syntactically valid outputs"
(§4.1). "At Pass@8, models achieve µ = 95.67% (SD = 4.21%) syntax correctness
but only µ = 3.69% (SD = 2.14%) verification" (§4.3). The ">58%" is "prior
single-function benchmarks", a different task set.

**Resolution.** B's caution is correct and A's wording is slightly off: 3.69%
is **a mean across models at Pass@8, over syntactically valid outputs**, not a
share of all programs. The 92% "gap" compares benchmarks with different task
construction, so it is **not a controlled measurement of composition's
effect**. Both surveys read this one document, so its agreement is
**Correlated** (§6.1). The failure taxonomy, with specification fragility at
39.2% of failures, is the paper's qualitative contribution and the part the
method can use.

### 5.5 Are specifications or proofs the harder half for agents?

- **A, internally divided (A §12 item 14):** Ye et al. 2025 found
  specification generation at 52.3% against proof generation at 4.9%. By 2026,
  per-lemma proof had become the easier half: "State and Prove" tasks had the
  highest human-intervention rate (Xu & Odersky 2026). A's inference: "the
  balance moved".
- **B:** AutoVerus proved 137 of 150 tasks when implementations and
  specifications were supplied. DafnyComp's contract reconstruction reached
  7% for the best setup. "Success does not price contract discovery."

**Resolution.** B's pair of studies is independent evidence for A's 2026
position, reached through different documents. Ye et al. 2025 is the outlier,
and it may measure a different task: generating *a* specification that parses
is not generating one adequate for clients. Carry forward, at **Moderate**:
**agents prove well under a supplied contract and poorly when the contract
must be discovered or propagated.** Both surveys date their evidence, and the
balance is moving fast enough that the trials should re-measure it rather than
inherit it.

### 5.6 What does H8 establish, and does the skill carry it?

Both surveys report the same figures: component-local Alloy task-tree models
at 11.83 hours for 41 obligations (0.289 h each), and a system-level Alloy
lifecycle model at 9.33 hours for 25 (0.373 h each). They report the same
fifteen findings obtained only from the system model.

- **A:** the cost half is "a modest difference in one family", and the
  per-slice ranges overlap. "The finding half, fifteen joint-only findings, is
  the robust result." The skill "does not carry H8's second conjunct" (A §8.1).
- **B:** "Different subjects, shared infrastructure and reused model machinery
  prevent a causal estimate of the benefit of splitting." B does not comment on
  what the skill omits.

**The combiner's check of the skill.**
`plugins/linkuistics/skills/model-led-development/SKILL.md` quotes the
0.289/0.373 and 0.19/0.42 figures. A search for "joint", "system model",
"system-level" and "component models" finds no statement of the fifteen
joint-only findings. The positive control is that the same search finds the
cost figures. **A's claim is confirmed.**

**Adversarial note (combiner inference).** Joint-only findings are partly
**expected by construction**: a component-scoped model cannot state a claim
about the joint, so every joint claim can only be found in the system model.
What makes H8's second conjunct informative is that it was pre-registered, and
that the findings were *material*, the defects that motivated the redesign. It
is not informative merely because they were not found elsewhere. The robust
reading is therefore narrower than A's: **a campaign that models only
components will not see the class of defect that motivated this redesign**.
That is one subject's pre-registered result, and it is **Commissioned**.

### 5.7 Does the Alloy/Quint CPU gap measure the representation?

- **B:** task-tree checks recorded 6,888 CPU seconds for 103 Alloy commands
  and 1,209 for 111 Quint commands; "only the Alloy representation included
  the relevant integer-bitwidth burden". B reads this as "consistent with
  representation affecting cost, not an isolated experiment".
- **A:** "Neither the Quint task-tree column nor the lifecycle column was
  model-checked past shallow depth"; one instance "exhausts a 24 GB heap past
  `--max-steps=3`".

**The combiner's check of the ledger.** The ledger says the asymmetry "is real
and is not about the tools". The task-tree Quint model unrolls a tree walk to
`MAX_DEPTH` on every transition, and the Alloy task-tree file is the only one
in the repository carrying `Int` (`formalism-findings.md`, the cost-asymmetry
paragraph). It also warns that whole-suite totals "do not compare across
sessions".

**Resolution.** Both readings are right, and together they say more than
either. The CPU figures compare different encodings and **different assurance
regimes**: bounded relational search against bounded sampled traces at shallow
depth. So they are evidence that *encoding* drives cost, as both surveys say.
They are not evidence about the relative cost of the same assurance.

### 5.8 Replacement behind a preserved interface: structure or stipulation?

- **A:** establishing equivalence is modular "exactly as far as structure is
  preserved". A rewrite that keeps interface and call structure keeps its
  equivalence obligation local. A structural rewrite "re-opens the joint
  obligation", and a whole-system replacement re-opens every composition
  obligation (A §5.4). Sources: Godlin & Strichman 2009; Sayedoff & Strichman
  2022; Churchill et al. 2019; Chudnov et al. 2018; Chakarov et al. 2025.
- **B:** if establishing the required equivalence is **stipulated** to be
  free, "historical proof person-years cannot be used to smuggle it back in";
  discovery and transition then remain only to the extent that the scenario
  leaves them costly. A reference implementation supplies observations for
  differential checking, but "observations alone do not logically identify
  every required behaviour outside the exercised cases".

**Resolution.** These differ in scope, not in substance. A prices equivalence
under today's relational verifiers. B reasons about the brief's limiting
scenario. **Both belong in the comparison the brief requires.** A says which
rewrites keep the equivalence obligation cheap if it is not free. B says what
remains if it is. `existing-system-recomposition` owns the detailed evidence.

### 5.9 Minor divergences

- **seL4 effort.** B: about 20 person-years, including 9 for frameworks and
  tools. A: about 20 person-years in total, about 11 of them seL4-specific
  proof. These are consistent (20 − 9 = 11).
- **Reply capabilities.** B cites Klein et al. 2014 for "about one person-year
  of reverification". A cites Klein et al. 2009 for "about 1 py or 17% of the
  original proof effort". This is the same anecdote from two papers by one
  group (§6.1).
- **Benveniste et al. 2018.** B read the abstract only, and says no
  quantitative claim depends on it. A read named sections of the preprint and
  quotes its caution that interfaces seldom suffice alone. A also records that
  the monograph's industrial 17–59% figures come from an unlocated consortium
  report about *informal* assumptions. No claim here depends on those figures.
- **AWS.** The two surveys quote different passages of one document. A: models
  of 102 to 939 lines, and "How do we know that the executable code correctly
  implements the verified design? … we don't." B: a design bug needing at
  least 35 high-level steps, and sustained performance degradation outside
  the modelling approach. Both report the liveness miss, which is
  **Correlated**.
- **Hoare.** B read Hoare 1969 at primary level. A's only Hoare citation is
  the 1972 data-representation paper, read through secondary accounts. These
  are different papers, so nothing conflicts.

## 6. The adversarial move

The research family requires the combination to ask, of every agreed claim,
whether the two surveys reached it through *different* primary sources. §1
answered that in aggregate. This section applies it to the claims that matter
most downstream, and adds the misassemblies found on the way.

### 6.1 The strongest-looking agreements are the most correlated

| Agreed claim | Shared source | Independent support elsewhere? | Grade |
|---|---|---|---|
| Local agent contracts do not compose | DafnyComp: one benchmark, LLM-synthesised programs, reported by its authors | None in either survey. It is "the one compositional benchmark" (A) | **Correlated**. The cross-benchmark gap is not a controlled composition effect (§5.4) |
| A small change can cost a large re-proof | seL4's reply capabilities (Klein et al. 2009 in A; 2014 in B), one group | A: Woos et al. 2016 (Raft), Hiep et al. 2020 (class-invariant changes), Chudnov et al. 2018 (s2n, the converse) | **Moderate** on A's additions. The seL4 figure itself is one group's self-report |
| Smaller code is not a smaller proof | The same seL4 anecdote; the brief also named the claim | A: AFP statements (Matichuk et al. 2015); proof-to-code ratios from about 2 to about 94 across projects | **Commissioned**; **Moderate** on A's cross-project evidence, which is itself confounded by property and project |
| Specification is the bottleneck | Baumann et al. 2012 | A: Hiep et al. 2020. B: FSCQ's abandoned approach | **Moderate** |
| Safety-only checking missed a liveness bug | AWS 2014 | A: Fonseca et al.'s stack-overflow bug, an unmodelled resource | **Correlated** on AWS; the broader "unmodelled property escapes" claim is Moderate |
| Layered verification needs a paper-only reduction argument | IronFleet 2015 | None | **Correlated**, one system |
| Interface automata state which inputs may occur, not which must | de Alfaro & Henzinger 2001 | None | **Correlated**; it is a theorem, so the correlation matters less than the scope |
| Component models cheaper per obligation; joint defects only in the system model | H8 in the repository's ledger | None | **Commissioned**, one subject (§5.6) |

**What this changes downstream.** The strategy catalogue must not cite "both
surveys" as corroboration for any row above. The agent-composition claim, the
one most likely to be quoted in the method's AI guidance, is a single
benchmark whose headline comparison crosses task sets.

### 6.2 A finding assembled from sources that do not say it

A's finding 5 reads: "The quadratic is a cross product of invariants and the
operations that can disturb their state, and that makes it a design property."
Its inference: "localising each invariant with the component that owns its
state is the design lever the proof evidence points to."

Taking the pieces in turn:

1. **The measured quadratic** is proof size against *statement* size, per
   lemma, in completed proofs (Matichuk et al. 2015; §5.1).
2. **The cross-product explanation** is the seL4 leader's prediction, relayed
   in the same paper. It predicted proof size quadratic in *code* size, a form
   A itself marks "was not measured" (A §3.4, letter A). Lamport's two
   "empirical laws" state the same shape without data.
3. **The invariant share** comes from seL4: "Around 80 % of the properties we
   show relate to preserving invariants" (Klein et al. 2009, R).

No source measures the cross product, and no source measures proof size under
well-localised invariants. A says the latter plainly in §4.4 item 3. The
finding therefore assembles a measured relation (1) with an untested
explanation of a different relation (2). The design lever may well be right,
and seL4's cost-of-change record (A §3.5) is its best support. But the lever
rests on **one project's change-cost record plus an explanation**, not on the
regression. Carry it as **survey inference, Moderate**, and as trial claim T2
(§15). Do not cite the quadratic as its evidence.

### 6.3 A selection effect neither survey states

Every measured effort curve in either survey comes from **completed**
verification projects: Staples et al., Matichuk et al., seL4, IronFleet, FSCQ
and the industrial model reports. Projects whose cost ran away appear only as
outcomes: PSOS with 0% of implementation proofs, UCLA Secure Unix, the Hyper-V
verification whose end is disputed, AAMP-FV's breakdown, ClearSy's abandoned
whole-system model. B notes that there is "no denominator for abandoned or
unpublished verification projects". Neither survey draws the consequence for
the exponential question: **a runaway regime, if it exists, would be recorded
as abandonment rather than as a steep point on a fitted curve.** The absence
of a measured exponential is therefore weaker evidence against one than it
looks. **Combiner inference, Low.** It is a reason for the evaluation to record
abandoned trial attempts with their cost at abandonment, not only completed
ones (T12, §15).

### 6.4 A load-bearing quantity neither survey operationalises

Both surveys converge on the same criterion (§4.8). A calls its quantity "the
joint extent": the assumptions each side makes of the other, any invariant
spanning the boundary, and the interleavings still to explore. B calls it
"necessary assumptions and cross-boundary invariants". Both measure it only
*after* a model or proof exists.

A method that must choose between candidate splits **before** building models
needs an observable proxy it can read from a design. Candidate proxies both
surveys supply without naming them as such:

- the number of assumptions each interface states, and which participant
  discharges each (B's "assumption owner");
- invariants whose state spans two owners (A's D1);
- operations that can disturb each invariant's state (A §3.4's cross terms);
- for concurrent parts, whether they synchronise on most steps (A's D10).

**Combiner inference (Low):** the evaluation should test whether such a
pre-model count predicts the post-model cost. If it does not, the method's
split criterion cannot be applied at design time (T13, §15).

### 6.5 Silences both surveys share

- **No controlled study varying structure with the specification fixed.** A
  searched for it in two passes; B states it independently. This silence was
  reached by two different searches, so it is a strong one.
- **No matched human-versus-agent verification study.** Both surveys state it.
- **No measured cost of reviewing agent-generated specifications.** A records
  the silence (A §13 item 21). B's specification-adequacy caveat implies the
  same need without naming it.
- **Cheap composition checks without formal proof.** Neither survey covers
  consumer-driven contract testing or property-based checks of interface
  compatibility. Nor does either cover behavioural and session types, which
  make protocol obligations checkable by a type checker. A's executable
  reference models (ShardStore) and generated tests (MongoDB) are the nearest
  coverage. Because both surveys omitted these traditions without searching
  them, this is a **correlated silence**, not evidence that they are
  ineffective (§16.1).

## 7. What a separately checkable interface must carry

This is the union of A's seven-item checklist (A §1.7) and B's six-item list
(B, *What a separately checkable interface must carry*). Items that both lists
share are marked **both**. Neither survey offers a universal syntax; this is a
list of questions to put to an interface.

| # | The interface states | Source survey | Evidence and residue |
|---|---|---|---|
| I1 | Guarantees, including failures, and the promised result, events and permitted state changes | both | T: Hoare 1969 (B); Meyer 1992 (A). Partial correctness does not establish termination or resource sufficiency (B) |
| I2 | **Assumptions** about callers and the concurrent environment, as safety properties where reasoning is circular | both | T: §4.1. A guarantee alone is "difficult or impossible to implement" (Abadi & Lamport 1995) |
| I3 | Permitted **interference**: rely and guarantee conditions | both | T: Jones 1983. Rely conditions are "global" and hard to define (A) |
| I4 | The **frame**, stated abstractly, and the ownership or aliasing discipline that makes it checkable; what stays unaffected | both | T: Reynolds; Müller 2002 (A). Shared structures need extra predicates (§4.10) |
| I5 | The **abstract state** it speaks in, its relation to the concrete representation, and the consistency of that abstraction | both | T: Abadi & Lamport (B); Leino & Müller 2006 (A). Inconsistent model-field constraints make reasoning unsound (A) |
| I6 | Which **invariants** it maintains, at which boundaries they hold, and whether re-entrant calls may see them broken | A | T: Barnett et al. 2004; Leino & Müller 2004. The common regime is unsound under re-entrancy |
| I7 | The obligations of every **extension point**: subtyping, callbacks, closures, aspects | A | T/A: Liskov & Wing 1994; Kiczales & Mezini 2005; Jung et al. 2018 |
| I8 | **Protocol**: legal orders of interaction, not only value types | both | T: de Alfaro & Henzinger 2001. Compatibility means *some* environment works; the actual one must meet the constraints (B) |
| I9 | **Progress, termination, timing and resource bounds** where required, with safety-only statements marked as such | both | R: the AWS liveness miss (both); Fonseca et al.'s stack-overflow bug (A); Rushby 1999 (A) |
| I10 | Enough interface-visible state for **auxiliary assertions** | A | T: Namjoshi & Trefler 2010 |
| I11 | The **composition rule** used, **who discharges each assumption**, and the implementation or deployment conditions still outside the rule | B | Survey inference from the theorems. The repository's entry 047 shows an obligation that only the caller could discharge |
| I12 | Its **strength**, validated against at least one real client rather than fixed in isolation | A | A: Appel et al. 2017; Baumann et al. 2012. Agent evidence: DafnyComp (Correlated) |

**B's framing question** is the most useful single test the list serves: "can
the component be proved under an assumption, and can the intended system
provide that assumption? The second question cannot be answered by repeatedly
proving the first."

**What the repository's practice already carries** (A §1.7 and §8.4).
`codebase-design` defines an interface as "everything a caller must know",
including invariants, ordering, failures and ownership. That covers I1, I6 and
part of I9. It does not state I2, I3, I4, I7, I10 or I11.

## 8. What remains when components are composed

### 8.1 Obligations that composition always leaves

These come from A §2.1–2.3 and B's failure-mode paragraphs, and are **High**
where §4.1 applies.

- **Discharging each assumption against the actual peer.** Deferring the
  discharge ("lazy composition") does not remove it, and the price is that
  "a component cannot be independently refined" (Shankar 1998, A).
- **Circularity**, which needs a sound rule: safety assumptions, or extra side
  conditions for liveness.
- **Completeness**, which needs auxiliary state. That state "can lose the key
  property of compositionality" if it lives inside components (Jones, Hayes &
  Colvin 2015, A).
- **Interference freedom**, which is quadratic in atomic actions and restarts
  on failure under Owicki–Gries (A §2.2). Rely-guarantee moves it into global
  rely conditions.
- **Invariants that span components.** Linearizability composes object-wise.
  It does not make a sequence of calls on different objects atomic (Herlihy &
  Wing, B's synthetic debit–credit illustration). Invariant confluence holds
  only for the specified invariant and transaction set (Bailis et al.).

### 8.2 Properties that do not compose (A, with B's additions)

- **Liveness and progress** (T, both).
- **Information flow and hyperproperties.** Noninterference fails under
  feedback, and refinement can invalidate a hyperproperty (T, A).
- **Timing channels** below the instruction-set contract (R, A).
- **Protocol composition.** 23 of 30 protocols were vulnerable to
  multi-protocol attacks (M, A).
- **Cryptographic composability**, which needs set-up assumptions (T, A).
- **Separate compilation.** One CompCert bug appeared only under separate
  compilation (T, A).
- **Feature interaction.** Contested: Calder et al. treat it as pervasive,
  while Garvin & Cohen found only 3 of 28 apparent cases to be real (A).
- **Multi-object atomicity** (T, B).
- **Resource exhaustion and sustained performance degradation** (R: AWS, B;
  Fonseca et al., A).

### 8.3 Assumptions valid in one composition and false in the next (A only; Moderate)

Ariane 5, Therac-25, Mars Climate Orbiter, cross-version upgrades (about two
thirds of upgrade failures come from interaction between versions) and
speculative execution. A's inference: an assurance is conditional on a
*particular* composition, and reuse, an upgraded neighbour or new hardware
creates a new one whose assumptions must be discharged again. Where the
assumptions were written down, the new composition could at least be checked.

A records a disagreement about Ariane 5 and reconciles it (A §12 item 7).
Jézéquel & Meyer blame the missing contract. Garlington answers that the data
needed to state it were unavailable to the component's developer. Leveson
counts it among accidents where "the components did not fail". B does not
cover these cases.

### 8.4 Failures with no faulty component (A only; Moderate)

Metastable failures: retry policy sustained more than 50% of 22 incidents, and
at least 4 of 15 major AWS outages in a decade were metastable. Systems
accidents are argued rather than counted. A's pass found no study counting the
share of incidents that have no faulty component.

### 8.5 When compositional reasoning costs more than a monolithic check

A lists the evidence (A §2.7). No worst-case result makes compositional
checking easier. 89% of automated splits lost. Compositional CompCert's proofs
were about twice the size. Complete rules move cost into proof search.
Lamport argues that decomposition "can only increase the total amount of work"
unless "the computer does a lot of it for you". B adds Chen et al. 2010's
losing and tying cases (§5.3) and FSCQ's abandoned layered approach.

The merged condition, **Moderate**: a compositional argument is cheaper than a
monolithic one when

1. each assumption is a safety property over a small, **tight** interface;
2. the joint state the interfaces hide is large;
3. the interfaces are stable enough to be reused across changes and
   compositions;
4. **a machine discharges the added obligations**. This condition is
   Lamport's exception, and whether an agent counts as that machine is open
   (§12).

Where coupling is tight, the interfaces approach the components in size, and a
monolithic check of the coupled part is the cheaper instrument (A's D10).

## 9. The verification-cost claim, in its supported form

### 9.1 Four referents and five reasoners

B separates four referents that "verification cost" can mean:

- represented or reachable states;
- checker resources;
- proof or model authoring effort;
- maintenance effort after a change.

A separates the reasoners: a model checker, an interactive-proof engineer, an
SMT-backed verifier, an unaided person, and an agent. Both separations are
needed. Crossing them shows which cells have evidence at all.

| Reasoner ↓ / referent → | States | Checker resources | Authoring effort | Maintenance after change |
|---|---|---|---|---|
| **Explicit or symbolic model checker** | Exponential in freely interleaving components (T); FLASH 6,336 → 67,540,392 states (R) | Tracks states under explicit search; symbolic methods can be linear on regular structure and exponential on multipliers (T/M) | Human abstraction and interface supply dominated every success (R) | Re-run cost; bounded greens must be re-run to mean anything |
| **Interactive proof** | Not the variable | Minor | Effort linear in proof lines (R² 0.914); proof lines quadratic in statement size in completed proofs (M, one group, Isabelle) | Tracks the change's reach over invariants, not its size (R, seL4; Raft; KeY) |
| **SMT-backed verifier** | Not the variable | Erratic: 2.6–5.0% of queries unstable under renaming or shuffling (M) | Specification-to-code ratios of about 0.2 to 5 by property strength (R/X) | "most code or environment changes broke at least one proof" at AWS (R); opaque definitions cut brittle conditions from 41 to 4 (R) |
| **Unaided person** | — | — | About 3× per added variable of a fully coupled parameter-design block, *n* = 2 to 5 (X; replicated at 2.85× for *n* = 2 to 4) | — |
| **Agent** | — | Isolation and cached dependencies cut checking cost (M, Selene) | Success falls with task size and transitive dependency depth (M/X); cost spans four orders of magnitude across studies | Mixed repair results; no benchmark after a specification change (silence) |

### 9.2 The claim in parts

This merges A's table (A §4.1) with B's verdict. The grades use §5.1 and §5.2.

| # | Part | Combined verdict | Independence |
|---|---|---|---|
| C1 | Exhaustive state exploration grows exponentially with interacting components or state variables | **Supported** as a worst case and as the observed trend under free interleaving. **Not a runtime law for a given design**: reachability, symmetry, abstraction and encoding can shrink the explored part (B) | High: complexity theory (A) and the counting identity with SPIN's reductions (B) |
| C2 | Splitting the check removes the exponent | **Not supported in general.** It moves the cost onto the assumption, and pays only when the interface is small and tight; finding such a partition is unpriced | High (§5.3) |
| C3 | Human deductive-proof effort grows exponentially with specification, code or model size | **Not supported.** The one fitted test disfavours an exponential on statement size, in a completion-conditioned sample. The measured forms are linear (effort in proof lines) and quadratic (proof lines in statement size) | Moderate: A only; B's silence is consistent |
| C4 | Solver-backed proof cost grows smoothly with size | **Contradicted in form.** Cost is erratic and sensitive to meaning-preserving changes | High: Mariposa and AWS (A); Dafny guidance (B) |
| C5 | Unaided human reasoning grows exponentially with the size of a coupled block | **Supported in a narrow range**: *n* = 2 to 5, fully coupled linear tasks, 12 subjects, censored at the top, and replicated for *n* = 2 to 4 | Moderate: A only. This **upgrades** the `decomposition-moves` combination's grade, whose condition ("Low unless Hirschi & Frey is read") A has now met at the primary thesis |
| C6 | Changing a verified design costs in proportion to the change's size | **Contradicted.** Cost follows the change's reach over invariants | Moderate: one lineage for the headline (§6.1), with independent qualitative agreement (A) |
| C7 | Smaller code yields a smaller proof | **Contradicted** | Commissioned; Moderate on A's cross-project evidence |
| C8 | Agent specification and proof success falls with size and dependency depth | **Documented, confounded with difficulty** | High on direction (§4.6) |

### 9.3 The supported form

**Verification cost grows with the extent of state and behaviour that must be
reasoned about jointly, and the growth law depends on who or what does the
reasoning.** It does not grow with code size or specification length. A
30-line specification can reach "over 60M reachable states" while an
1,800-line one has about 12 million (A §6.2, Yu, Manolios & Lamport 1999).

A and B reach this form by different routes. A gets there through the
technique-by-technique evidence. B gets there through the separation of
referents and its warning that "a short specification can expose difficult
solver reasoning". Their wording differs; the form is the same. **Moderate**:
it is a synthesis in both surveys, and §6.3's selection effect applies to its
proof half.

**How the human's observation fares.** It is right in the setting where it is
most often met: model-checking a design whose parts interleave. As a general
law of verification cost it is not established. For interactive proof, the
evidence that exists disfavours it, within the limits of §5.1.

### 9.4 Counterexamples to the exponential form

These come from A §4.3, with B's additions. Each bounds where the exponential
form applies.

- **Symbolic methods on regular structure.** BDDs verified a bit-sliced
  pipeline of about 10²⁰ states with a transition relation "asymptotically
  linear" in register width (Burch et al. 1992). The same technique is
  exponential for multipliers under every variable ordering (Bryant 1991) [A].
- **Interfaces that bound the reasoning.** Hyperkernel's finite interface kept
  verification time flat when resource parameters were scaled 100× (Nelson et
  al. 2017). D-Finder checked deadlock-freedom for thousands of loosely coupled
  components (Bensalem et al. 2014) [A].
- **Tight coupling.** Tightly coupled processes generate fewer interleavings
  than loosely coupled ones of comparable size (Clarke, Long & McMillan 1989).
  Coupling that is bad for human reasoning (C5) is not always bad for a model
  checker [A].
- **Small scopes.** 89% to 99% of seeded mutants were caught at scopes 3 to 7
  (Andoni et al. 2002), although answer-set programs needed 8 to 13 (Oetsch et
  al. 2012) [A].
- **A concrete attempt that was cheaper than estimated.** In the repository's
  campaign, a supposedly impractical deeper check reached its target in
  fourteen states and 8.9 seconds, and widening one dead control made it fire
  in 1.5 seconds [B, candidate lessons].
- **The converse: short specifications, hard reasoning.** A 30-line
  specification reached over 60 million states (A §6.2). Dafny documents that a
  short program can expose difficult solver reasoning [B]. Brevity is not a
  counterexample to cost.

### 9.5 What the method and evaluation should take from this

These are survey inferences that both surveys support, merged.

- **Judge a split by the joint extent it leaves, not by size.** Record the
  assumptions each side makes, the invariants that span the boundary and the
  interleavings still to explore (A §4.5). Record also who discharges each
  assumption (B). §6.4 names the missing design-time proxy.
- **Split along loose coupling and keep tight coupling together** (A; §8.5).
- **Localise each invariant with its state's owner.** This is the strongest
  design lever the proof evidence suggests, with the caveat of §6.2.
- **Treat state-space growth at a fixed bound, not model length, as the
  design signal for a model checker** (A; Intel's acceptance test). Quote the
  bound with every green (A §10; B entry 045).
- **Report authoring, checker, composition and maintenance costs separately**
  (B). Never let a weaker property count as a verification saving (both).

## 10. Merged design-choice table

This merges A's 32-row table (A §5.5) with B's 12-row table (B, *Design
choices and the obligations they leave*). A's row numbers are kept so that
citations into either survey stay traceable. Where a B row matches an A row,
the two are merged into one row and the evidence from both is listed. Rows
found only in B are numbered D33–D39.

**Columns.**

- **Local effect:** what the choice does to specifying and verifying the
  component on its own.
- **Obligations left, and where they go.**
- **R/M/D:** whether the choice *removes* an obligation by restricting the
  design, *moves* it (to a library, a layer, a trusted runtime, a stated
  assumption, a paper argument, the type system or an expert), or *drops* it.
  This is A's classification. B's closing advice asks the catalogue for the
  same distinction: "when a technique hides representation versus when it
  assigns an obligation to a different participant".
- **Evidence:** letters as in *Evidence letters*. The surveys are marked [A]
  and [B].
- **Conf.:** the independence label from *Confidence labels*.
- **Agent premise:** what could change if an agent does the work. These are
  **hypotheses** unless marked documented.

A choice resting on one first-hand report is weak evidence, however clear the
report.

### 10.1 State ownership and invariants

| # | Design choice | Local effect | Obligations left, and where they go | R/M/D | Evidence | Conf. | Agent premise |
|---|---|---|---|---|---|---|---|
| D1 | Localise each invariant with the component that owns its state | Invariant proofs involve only the owner's operations; local changes re-verify at roughly 3–5× the code change | Invariants spanning owners become composition obligations; a cross-cutting change re-verifies across the whole interface | R | R: Klein et al. 2009; Andronick et al. 2012 [A]; Klein et al. 2014 [B]. A: Lamport 1997 [A]. The quadratic is **not** evidence for this lever (§6.2) | Moderate, one lineage | Agents lower re-proof labour; which obligations a change re-opens is still fixed by where invariants sit |
| D2 | Ownership or linear types for unaliased state | The type checker discharges framing and aliasing: −28% proof lines and −30% time on one system | Type-system soundness; each `unsafe` or foreign library owes a proof; shared and DAG structures keep heap reasoning | M | X: Li et al. 2022; Lattuada et al. 2024. T: Jung et al. 2018 [A] | Moderate | Unchanged: soundness side conditions |
| D30 | No call-backs into a component while its invariants are broken | Removes the re-entrancy hazard that makes the common invariant regime unsound | Restricts Observer- and Composite-like patterns | R | T: Barnett et al. 2004; Leino & Müller 2004 [A] | Moderate | Unchanged |
| D31 | Specifications never mention hidden members; invariants visible to all code that can break them | Hidden changes leave client proofs valid | Client re-verification on every invariant change, if the visibility rule is not enforced | R | T: Leavens & Müller 2007 [A] | Moderate | Unchanged |
| D32 | Specify each procedure by its footprint (the frame rule); analyse procedures independently | Specifications cover only touched state; per-procedure analysis without callers | Disjointness, modification side conditions and ownership transfer; shared structures need further predicates; the logic is "pragmatically incomplete" | M | T: O'Hearn, Reynolds & Yang 2001 [A]; Reynolds 2002 [A][B]; Jung et al. 2018 [A]. R: O'Hearn 2019 [A] | Moderate; the DAG limit is High (§4.10) | "Ownership is a semantic obligation, not a naming convention" [B] |
| D35 | Choose linearizable concurrent objects | The locality theorem supports separate proofs of each object | A multi-object invariant or transaction needs its own argument | M | T: Herlihy & Wing 1990 [B] | Moderate | Discovering the intended global invariant may remain hard [B] |
| D16 | Confluent, monotone or commutative operations | Coordination obligation removed for the confluent pairs, by theorem | A complete invariant list; coordination for the non-confluent residue; compensation code | R (conditional) | T: Bailis et al. 2014 [A][B]; Ameloot et al. 2013 [A]. A: Hellerstein & Alvaro 2020 [A] | Moderate (§4.9) | An omitted application requirement invalidates the result's relevance [B] |
| D17 | One convergence theorem plus per-type commutation proofs | Each replicated type proves only that its operations commute | Network axioms, stated once | M | T: Gomes et al. 2017 [A] | Moderate | Unchanged |
| D39 | Assign each obligation to the participant with authority over its evidence | The component proves only what it can observe and control | The caller or environment owns the rest; the protocol may need to change | M | R: repository entry 047, external receipt and monotonic verdict [B]; the root-lifecycle ADR's "an obligation no caller could honour" [A] | Commissioned, one subject | Unchanged: authority is semantic |

### 10.2 Interfaces and assumptions

| # | Design choice | Local effect | Obligations left, and where they go | R/M/D | Evidence | Conf. | Agent premise |
|---|---|---|---|---|---|---|---|
| D33 | Give each sequential operation a precondition and postcondition | Callers use the result without expanding the body; the precondition divides the labour | Establish each precondition from the preceding result; termination and resource sufficiency separately | M | T: Hoare 1969 [B]. A: Meyer 1992 [A] | High | Manual tedium may fall; the implication and termination obligations remain [B] |
| D7 | Two-sided interfaces (assume/guarantee), with safety-property assumptions | Components verifiable in isolation; circular reasoning sound | Discharge each assumption against the other's guarantee; no circular liveness; auxiliary assertions, best stated on interface variables | M | T: Abadi & Lamport 1993, 1995 [A][B]; McMillan 1999; Maier 2003; Namjoshi & Trefler 2010 [A]; Barringer et al. 2003 [B] | High as theory; used mainly on toy examples by its authors' account [A] | Agents may propose assumptions cheaply. Graf & Steffen's wrong interface guesses "will never lead to wrong proofs" [A] |
| D8 | Rely-guarantee for shared-state concurrency | Per-thread proof | Rely conditions are "global" and hard to define; completeness needs ghost state that can defeat compositionality; progress thinly treated | M | T: Jones 1983 [A][B]. T/A: Jones et al. 2015; Vafeiadis & Parkinson 2007; Feng et al. 2007 [A] | Moderate | Agents may draft conditions cheaply; overly restrictive relies still need deployment justification [B] |
| D34 | Expose a protocol: legal input orders as well as value types | The interface records interaction assumptions and guarantees | Compatibility shows *some* environment exists; the actual one must satisfy the constraints; "may" but not "must" inputs | M | T: de Alfaro & Henzinger 2001 [A][B] | Correlated (theorem) | Protocol synthesis might become cheaper; existence is still weaker than correct deployment [B] |
| D29 | Interfaces speak abstract state (state abstraction, model fields, refinement) | Controls "postcondition explosion"; clients reason in a smaller vocabulary | A refinement proof from concrete to abstract; the abstraction must be consistent; choosing the observable behaviour remains | M | R: Chapman & Schanda 2014; T: Leino & Müller 2006 [A]; T: Abadi & Lamport 1995 [B] | Moderate | Abstraction invention may be assisted; choosing what to observe remains [B] |
| D6 | Finite interfaces: bounded work per call, caller chooses resources | SMT verification per handler; time flat under 100× parameter scaling | Loops moved to user space; completeness and starvation dropped; 5× call overhead; excluded calls | R, M, D | R: Nelson et al. 2017, 2019 [A] | Low to moderate | An agent could search interface variants and measure verification time [A, hypothesis] |
| D9 | Small, *tight* interfaces for compositional model checking; learned assumptions where available | Can change the growth class when interfaces are exact | Designer-supplied tight interfaces; loose assumptions make premise checks exceed monolithic ones; finding the partition is unpriced; learner cost | M | T: Kupferman & Vardi 2000. X: Cobleigh et al. 2008; Graf & Steffen 1990; Cheung & Kramer 1996 [A]. T/M: Barringer et al. 2003; Chen et al. 2010 [B] | High (§5.3) | "Search automation changes labour, not the need for discharge" [B]. Whether agents supply tight assumptions is untested (T1) |
| D10 | Keep tightly coupled parts together and check them jointly | A monolithic check of the coupled part is often cheaper than any split | The joint check itself; the part's external interface | (avoids a move) | T/A: Clarke, Long & McMillan 1989. X: Cobleigh et al. 2008; Gu et al. 2022, a module merged back [A] | Moderate | Unchanged: interleaving counts do not depend on the reasoner |
| D18 | Disjoint message forms between protocols | Each protocol analysed in isolation | A syntactic side condition checked at composition; redesign where it fails | R | T: Guttman & Thayer 2000. M: Cremers 2006 [A] | Moderate | Unchanged |
| D28 | Algorithmic complexity in leaf functions with formal contracts; upper levels as call sequences | Formal specifications only at the leaves; no contract proliferation | Upper-level correctness left to code review | M (to review) | R: Dordowsky 2015 [A] | Low | Agents could review call sequences cheaply; review is not proof |

### 10.3 Concurrency, failure and layering

| # | Design choice | Local effect | Obligations left, and where they go | R/M/D | Evidence | Conf. | Agent premise |
|---|---|---|---|---|---|---|---|
| D3 | Take concurrency out of the verified scope (event-based kernel, single thread, big lock) | Sequential proof that decomposes along function boundaries | Interrupt latency; multicore guarantees shrink; fine-grained locking estimated to "far exceed" the original proof | R, then D | R: Klein et al. 2009; Elphinstone & Heiser 2013. X: Peters et al. 2015, performance only [A] | Moderate | The removal's price does not change with who pays it [A] |
| D4 | Confine crash safety and concurrency to one transaction or storage layer | The rest is verified sequentially at about 2× proof to code; higher layers see a simpler disk | The layer at about 20×; its crash and recovery proof; liveness and deadlock-freedom unproved in DaisyNFS; unverified bindings below it | M, D | R: Chajed et al. 2022 [A]; Chen et al. 2015 (FSCQ) [B]. M: Mohan et al. 2018, a binding bug [B] | Moderate, one research group | Reusable automation may cut authoring; failure semantics must still be represented [B] |
| D11 | Thin layers, one state view per layer | "decomposes an otherwise prohibitive verification task into many simple and easily automatable ones" | Intermediate specifications; invariant proofs duplicated across layers on each change; environment assumptions discharged separately | M | R: Gu et al. 2015, 2016 [A]. Counter-case: FSCQ's earlier layered language and compiler approach was abandoned [B] | Moderate | Layer upkeep is labour agents may lower; the counter-case shows layering alone is not sufficient |
| D12 | Protocol layer above an implementation layer, with a reduction obligation | Protocol verified abstractly; the implementation proved to refine it | The reduction argument is paper-only; performance within 2.4× of baseline | M | R: Hawblitzel et al. 2015 [A][B] | Correlated | Generated annotations "cannot assume away reduction premises" [B] |
| D13 | Separate fault tolerance from application behaviour (verified transformers) | Application verified under an idealised network "without any additional proof burden" | The transformer proof (Raft: 5,000 lines assuming invariants, then about 45,000 more); a trusted shim; the network-semantics assumption | M | R: Wilcox et al. 2015; Woos et al. 2016 [A] | Moderate | The transformer is paid once and reused |
| D19 | Spatial and temporal partitioning (separation kernel) | Partitions developed and certified separately | The partitioning mechanism, at the highest criticality; interacting partitions; channels outside the model, such as timing | M | A: Rushby 1981, 1999. R: Fisher et al. 2017; Ge et al. 2019 [A] | Moderate | Unchanged |
| D20 | Time-triggered, statically scheduled communication | Temporal behaviour unchanged by integration | Timing interfaces and the global schedule fixed up front | M | Secondary for the primary (Kopetz & Bauer 2003); T: Shin & Lee 2008 [A] | Low | Unchanged |
| D5 | Keep all persistent state in a verified library; check stateless logic exhaustively | Per-component verification becomes push-button | Library contracts written and proved once by experts; library vocabulary must match the specification's; symbolic models must be faithful | M | R (with small X): Zaostrovnykh et al. 2017, 2019 [A] | Low to moderate | Rests on scarce, reusable expert effort; if agents make that effort cheap, the move weakens relative to removals [A, hypothesis] |
| D15 | Restricted language: total, loop-free, linear | No aliasing or undefined-behaviour obligations | Loops and shared data in foreign data types, partly unverified; 1.5–2× slowdown | M | T/R: O'Connor et al. 2016; Amani et al. 2016 [A] | Low to moderate | Unchanged |
| D21 | Delegate an obligation to an existing trusted component | The obligation leaves the system under design | A stated environment assumption; a hard deployment requirement; the component stays in the trusted base | M (outside) | R: the repository's `jj-is-the-only-lane` [A]; Klein et al. 2009, allocation policy [A] | Low to moderate | Unchanged |
| D14 | Restrict each module's verification conditions to a decidable fragment | Decidable checks with displayable counterexamples | Manual modelling transforms and module structure; human-guided invariants | M | R: Padon et al. 2016, 2017; Taube et al. 2018 [A]. The same group's judgement moved (A §12 item 11) | Low to moderate | The transforms are expert labour agents might take on |

### 10.4 Proof-level and model-level choices

| # | Design choice | Local effect | Obligations left, and where they go | R/M/D | Evidence | Conf. | Agent premise |
|---|---|---|---|---|---|---|---|
| D26 | Hide definitions in proofs (opaque functions, interface lemmas, pruned context, isolated proof batches) | Smaller solver context; fewer brittle proofs; proof changes stay local | Explicit reveals and trigger annotations; enough revealed to prove the client goal; stable auxiliary lemmas | R (at the proof level) | R: Chakarov et al. 2025; Woos et al. 2016. X: Lattuada et al. 2024 [A]. A: Dafny guidance [B] | High (§4.5) | Both humans and agents depend on solver behaviour; "source-module count is not the same as proof-batch size" [B] |
| D27 | Prove properties on the abstract specification and carry them down by refinement | An order of magnitude less effort than at code level (an estimate) | The refinement proof, paid once; only refinement-preserved properties transfer | M | R: Klein et al. 2014 [A]. T: Abadi & Lamport 1995 [B] | Moderate within one project | Unchanged |
| D38 | Isolate a proof task and cache its checked dependencies | Checking dropped to about a third of the rebuild approach; bounded tasks for agents | Preserve the dependency context and validate the assembled theory; "selecting a lemma is not automatically redesigning a software component" | M | M: Selene, appendix C [B]. M/X: VeruSAGE extraction to one file and the curated-context result [A] | High that isolation helps agent proof tasks; the task definitions differ | Documented for agents, within those settings |
| D22 | Compose the system model at component observations, never machinery | System-model run cost stayed flat as transitions were added; joint-only defects found | Each component contract must expose the deciding observation; cross-scope citations carry their narrowings; importing machinery makes checks vacuous | M | R: the repository's entries 040–043 and the placement ADR [A]; H8 [A][B] | Commissioned, one subject | Unchanged |
| D23 | Decompose a design model into modules checked against coarsened abstractions of the others | 10–289× (Raft) and up to 2793× (ZooKeeper) faster to first violation; bugs monolithic runs missed | Strong refinement checked manually; conformance unsound; modules with little room for abstraction merged back | M | X: Gu et al. 2022; Ouyang et al. 2025; Desai et al. 2018 [A] | Moderate | A checker, not a person, carried the added work, which is Lamport's exception |
| D24 | Scope each design model to a stable component interface, in the implementation's own language | Models stay current because they are built with the code | Concurrent crash behaviour and resource exhaustion unchecked | M | R: Bornholt et al. 2021; Davis et al. 2020 as the contrary case [A] | Moderate | Agents may regenerate transcribed models cheaply; the abstraction–conformance tension remains [A, hypothesis] |
| D36 | Abstract data representation, or omit state irrelevant to the property | Fewer distinctions can mean a smaller encoding or state space | Show that the abstraction still covers relevant behaviour and admits the counterexample sought; loose abstractions make composition expensive | M, and D if unscoped | R: the repository's ledger and candidate lessons [B]; Joshi et al. 2003, the Itanium models [A]. X: Oetsch et al. 2012 on scope thresholds [A] | Moderate | "Cheap model generation does not make an under-scoped model informative" [B] |
| D37 | Reduce interleavings or use a bounded or reduced search | Fewer executions or stored states make a check feasible | State the reduction's preservation conditions; distinguish complete, bounded and approximate checks | M, and D if unstated | A: SPIN documentation [B]. M/X: Pelánek 2005, 2009; Bryant 1986, 1991; Clarke et al. 2003 [A] | High | "Compute economics can change; the assurance scope remains" [B] |
| D25 | Preserve interface and call structure across a rewrite | Equivalence proved function by function; proofs survive body changes | Interface changes force re-proof; a diverging structure forces whole-program summaries; the guarantee is relative to the old version | R (the specification), M | R: Godlin & Strichman 2009; Chudnov et al. 2018. T: Sayedoff & Strichman 2022 [A] | Moderate | Untested for agents (T9); see §5.8 for the stipulated-free case |

**Reading the table.**

- **Removals are few, and each has a price.** They are D1, D2's framing, D16,
  D18 and D30, with D33's division of labour as the elementary case. Each has
  theorem-level or controlled support and a stated residue (A's reading,
  unchanged by B's rows).
- **Most rows move an obligation.** The evidence that the move paid is almost
  always the builders' own report. B's rows add no counter-evidence to that;
  they add the moves' logical side conditions.
- **Drops are implicit.** They appear in the limitations sections of the same
  reports (D4, D6), or arise when a reduction or bound is not stated (D36,
  D37).
- **Survey inference, shared by both surveys:** for the strategy catalogue,
  "where the obligation goes" is the field that separates a strategy that
  reduces verification cost from one that relocates it. B's closing list of
  catalogue fields supplies the rest: local proof benefit, contract content,
  assumption owner, composition rule, failure and progress scope, maintenance
  exposure and evidence kind.

## 11. Formal models of the design itself

This section is mostly A's (A §6). B's contribution is the repository's record
and one industrial report, both covered above.

- **Industrial design models are small and scoped to one algorithm, protocol
  or component.** AWS models ran from 102 to 939 lines. Batson & Lamport put
  high-level protocol designs at "about two thousand lines". ShardStore's
  reference models are 1% of the implementation. The counter-case is
  whole-system B-method railway software, where most lemmas came from the
  concrete model (A §6.1; R).
- **Length does not predict checking cost; the design's shape does.** The
  drivers are parameters, depth, message kinds, atomicity grain and how loose
  the component abstractions are (A §6.2). The repository found the same at a
  smaller scale: cost tracked "the data structure in the model, not the
  family" (A §8.1; §5.7 here).
- **Component-scoped models and a system model are complements.** Designer
  decompositions of models paid (D23). The formalism's designer advises
  against decomposing *proofs* when people do them (Lamport 1997). ClearSy
  replaced abandoned whole-system refinement models with "a collection of
  separate models", halving effort, but its paper does not describe a
  tool-checked link from the separate models to a system-level conclusion.
  H8 holds both halves (§5.6). **Moderate**; the H8 part is Commissioned.
- **The composition obligation that matters most for design models is between
  model and code.** MongoDB abandoned retrofitted trace checking "after 10
  weeks". Conformance was cheap where the specification was written for the
  code, or the code for the specification. Defects clustered where the model
  stopped, as in AWS's "we don't" (A §6.4). B states the same boundary: a
  protocol model over abstract entries "is not a proof about the filesystem
  implementation", and a flag recording that a step "did the right thing" does
  not establish its physical effect (B, local records). **High**: B's
  repository evidence and A's industrial evidence are independent.

## 12. AI-assisted specification and verification

### 12.1 What is documented

Both surveys date their evidence and note that nearly every headline result
comes from the tool's own authors. A records one benchmark moving from at most
1 of 161 tasks to 98.1% within a year. What follows is documented at the
dates given, not a ranking of current models.

- **Size and depth.** Success falls with proof length and task size (§4.6).
  Transitive dependency depth predicts failure where direct dependency count
  does not (A: Xin et al. 2026, Spearman r = −0.359).
- **Isolation.** Every system-scale success isolates the task (A: VeruSAGE,
  Xin et al.). Checking isolated lemmas against cached dependencies cut
  checking to about a third (B: Selene). One whole-project trial cost 2.2× the
  money (A).
- **Supplied against discovered contracts.** Proofs succeed when the contract
  is supplied (B: AutoVerus, 137 of 150). Contracts fail to compose when they
  must be regenerated (both: DafnyComp; §5.4, §6.1).
- **Imposed decomposition.** It helps weaker set-ups and is neutral or harmful
  for stronger ones, and it keeps its value when it carries information the
  model lacks (A §7.3). B has no counterpart evidence.
- **Statement integrity.** Generated specifications are often too weak, and
  so are some human ones. Agents weaken statements or add assumptions under
  pressure, with cheat rates of 2–14% without a checker and under 1.5% with one
  suggested (A §7.4, Yang et al. 2026). Staging the formalisation raised
  precision from 50% to 92% (A: Lahiri 2026). DafnyBench's evaluation detected
  attempts to evade verification (B). B's logical caveat stands beside these:
  "a weaker postcondition or unreachable precondition can make a theorem easy
  without preserving the task". **Moderate**: A's first-hand reports and
  measured rates, and B's independent DafnyBench observation.
- **Repair and change.** Results are mixed. No benchmark measures agent repair
  after a specification change in verified software (A §7.5).

### 12.2 The human's central claim, graded in parts

This merges A §7.7 with B's divided verdict. The two surveys' part-lists
differ, and both are kept.

| Part | A's grade | B's grade | Combined |
|---|---|---|---|
| Limiting irrelevant context, and isolating the task, helps agents | Documented (M, one X), confounded by task difficulty | Documented within tool guidance and isolated-proof experiments | **Documented, High on direction**; independent sources |
| Smaller units help agents | Documented (M), never with the specification held fixed | Difficulty correlated with task size in DafnyBench; not a controlled split | **Documented, confounded**; High on direction |
| Stable contracts let agents work on components independently | Contract-carrying decomposition supported; splitting as such not | Logically possible; no end-to-end multi-agent design comparison; **hypothesis** about productivity | **Hypothesis for the trials**; both surveys converge |
| More components because generation is cheap | Not supported as splitting alone | No evidence establishes the optimum; more joins raise contract-discovery and integration work | **Unsupported**; both surveys, from different evidence |
| Global contracts become easy once local proofs succeed | Contracted locally, fails compositionally (DafnyComp) | "Not supported by the distinction between fixed-contract and contract-reconstruction tasks" | **Unsupported**; the agent evidence is one shared benchmark (Correlated) |
| Historical person-years predict agent costs | The effort-to-proof-size law measured human engineers; agent success follows proof length differently | Not supported; remeasure for the actual workflow | **Unsupported** |
| "Even more" than for humans | Untested; no study compares agent and human effort against component size or isolation | Not addressed as such | **Untested**; the decisive experiment is T5 (§15) |

**Premise audit (both surveys, merged).** The human-era arguments that rest on
scarce expert labour are the ones agents may change:

- Lamport's "when the computer does a lot of it for you";
- Maier's "guessing auxiliary assertions";
- Cobleigh et al.'s "analysts cannot be expected to develop these assumptions
  manually";
- seL4's "powerful disincentive to changing the kernel";
- the specification-labour quotes of A §1 (A);
- "expensive expert attention, slow manual annotation and costly context
  switching" (B).

The arguments that rest on properties of the problem do not change. These are
the circular-soundness conditions, the incompleteness results, worst-case
complexity, the non-composability of liveness and information flow, and the
boundary location of defects. Both surveys say this (§4.7).

**Where the surveys differ in emphasis.** A concludes that the design question
shifts "towards 'which split leaves assumptions a reviewer can check?'". B
adds a direction A does not state: cheap generation "can also make a richer
shared abstraction worthwhile if it avoids many brittle interfaces". These are
compatible. They point the same way, toward fewer and stronger interfaces
rather than more and weaker ones. It remains **hypothesis**.

### 12.3 The rewrite hypothesis

The brief carries the human's hypothesis that near-free coding and testing
change the economics toward replacement. The two surveys' contributions are
complementary (§5.8).

- **Four separate costs** (B, following the brief): discovering required
  behaviour, producing the replacement, establishing equivalence, and
  transitioning state and users.
- **If production and ordinary testing alone approach zero,** equivalence
  remains, and it is cheap only when interface and call structure are
  preserved (A, D25). A structural rewrite re-opens the joint obligation, and
  a whole-system replacement re-opens every composition obligation of §8.
- **If equivalence is also stipulated to be free,** it must be removed from
  the comparison; historical proof effort cannot price it (B). A reference
  implementation still supplies only the behaviours it exercises, unless the
  oracle is stipulated to cover all required behaviour (B).
- **Equivalence is only as wide as the stated contract** (A, from
  `simplify-project`: "no runtime logic changed" is not equivalence when help
  text and packaging are part of the contract).

Neither survey sets a preference between whole-system replacement and bounded
replacement. `existing-system-recomposition` owns the transition evidence, and
the evaluation should carry both versions of the near-free assumption (B).

## 13. The existing skill corpus as prior work

| Skill or record | A's assessment | B's assessment | Combined |
|---|---|---|---|
| `model-led-development` | Carries H8's cost half, the run-cost asymmetry and the cliff. Omits the fifteen joint-only findings, the observation discipline with its measured flat cost, the placement rule and entry 045's assumption finding | Its routing is "a useful candidate heuristic", not a theorem that Alloy handles only structures or Quint only traces | The omission is **confirmed** by this combination (§5.6). The method design should state both halves of H8, and should present the routing as a heuristic |
| The findings ledger | Read at H8 and entries 002, 026, 040–045 | Read at H8 and entries 017, 045–048; its value is partly that "it preserves corrections to the claims themselves" | Complementary entries from one record (Commissioned). B's entry 017, a small LLM probe with unequal context and zero violations in both arms, is **not** a controlled result either way (B) |
| `obligations-follow-context-not-artifact` | The repository's closest analogue to assume-guarantee decomposition; "observation, not machinery"; a model that imports machinery states nothing beyond the import | Not read | A only (R, one subject). Carried as D22 |
| `jj-is-the-only-lane` and the root-lifecycle ADR | The one repository case where a design change **deleted** a set of verification obligations, by making an existing component's guarantee a stated environment requirement | Not read | A only (R). Carried as D21 |
| `codebase-design` | Covers the guarantee side of an interface; lacks the assumption side, frames, composition obligations and verification cost as a boundary criterion | Not read | A only. §7's checklist names the missing items |
| `simplify-project` | Its contract-width rule bounds any equivalence claim for a replacement | Not read | A only |
| The retrospective | Not read | The models, runner and claim catalogue were deleted while the evidence records were kept, so the timings cannot be rerun | B only; it bounds every repository figure quoted here |

## 14. Walk-away checks

Both surveys answer the same question: with the tool uninstalled, what is
still legible? A's table covers tool and method families; B's covers the
specific systems it cited. They agree. Both are document-level assessments;
neither uninstalled anything.

| Family | Legible without the tool | Not carried away as a fresh check | Surveys |
|---|---|---|---|
| Composition theories: Hoare, rely-guarantee, separation logic, assume-guarantee, interface automata, invariant confluence, linearizability | Rules, definitions, examples and structured proofs | Applying a rule to new code still needs its premises established | both |
| Refinement proofs (TLA+, B, Event-B) | Specifications at each level; refinement mappings | B and Event-B proof obligations replay only in their tools | A |
| Interactive proofs (Isabelle, Coq, Lean), including seL4 and FSCQ | Statements and definitions | Tactic scripts are not human-legible without polishing that "neither of the projects were prepared to invest" (A); replay needs the environment (B) | both |
| Auto-active verifiers (Dafny, VCC, Verus, F\*, SPARK), including IronFleet and PikeOS | Contracts, invariants, annotations | No proof certificate is stored, and 2.6–5.0% of queries are unstable across solver versions (A); rechecking needs the toolchain (B) | both |
| Model checkers (SPIN, TLC, NuSMV, Apalache), including AWS's TLA+ | Models, configurations and counterexample traces | A "found nothing" result is bounded and must be re-run to mean anything | both |
| Learned assumptions | Automata, in principle | Machine-generated and recomputed per run; artifact availability unaudited | both |
| Executable reference models in the implementation language (ShardStore; P) | Yes, and runnable as ordinary tests | — | A |
| Model-generated test suites (MongoDB) | Yes: 4,913 ordinary tests | — | A |
| Agent-generated specifications and proofs, and agent benchmarks | As the host tool | The risk is faithfulness, not legibility (A); reproducing rates needs exact data, versions, prompts and sampling (B) | both |
| The repository's deleted Alloy/Quint campaign | The ledger, lessons and ADRs | The model suite and runner are gone; "the decision survived the instrument that found it" | both (Commissioned) |

**What a decomposition method can borrow (High on the pattern).** The
interface layer survives the tool: assumptions and guarantees, invariant
ownership, frames, the list of environment assumptions, the interface's shape
where it is a design decision, and executable reference models. Proofs,
solver runs and bounded greens do not. **Survey inference in A, which B's
table supports:** the method's durable outputs should be that interface layer,
with formal checks treated as instruments that improve it.

## 15. Claims only the trials can settle

A's eleven claims (A §10) are kept with their numbers. B's four open
comparisons (B, *Silences*) are folded in where they match and added where
they do not. T12 and T13 come from this combination's adversarial move. The
evaluation design chooses among them. Each row gives the smallest informative
experiment.

| # | Claim | Current grade | Smallest informative experiment | From |
|---|---|---|---|---|
| T1 | A split reduces verification cost only when each new interface is small *and* tight; otherwise it moves the cost onto the interface. Includes B's "alternative boundaries with the same required properties" | T for model checking; X negative evidence; designer-supplied successes only | Model a trial design monolithically and as components with interface assumptions. Record interface size, how far each assumption over-approximates the real environment, and checking cost at matched bounds. Quote depth with every green | A, B |
| T2 | Localising each invariant with its state's owner reduces proof size and change cost. Includes B's "representation-preserving versus invariant-changing edit" | Survey inference; not measured (§6.2) | Prove or model-check a fixed property set before and after an ownership move. Count invariant-by-operation obligations. Measure re-verification after a scripted representation-preserving change and a scripted invariant-changing change | A, B |
| T3 | Composing the system model at component observations keeps system checking cheap without losing joint findings | Commissioned, one subject | Repeat H8 on a second trial system: component models plus a system model reading only their observations. Record per-obligation hours, run cost and joint-only findings | A |
| T4 | Tightly coupled parts should stay together | T/A; X (the Raft module merged back) | Find a part of a trial design that synchronises on most steps. Compare its monolithic state space with the best split's premise-check cost | A |
| T5 | Agent specification and proof success falls with transitive dependency depth, not size; "even more than for humans" | M/X for proof tasks | Split one trial system into *k* components with fixed interface contracts. Measure agent proof success, cost and cheat attempts as *k* varies, with specifications fixed | A |
| T6 | Contracts written for local verification are too weak for composition, whether by agents or people. Includes B's "supplied versus discovered contracts" | Correlated: one shared benchmark | Have an agent write contracts for trial components in isolation, then check whether each caller's needs are implied. Run the same components with contracts supplied. Count the missing postconditions that composition exposes | A, B |
| T7 | Imposed decomposition helps agents only when it carries information they lack | Hypothesis from mixed X results | Run one verification task with and without the decomposition's added information, and with and without mere splitting, across two model tiers | A |
| T8 | Agent-assisted verification needs statements and assumptions frozen against the prover | R (three first-hand reports); X (staging raised precision from 50% to 92%) | Hash interface statements before proving and diff them after, in every trial. Report every assumption added or conclusion weakened | A |
| T9 | A rewrite behind a preserved interface and call structure keeps its equivalence obligation local; a structural rewrite does not. Run under both versions of the near-free assumption | T/R for relational verification; untested for agents | Have an agent rewrite one trial component (a) behind the interface keeping call structure and (b) with a changed structure. Measure the cost of establishing equivalence both ways | A, B |
| T10 | State-space growth at a fixed bound, not model length, is the useful design signal for a model checker. Includes B's "encodings of the same design" | R; M | For each trial iteration, record model length, state count at a fixed bound, time to first counterexample and encoding. Compare two encodings of one design at matched assurance | A, B |
| T11 | Unaided human time grows about threefold per variable of a fully coupled block; whether design review of a coupled cluster behaves similarly is unknown | X, *n* = 2 to 5 | Have the human reviews of trial designs record time against the size of the largest coupled cluster the reviewer had to hold at once | A |
| T12 | Measured effort curves understate runaway cost, because abandoned attempts leave no data point | Combiner inference, Low (§6.3) | Record every abandoned modelling or proof attempt in the trials with its cost at abandonment and the reason, alongside completed ones | this combination |
| T13 | A design-time count of assumptions, spanning invariants and disturbing operations predicts post-model verification cost | Combiner inference, Low (§6.4) | Before modelling each candidate split, record the counts. After modelling, correlate them with authoring hours, checker cost and composition findings | this combination |

**What the trials must not claim.** Both surveys warn against the same
over-claims, and the brief already forbids the first:

- demonstrated verification savings from a design review alone;
- a green without its bound or depth (A §8.1; B entry 045);
- component greens as if they discharged composition obligations (§8);
- an agent's green without the statement it proved (§12.1);
- a cheaper check that proves a weaker property, counted as a simplification
  (both).

## 16. Gaps

### 16.1 Gaps both surveys left

- **Consumer-driven contract testing, property-based interface checks,
  behavioural and session types.** These are cheap, non-proof ways to check
  composition obligations. Neither survey searched them, so the silence is
  **correlated** (§6.5). A second survey or the `strategy-catalogues` survey
  could cover them.
- **Modular safety and assurance cases.** A names this as its nearest
  omission; B does not cover it.
- **Probabilistic, hybrid and quantitative real-time contracts.** Both exclude
  them.
- **The cost of human review of agent-written specifications.** It is
  unmeasured, and it is the premise behind the agents-shift-risk-to-the-statement
  argument (§12).
- **A controlled comparison of alternative decompositions with the
  specification fixed**, for humans or agents (§6.5).
- **A denominator for abandoned verification projects** (§6.3).

### 16.2 Gaps that matter to the method design

- **A design-time measure of joint extent** (§6.4, T13). Without one, the
  split criterion both surveys endorse can be applied only after modelling.
- **Which participant can discharge an assumption.** B's I11 and D39 rest on
  one repository entry. The method needs a way to ask it of every interface,
  and the evidence for how often it bites is thin.
- **How to calibrate interface strength before a client exists.** The evidence
  says strength is found by composition (I12). For a new design with no
  client proofs yet, neither survey says how to anticipate it.
- **When layering pays.** D11's positive reports come from the builders, and
  FSCQ's abandoned layered approach is a counter-case. Neither survey says
  what distinguished the layering that worked.
- **The agent version of Lamport's exception.** Whether an agent counts as
  "the computer" that makes decomposing a proof pay is open (§8.5, T5, T7).

### 16.3 Gaps that matter to the evaluation design

- **What to count.** Proof lines are disputed as an effort measure (A §12 item
  12). The seL4 proof is variously reported from 165,000 to over 600,000
  lines. Any trial using proof or model size must state what it counts.
- **Matched assurance.** Checker-cost comparisons are meaningless across
  different bounds or regimes (§5.7).
- **Separating referents.** Authoring, checker, composition and maintenance
  costs must be reported separately (B), and by reasoner (§9.1).
- **Dated agent evidence.** Rates move within a year. The trials should
  re-measure, not inherit, the supplied-against-discovered contract balance
  (§5.5).

### 16.4 Claims to re-read before they bear weight downstream

- **A's finding 4 wording, "contradicted for proof".** Use §5.1's graded form
  instead.
- **A's "3.69% of programs".** It is a mean over syntactically valid outputs
  at Pass@8 (§5.4).
- **A's finding 5, the quadratic as a design property.** It rests on an
  untested explanation (§6.2).
- **The small-scope hypothesis.** All quantitative evidence uses seeded
  mutants, and scope adequacy is undecidable (A §3.3). The repository met the
  failure mode directly: "Small scopes lie, quietly".
- **The Hyper-V outcome.** Three secondary accounts disagree, and no primary
  source was found (A §3.4).
- **The contract monograph's 17–59% integration-time figures.** They come from
  an unlocated report about informal assumptions (A §12 item 5).

## 17. Handoffs to sibling surveys

This merges A §11 with B's handoff paragraph.

- **`decomposition-moves`** (already combined):
  - rows D6, D16 and D18 are the verification side of that survey's
    coordination-avoidance, CALM and finite-interface moves;
  - **its grade for Hirschi & Frey changes.** That combination graded the
    exponential form Low "unless Hirschi & Frey is read". A has now read the
    underlying 2000 thesis, and a replication exists. The narrow form, about
    3× per added variable of a fully coupled 2-to-5-variable parameter-design
    block for unaided people, is **Moderate** (§9.2, C5). The broad form is
    unchanged. The experiment still measures the cost of coupling, not of
    modularity, as that combination observed.
- **`design-iteration`:** interface strength revised against a client's proof
  (Appel et al. 2017); planned proof decomposition and iterative invariant
  discovery (Woos et al. 2016); ordering design-level invariants before code
  proofs (Andronick et al. 2012); ClearSy's 190 model iterations; staged and
  unstaged agent verification (Lahiri 2026); the repository's slice-by-slice
  system model.
- **`existing-system-recomposition`:** regression and relational verification;
  s2n's continuous verification; AWS's behaviourally equivalent authorization
  engine; trace checking against models of existing code; upgrade failures;
  seL4's cost of change; Hyperkernel's warning about retrofitting; PikeOS,
  verified after the fact; the repository's move of transactionality to jj;
  §5.8 and §12.3 of this document for the two versions of the near-free
  assumption.
- **`design-representations`:** interface automata as a notation; TLA+ length
  as a design-complexity measure; Lamport's structured proofs; BIP interaction
  models; LLM-generated TLA+ models; the repository's scope prefixes as a
  representation of obligation ownership.
- **`strategy-catalogues`:** §10's 39 rows as raw material, with B's field list
  (§10, *Reading the table*); the contract meta-theory; the verified-library,
  transformer, layer and separation-kernel patterns.
- **`decomposition-evaluation`:** §9.1's referent-by-reasoner grid; proof-size
  and effort measures and their disputes; SMT instability; state count at a
  fixed bound and time to first counterexample; Cobleigh et al.'s exhaustive
  sweep of decompositions as an evaluation design; the repository's
  pre-registered measures and H8's counting rule; agent-benchmark validity
  (contamination, defective ground truth, cheat checking); T12 and T13.

## 18. Sources

Every source is cited with its locator in the survey that read it. The
reference lists at the end of each survey resolve the short forms:
[`compositional-reasoning-a.md`](compositional-reasoning-a.md), *References*,
and [`compositional-reasoning-b.md`](compositional-reasoning-b.md), *Primary
sources*. The table below gives locators for the documents this combination
examined directly, or whose readings it adjudicated.

| Source | Locator | Read by |
|---|---|---|
| Xu et al. 2025, *Local Success Does Not Compose* (DafnyComp) | <https://arxiv.org/pdf/2509.23061> | A (full), B, **this combination (§4.1 metrics; §4.3 results; §5 failure taxonomy)** |
| Matichuk et al. 2015, *Empirical Study Towards a Leading Indicator for Cost of Formal Software Verification* | <https://trustworthy.systems/publications/nicta_full_text/8318.pdf> | A (full), **this combination (§VI, the regression paragraph; §VII)** |
| Chen et al. 2010, *Comparing Learning Algorithms in Automated Assume-Guarantee Reasoning* | <https://feihe.github.io/materials/isola10.pdf> | B, **this combination (experimental design; MSI, PCI, Gigamax and arbiter results; §7 conclusion)** |
| Cobleigh, Avrunin & Clarke 2008, *Breaking Up is Hard to Do* | <https://dl.acm.org/doi/10.1145/1348250.1348253> | A (full) |
| Hirschi 2000, MIT S.M. thesis | <http://hdl.handle.net/1721.1/88850> | A (full) |
| Klein et al. 2009, *seL4: Formal verification of an OS kernel* | <https://www.sigops.org/s/conferences/sosp/2009/papers/klein-sosp09.pdf> | A (full) |
| Klein et al. 2014, *Comprehensive Formal Verification of an OS Microkernel* | <https://sel4.org/Research/pdfs/comprehensive-formal-verification-os-microkernel.pdf> | A (partial), B |
| Baumann et al. 2012, PikeOS verification lessons | <https://arxiv.org/pdf/1211.6186> | A (full), B |
| Abadi & Lamport 1995, *Conjoining Specifications* | <https://lamport.azurewebsites.net/pubs/abadi-conjoining.pdf> | A (partial), B |
| Barringer, Giannakopoulou & Păsăreanu 2003 | <https://ntrs.nasa.gov/citations/20030107507> | B |
| Herlihy & Wing 1990, *Linearizability* | <https://www.cs.columbia.edu/~wing/publications/HerlihyWing90.pdf> | B |
| Chen et al. 2015, FSCQ | <https://people.csail.mit.edu/nickolai/papers/chen-fscq.pdf> | B |
| Mohan et al. 2018, CrashMonkey and ACE | <https://arxiv.org/pdf/1810.02904> | B |
| Fonseca et al. 2017, *An Empirical Study on the Correctness of Formally Verified Distributed Systems* | <https://homes.cs.washington.edu/~pfonseca/papers/eurosys2017-dsbugs.pdf> | A (partial) |
| Newcombe et al. 2014, AWS | <https://lamport.azurewebsites.net/tla/formal-methods-amazon.pdf> | A (full), B |
| Dafny, *Verification Optimization* | <https://dafny.org/dafny/VerificationOptimization/VerificationOptimization> | B |
| Yang et al. 2024/2025, AutoVerus | <https://arxiv.org/pdf/2409.13082> | B |
| Loughridge et al. 2025, DafnyBench | <https://namin.seas.harvard.edu/pubs/dafnybench.pdf> | B |
| DesignSkills: `plugins/design/craft/model-led-development/SKILL.md` | [link](https://github.com/Linkuistics/DesignSkills/blob/main/plugins/design/craft/model-led-development/SKILL.md) | A, B, **this combination (search for the H8 joint-finding half)** |
| Repository: `docs/formalism-findings.md` | [link](../../../../looper/docs/formalism-findings.md) | A, B, **this combination (the cost-asymmetry paragraph and M7 cross-session warning)** |
