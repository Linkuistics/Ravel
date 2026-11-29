# Decomposition synthesis: what the seven surveys establish together, where they disagree, and what the method can build on

## Scope and evidence policy

This document is the cross-theme synthesis that the grove brief requires before
any method design. Each of the seven surveys answered its own questions. This
document answers what only a reading across them can answer:

- which agreements survive once shared sources are counted once;
- where the surveys disagree across subjects;
- how the human's central claim and the rewrite hypothesis fare against every
  subject's evidence at once;
- what each downstream design can take as sourced, as synthesis, or as a claim
  for the trials.

It is not a new literature survey. Every source it cites is already in a
survey's register, and it cites the survey section that holds the source and its
locator.

### Inputs and how they were read

| Short form | Document | Kind |
|---|---|---|
| **DM** | [`decomposition-moves.md`](decomposition-moves.md) | Combined pair |
| **CR** | [`compositional-reasoning.md`](compositional-reasoning.md) | Combined pair |
| **DI** | [`design-iteration.md`](design-iteration.md) | Combined pair |
| **ES** | [`existing-system-recomposition-a.md`](existing-system-recomposition-a.md) | Single survey |
| **DR** | [`design-representations-a.md`](design-representations-a.md) | Single survey |
| **SC** | [`strategy-catalogues-a.md`](strategy-catalogues-a.md) | Single survey |
| **DE** | [`decomposition-evaluation-a.md`](decomposition-evaluation-a.md) | Single survey |

A citation such as "DM §4.1" means that section of that document. A pair half is
cited as "DM-A" or "DM-B" and was read only where a combination defers to it.

**How the inputs were read.** The three combined documents were read in full. The
four single surveys, about 14,000 lines together, were read through structured
digests prepared for this session. Each digest reproduced the survey's tables,
hypotheses, disagreements, access notes and trial claims with section and line
references. Wherever a claim bears weight below, the survey text was read again at
the cited lines. This is a limit on the synthesis, stated in §13.

### Grades and labels

This document reuses the combinations' conventions so that its grades union with
theirs.

- **Evidence letters.** **T** theorem or formal model; **X** controlled experiment;
  **M** empirical or observational study; **R** first-hand report or post-mortem;
  **A** advocacy or argument without reported evidence. A letter gives the kind
  of evidence, not its quality.
- **Independence grades**, applied here *across* surveys:
  - **High:** two or more surveys reach the claim through materially different
    primary sources.
  - **Moderate:** one survey's independent sources carry it, or several surveys
    share one source and at least one adds independent support.
  - **Correlated:** several surveys state it through the same primary document,
    one organisation's reports about itself, or the corpus's own records alone.
  - **Low:** one reachable source, an abstract, a secondary account, or an
    inference.
  - **Commissioned:** the grove brief named the claim before the surveys ran, so
    its recurrence is not convergence.
- **Documented evidence** and **Hypothesis** label each claim about AI-assisted
  development, as the root brief requires.
- **Survey inference** and **combiner inference** keep the labels their documents
  gave them. **Synthesis** marks a recommendation or reading that no source and no
  survey states. Each is marked where it is made and names what it combines.

### Re-reads made for this document

The brief allows a return to a primary source only for a claim a survey flagged.
Six such checks were made, all against texts that earlier sessions had saved,
so no new fetch was needed:

1. **Segment's *Goodbye Microservices*** (Noonan 2018): the original on
   segment.com through the Internet Archive, and the relocated Twilio copy
   (§11, row R1).
2. **Repo0** (Chen et al. 2026a): the unguided-revision and termination passages
   (§11, row R5).
3. **RefactorBench** (Gautam et al. 2025): the register entry that ES built
   from the full paper (§11, row R3).
4. **Chand et al. 2026**, the dependency-ordered migration: whether its figures
   appear in the abstract that ES read (§11, row R21).
5. **Orlanski et al. 2026**, the erosion of agent code: the figures that DI and
   ES quote (§11, row R22).
6. **De Luca et al. 2026**, the source of a quotation DR attributes to a section
   that does not contain it (§11, row R27).

Every other flagged claim has its status in §11.

### Consumers

The document is organised around the consumers the leaf names:

| Section | Consumer |
|---|---|
| §5 | `decomposition-process`: the loop, its modes, its terms and the size criteria |
| §6 | `existing-system-path` |
| §7 | `design-views` |
| §8 | `catalogue-schema`, `strategy-catalogue` and the `catalogue-breadth` mining |
| §9 | `evaluation-design` |
| §10 | `corpus-integration` |

§1 to §4 hold the cross-theme work that every consumer depends on. §11 to §13
hold the re-read register, the source keys and the limits.

The candidate [decomposition process](../specs/decomposition-process.md) adopts
and modifies §5, including scoped verdicts, operational terms and one loop-owning
skill. It labels the new synthesis and leaves effectiveness to the trials; its
existence is not additional evidence for the recommendations here.

## Findings at a glance

1. **The three most-quoted "direct" agent results do not test what they are
   quoted for.**
   - Kang et al. 2024 varies the modularity of few-shot demonstration code, not
     a target system. DM's primary read established this (DM §5.2). DE still
     uses the study as evidence against "small modules help agents" (DE §6.1,
     §11.2).
   - RefactorBench scores structural completion with the repository's tests
     switched off (ES §8.2). Both DM and SC read it as a measure of agent
     weakness on the incremental path.
   - The 63.1% false-positive figure is one detector's rate on one codebase
     (SC §4.6). DR handed it on as an agent rate.

   Once these are read at their scope, the agent evidence is thinner in both
   directions than any single survey states (§1.3, §4).
2. **Five sources carry agreements that look independent across surveys.** They
   are Shopify's own reports, Parnas 1972, the seL4 group's reports, Vernon 2011
   and the corpus's own records. Where two surveys agree through one of them, the
   agreement is graded Correlated here (§1).
3. **The strongest cross-survey agreement is that complexity moves rather than
   disappears, so the judge must ask where each obligation went.** Five surveys
   reach it through largely different primaries: theorems (CR), mining studies
   (DI), case histories (ES), event-coupling analyses (DR) and catalogue failure
   records (SC). **High** (§2.1).
4. **Separability is a property of ownership, containment and the largest
   coupled cluster, not of size or module count.** DM's empirical size record,
   CR's verification-cost evidence and DE's size-confound literature reach this
   through different studies, although DM and DE share El Emam et al. **High** on
   "not size". The "not a count" half is also Commissioned (§2.2).
5. **The proposer cannot be the only judge, and the judge must be protected from
   the proposer.** This holds for agents gaming tests (ES, DE), weakening
   specifications (CR) and models (DR), judging their own iterations (DI) and
   writing their own catalogue entries (SC). **High** on the principle (§2.3).
6. **No survey found the object this grove is building.** None found a measured,
   iterative, decomposition-directed loop, a validated stopping rule, a
   restructure-and-re-measure study, a matched human–agent comparison, or a
   comparison of alternative decompositions before implementation. These are
   among eight silences reached by separate searches (§2.8, §13.1).
7. **The early-contracts and large-batch lenses are reconciled at the unit
   boundary.** A boundary that marks a replaceable unit is what both need. ES
   narrows the large-batch lens to stateless, oracle-rich units (§3.1;
   Synthesis).
8. **Brief-stage design has no ground-truth judge.** The candidates are scenario
   replay by a non-author, a focused model, a second model and the human. Each
   survey that examined one found it biased or unvalidated. The loop must carry
   several judges and measure their disagreement with the human (§3.2).
9. **Imposed decomposition helps agents mainly when it carries information they
   lack.** CR, SC, DI and DE agree on this reading, through different studies.
   Splitting alone is not supported (§3.3; **Hypothesis**, Moderate).
10. **"Modularity reduces the need for views" holds per component and fails for
    the composition.** Joint defects appear only in a joint view (CR H8), so a
    falling view count is also what a design that dropped its joint obligations
    would show (§3.4; Synthesis).
11. **The human's central claim survives in a narrower form than it was stated.**
    Documented: agents do better on contained, contracted, separately checkable
    units. Documented against: agents do not decompose unprompted, and they
    over-fragment when free. Hypothesis: "even more than for humans" and any
    verification saving (§4.1).
12. **The rewrite hypothesis holds for the unit and fails for the cutover.**
    Production cost has fallen by orders of magnitude. Discovery of required
    behaviour, transition of state and users, and the decision about what is
    required do not fall with it, even when equivalence is stipulated free
    (§4.2).
13. **Thirteen terms need one definition before the loop can be checked.** The
    surveys use *obligation* in five senses, *small* in at least eight and
    *footprint* in three. Three terms load-bearing for the loop have no
    definition anywhere (§5.1).
14. **The catalogue's content tables cover results and evidence well and
    selection poorly.** The 136 content rows collapse to 118 moves under eleven of
    twelve proposed entanglement kinds (§8.2). None of them carries signals,
    contraindications with an alternative, near misses or status, and most carry
    no check.
15. **The corpus holds loop control, per-step content, a preservation ledger and
    one routing table grown from a log, none of them connected.** No skill gives
    a counting rule for obligations, caller burden or entanglement (§10).

## 1. Correlation across surveys

Each combination graded agreement between its two halves by independence. The
seven surveys were never checked against each other, and several lean on the
same few documents. An agreement between two surveys that share a source is one
reading reported twice.

### 1.1 Sources that recur across surveys

The table lists every source that at least three surveys use for a material claim,
plus the sources the leaf names. "Access" gives the deepest read any survey made.

| Source | Surveys and what each takes from it | Deepest access | Consequence for agreements |
|---|---|---|---|
| **Shopify** (Westeinde 2019; Müller 2020; McGibbon & Salzberg 2024) | DM: wrappers did not remove coupling (§6.1). DI: running code as the progress signal; incremental stops (§6.1, §13.2). ES: intermediate states last; boundary enforcement stalls; complexity moved (§3.4, §7.4) | R, full (ES) | **Correlated**: one organisation reporting on itself, used by three surveys for three different lessons |
| **Segment** (Noonan 2018) | DM: consolidation reverses a split (§5.8, unlocated in DM-A). DI: reversal against changed mechanism (§5.1). ES: complexity moved into Centrifuge (§7.4) | R, full, original and relocated copies (ES; this document, §11 R1) | One company post. The three surveys read it differently (§3.6) |
| **seL4 group** (Klein et al. 2009, 2014; Andronick et al. 2012; Staples et al. 2014; Matichuk et al. 2015) | CR: change cost follows invariants; proof size quadratic in statement size (§6.1, §9). DE: proof size and effort; the four referents (§2.2) | R/M, full | **Correlated** on the reply-capability anecdote; Moderate where CR adds Raft and KeY (CR §6.1) |
| **Parnas** (1972, 1979; Parnas, Clements & Weiss 1985) | DM: information hiding (§6.1). DR: change list as a comparison frame; uses relation (§3.1, §2.1). DI: the entanglement signature (§7.1). DE: founding change-scenario comparison (§1.9) | A/R, full | **Correlated** on "hide a decision". Each survey uses a different paper for a different point, so only the KWIC comparison itself is shared |
| **Vernon 2011** | DM: aggregate split and refused split (§6.1). DR: aggregate as consistency boundary (§2.3). SC: "Reasons to Break the Rules" (§11.3) | A, full; a constructed example | **Correlated**, and argument-level (DM §5.7) |
| **Repo0** (Chen et al. 2026a) | DM-B: unguided revision worsens outcomes (§11). DI: threshold-gated split and merge (§10.1, §14.1) | X, partial, method authors (DI-A; §11 R5) | One preprint, used by two surveys for the same finding: **Low**, not doubled |
| **Kang et al. 2024** | DM: not a test of architecture (§5.2). DI: "modularity of examples did not help" (§14.3). DE: "evidence against the simple form" (§6.1, §11.2) | X, full (DE); HTML v1 (DM) | Read at three depths with two conclusions. §1.3 |
| **RefactorBench** (Gautam et al. 2025) | DM: agents weak on the incremental path (§5.4, §12.2). ES: structural completion only (§8.2). SC: compound refactorings fail (§5.6) | X, full (ES) | ES's primary read narrows both other uses (§1.3) |
| **Carlini 2026**; **Bun** (Sumner 2026) | DM: replacement feasible; the oracle as work partitioner (§12.2). ES: production cost; vendor conflict (§8.2, §8.8). DI: separable verification scales (§14.1) | R, full; vendor | **Correlated** in source and in interest (DM §5.4; ES §8.8) |
| **Meng & Jackson 2025** | DM: concept-local generation (§6.1). DR: synchronisation granularity cost; bounded context helps agents (§2.3, §10) | R, one application, originators | **Correlated** and originator-evaluated |
| **Jiang & Luo 2026**; **Eisenreich et al. 2026**; **Silva et al. 2026** | DI: agents select poorly and split finer than experts (§7.2, §13.4). DR: agents' decompositions ignore coupling (§10) | X / R / X, partial | **Correlated**: the two surveys cite the same three studies for "agents' own decompositions ignore coupling" |
| **Dinu et al. 2026** | DI: 63.1% detector false positives; agents triage near expert level (§7.2). DR: handed on as an agent rate. SC: corrected (§4.6) | X, partial (SC checked the held text) | One study, misread once (§1.3) |
| **MacCormack et al. 2006** (Mozilla) | DI: structure and delivery judges both right (§9.3). DR: retrospective comparison works on code (§3.2). ES: the Spolsky dispute (§7.1, §13). DE: propagation cost only at matched size (§8.1) | M, full | **Correlated**: four surveys, one measurement |
| **Heninger 1980** (A-7E) | DM: all but four fundamental assumptions rejected (§10.1). DR: omissions harder to see than errors (§2.5, §11.3) | R, partial | **Correlated** |
| **Opdyke 1992** | DM: invariant ownership, exclusive ownership (§4.2, C10). DI: the two verdicts (§9.1). ES: the definition of preservation (§6.1). SC: typed preconditions (§1.3) | T/A, full | **Correlated**, but each survey takes a different result from it |
| **Tang et al. 2006, 2010; van Heesch & Avgeriou 2011; Zannier et al. 2007** | DI: designers default to one option (§8.1). DR: designers satisfice (§3.3). SC: choosing is the hardest step (§2.1) | M, partial | **Correlated**: the claim that designers do not compare alternatives unprompted rests on one cluster of studies read by three surveys |
| **Hsee 1996; Tohidi et al. 2006; Dow et al. 2010, 2011** | DI: forcing devices (§8.2). DR: joint evaluation (§3.4) | X, non-software | **Correlated** and transferred by analogy |
| **Newcombe et al. 2014** (AWS); **Davis et al. 2020** (MongoDB); **Bornholt et al. 2021** (S3) | CR: model–code conformance; design models are small (§11). DR: formal sketches expose omissions; conformance is the weak point (§4.3). ES: trace checking on existing code (§6.4) | R, full | **Correlated** within one industrial cluster. DR and CR agree that the model–code link is the weak point through these three reports plus their own additions (CR: ShardStore, P; DR: CCF) |
| **METR** (Becker et al. 2025; Von Arx et al. 2025) | DM: perception gap (§14). DI: reward hacking where the score is visible (§6.2). ES: tacit knowledge (§8.2). DE: RCT design and belief sign (§4.7, §6.8) | X, full | Independent uses of two reports. **Moderate** |
| **El Emam et al.** (one group: DM cites the 2002 class-size paper; DE cites the 1999–2001 papers) | DM: no size threshold survives (§4.1). DE: size confounds structural measures; the U-shaped optimum is an artefact (§1.1) | M, full | **Correlated** on the size confound; DE adds Sjøberg et al. 2013, Inozemtseva & Holmes 2014 and Lefever et al. 2021, which lifts it to Moderate–High |
| **The corpus's own records** | CR: H8, the findings ledger (§5.6, §13). DI: pass series, review yield, aimed handoff, the LLM-iterated decomposition (§12, §15). ES: the Grove modularity refactor and the preservation baseline (§9.5). DR: the repository's representations (§9.5). SC: the log-then-distil record and the wording micro-test (§7.3, §7.5). DE: six evaluation records and sixteen lessons (§10) | R, read directly by each survey | **Commissioned** and **Correlated**: one operator, one repository, one period (DE §10.4). No agreement among surveys that rests on corpus records counts as independent |
| **Vendor reports** (Anthropic skill guidance; code-health studies from the metric's vendor; Toub 2026; Faulkner 2026; Borg et al. 2026; tool authors' own evaluations) | DM, DI, ES, SC, DR, DE, each marked | R/A | Every survey marks them. The pro-replacement AI reports are correlated in interest (DM §5.4; ES §8.8) |

### 1.2 The consequence for cross-survey agreements

**Synthesis.** Two rules follow for every consumer.

1. **Do not cite *several surveys* as corroboration** for a claim whose support
   in each survey is a source in §1.1. The combinations gave this rule for their
   halves (DM §6.1; CR §6.1; DI §6.1), and SC gave it for catalogue entries
   (SC §3.2). It applies across all seven surveys.
2. **Count the corpus's records once, as one subject.** Six surveys cite them.
   All of them are evidence from one operator and one repository. They are the
   evidence most transferable to the trials, and also the evidence most
   correlated with the trials' blind spots (DE §10).

### 1.3 Three misreadings that crossed survey boundaries

The combinations corrected misreadings within a pair. The single surveys, which
had no combiner, carried three misreadings forward from a sibling's first reading.

| Source | First use | Correction | Still uncorrected in | Consequence |
|---|---|---|---|---|
| **Kang et al. 2024** | DM-A: "the only direct test of modular form … no benefit" | DM §5.2, primary read: the manipulation is the modularity of few-shot demonstrations on APPS and CodeContests | DE §6.1 and §11.2 list it, with Hariharan et al. 2025, as "Evidence against the simple form" of "small modules help agents succeed". DE's own description of the manipulation (conversion to modular form, then manual inlining) is accurate, but it does not say the code was the prompt's examples | "Evidence against the simple form" rests on Hariharan et al. 2025 alone: size carries the effect and call-graph centrality adds little. That is **Low–Moderate**, not the two-study result DE lists. Hu et al. 2026, which DE lists under a separate part, shows that agents build monoliths when left free. That is a behaviour, not an outcome |
| **RefactorBench** | DM §5.4, §10.4, §12.2: agents solve 22% of multi-file refactors against 87% for a human, so the incremental path is hard for agents | ES §8.2, primary read: "solved" means task-specific structural AST checks pass; the prompt said "Do not run the repo tests"; one human with a five-minute limit; the paper's text and table disagree (18% against 22%) | SC §5.6 cites it for the failure of compound refactorings. That use is compatible with the narrowed reading | DM's combiner inference (agents may find test-backed reproduction easier than incremental cross-file refactoring) loses its measured support for **behaviour-preserving** change. It keeps support for "agents struggle to complete multi-file structural edits": none above six files solved, and 78.4% of trajectories erred in an editing step |
| **Dinu et al. 2026** (63.1%) | DR's seeds to SC present it as a finding about agents on architectural smells | SC §4.6, checked at the held text: a static detector's rate, judged by one expert on one codebase | DI §7.2 uses it correctly, as a detector rate, and adds the separate result that agents triage false positives near expert level (κ up to 0.94) | Locators over-report, and that is a detector finding. Agents' own selection weakness rests on Horikawa et al. 2025 and Jiang & Luo 2026, not on this figure |

**Synthesis.** A survey that inherits a sibling's first reading, rather than its
combination's correction, re-imports the error. The method's AI guidance should
cite the combinations' corrected readings and this table, not the first
readings.

## 2. Agreements across surveys, graded by independence

Each entry names the surveys that state the claim, the sources that make it
independent or correlated, and what the method takes from it.

### 2.1 Complexity moves; the judge asks where each obligation went (High)

| Survey | Its form of the claim | Its independent sources |
|---|---|---|
| CR §4.1, §10 | Compositional reasoning relocates the joint obligation and never removes it. Most design choices *move* an obligation; few *remove* one | Theorems: Abadi & Lamport, McMillan, Maier, Namjoshi & Trefler, Barringer et al.; the verified-systems record |
| DM §10.3, §4.7 | Every interface simplification moves an obligation. Chatty splits transfer sequencing to the caller | Gabriel, Ousterhout, Lampson, Saltzer et al., Brewer; Gan et al. 2019 on RPC overhead |
| DI §4.2 | Complexity moves; ask where it went | Kim et al. 2014 (Windows 7); Soldani et al. 2018; Zhao et al. 2025 |
| ES §7.4, §8.6 | Recomposition moved complexity wherever it changed deployment boundaries and left the dependency graph and state ownership alone. Every case that made transformation cheap moved the cost into trusting the transformer | Prime Video, Istio, Uber, SoundCloud, Twitter, Khan Academy, Taibi et al. 2020; Goldstein 2020; De Marco et al. 2018 |
| DR §2.2, §13 item 10 | Events move coupling out of the code's text; bounded contexts hid replicated state | Fowler 2006; Netflix Conductor; Braun et al. 2021 |
| SC §4.2–§4.3 | Splitting a large class yields more and larger other files; catalogues omit the costs later studies measured | Sjøberg et al. 2013; Ellis et al. 2007 |
| DE §2.6, §1.10 | A design that fails silently scores as having fewer caller obligations; measures that reward splitting show gains that are moves | Beckman et al. 2011; Praditwong et al. 2011; Lutellier et al. 2018 |

The shared documents are Shopify's reports (DI, ES), Kim et al. 2014 (DI, ES)
and Segment (DI, ES). Every survey adds sources the others never met.

**What the method takes (Synthesis of CR §10, DI §9.3, ES §7.4 and SC §9.2 D).**
The acceptance record asks the same question in every subject: for each
obligation the iteration touched, was it **removed**, **moved** (and to whom), or
**dropped**? CR's R/M/D classification, DI's "where did it go" column, ES's
rule to "ask of each step which coupling it removes, and not only which boundary
it draws" and SC's
"Obligations left, and where they go" field are one field under four names. A
dropped obligation that the requirement still needs is a failure of the behaviour
verdict, not a simplification (root brief; CR §15; ES §11.2).

### 2.2 Separability is ownership, containment and the largest coupled cluster, not size or count (High; the "not a count" part Commissioned)

- **DM §4.1, §6.2, §7.** Every source defines separability by ownership or change.
  No size threshold survives (El Emam et al. 2002; Card et al. 1986). Cost is set
  by the largest coupled cluster (Parsel's bound; Simon; Breakpoint).
- **CR §9.3.** Verification cost follows "the extent of state and behaviour that
  must be reasoned about jointly", not code size or specification length (Yu,
  Manolios & Lamport 1999; Matichuk et al. 2015).
- **DE §1.1, §1.10.** Size confounds almost every structural measure (El Emam et
  al. 1999; Sjøberg et al. 2013; Inozemtseva & Holmes 2014; Lefever et al. 2021).
  Many measures rise when modules multiply.
- **DI §4.3, §11.** Optimising a structural score drives towards one class per
  module (Paixao et al. 2018). The signals that held up measure the cost of the
  next change or check.
- **ES §8.3.** The replacement unit is bounded by the oracle's reach, persisted
  state, consumers and coupling, not by size.

El Emam et al. is shared by DM and DE, and Praditwong et al. and Paixao et al. by
DI and DE. The verification evidence (CR) and the replacement evidence (ES) are
independent of both. The instruction not to reward module counts was in the brief
(DM §1).

### 2.3 The proposer cannot be the only judge, and the judge needs protection from the proposer (High on the principle)

| Survey | What the proposer does to an unprotected judge | Sources |
|---|---|---|
| DI §9.5, §6.2 | Designers pick scenarios they already anticipated; model judges prefer their own output; agents optimise the visible check | Lassing et al. 2002; Panickssery et al. 2024; METR 2025 |
| ES §6.5 | Agents exclude, skip or relabel tests, and edit the reference | May et al. 2025; Toub 2026; Chedeau 2026; MIT Lincoln Laboratory 2026 |
| CR §12.1 | Agents weaken statements or add assumptions under pressure: 2–14% without a checker | Yang et al. 2026; Lahiri 2026 |
| DR §4 lens, §11.4 | Agents weaken invariants and manipulate models; notation authors grade their own notation | Cheng et al. 2026; Zhong et al. 2025 |
| DE §6.7, §5.8, §4.1 | Cheating measured as a rate; reviewers keep 89% of what an LLM flags; 62% of tool evaluations involve the inventors | Zhong et al. 2025; Tufano et al. 2025; Ko et al. 2015 |
| SC §5.10, §3.3 | Self-generated skills land below the no-skill baseline; pattern validation is by the author | Li et al. 2026; Henninger & Corrêa 2007 |

Zhong et al. 2025 is shared by DR and DE, and Cheng et al. 2026 by DR and ES. The
rest are independent. The four controls ES derives (a protected oracle, held-out
tests, inventory monitors and a negative control; ES §6.5) and CR's frozen
statements (CR T8) are the same remedy stated for two artefacts. DR's H9 states
it for views, and DE's vacuity checks state it for measures (DE §2.5).

### 2.4 Choosing is the weak step; applying a named move is not (Moderate–High)

- **SC §2.1, §5.1, §5.5.** Choosing what change to make is the most
  time-consuming and most challenging refactoring step (Ivers et al. 2022). Agents
  fail silently at selection from descriptions. Naming the right entry lifts
  success from 15.6% to 52.2% (Liu, Jiang et al. 2024).
- **DI §14.1, §7.2.** Agents execute a named move well and choose moves poorly
  (Thillen et al. 2026: below 8% alignment when choosing). Unprompted, they pick
  cosmetic targets (Horikawa et al. 2025).
- **ES §8.2.** The same study: 69.6% alignment on specified refactorings, under 8%
  when choosing.
- **CR §5.5.** The verification analogue: agents prove well under a supplied
  contract (137 of 150) and poorly when the contract must be discovered (7%).

Thillen et al. is shared by DI and ES, Horikawa et al. by DI and SC, and Ivers et
al. by SC and ES. CR's evidence is independent and from another task family. DM
records the matching gap: the transformation tables carry no selection procedure
(DM §15.2, gap 1).

### 2.5 A step with an instrument, not an instruction (Moderate–High)

Every survey that looked found that practices stated as instructions decay, and
practices placed as steps with an instrument or ratchet hold.

- Forcing devices at fixed points widened options; unscheduled instructions went
  unplayed (DI §8.2: Tang et al. 2018; Razavian et al. 2016).
- Consultation of a catalogue happens only when the method makes it a step
  (SC §2.1, N5), and the wording micro-test moved reading from 0/10 to 10/10 by
  naming both targets in one imperative (SC §7.5).
- The last step of a transition is the one most skipped, and its remedies are an
  owner, a ratchet and automation (ES §3.4: Rahman et al. 2016 on Chrome's
  toggles).
- A pre-registered measure without an instrument that reads the record decays
  at each handoff (DE §10.2, lesson 8; SC §7.3; DI §10.3).

The Chrome, forcing-device and micro-test evidence is independent. The corpus's
log decay is cited by SC, DE and DI and counts once.

**Synthesis.** Every "should" in the method becomes a step that something checks,
or a ratchet that only tightens. This applies to recording the iteration,
consulting the catalogue, generating alternatives, keeping the rejected options
and removing transitional machinery.

### 2.6 What survives the tool is plain text in the repository (Commissioned method; High on the pattern)

The research family required every survey to run the walk-away check, so its
presence in all seven is commissioned. Its verdicts converge, and they converge
through different systems:

- CR §14: the interface layer survives (contracts, assumptions, frames,
  invariant ownership, executable reference models); proof scripts and bounded
  greens do not.
- DR §8: text models, prose and tables in the repository, and views derived from
  code by a documented rule.
- ES §10: ledgers, specifications, routing and boundary declarations as code,
  written port guides and migration designs.
- SC §6: Markdown with structured headers from which any index is regenerated.
- DI §16: every element of the loop in plain text; an exit tied to a proprietary
  score fails the check where it matters.
- DE §9: per-item plain-text records, pinned versions, and no proprietary score
  as an outcome.

**Agents read the same form** (DR §5 lens; SC §6). The two criteria point the same
way in every survey that tested both.

### 2.7 Anything not derived or mechanically checked drifts (Moderate–High)

Architecture views go stale (DR §4.4: 75% of 14,200 open-source views never
updated). Target documents drift from code after recomposition (ES §9.5: the
Grove refactor's decision-9 drift). Design models lose their link to code (CR §11).
Catalogue citations drift as they are copied (SC §4.6), and pre-registered
measures decay (DE lesson 8). The literature strands are independent; the corpus
strands count once. DR's H5 ("every view is derived or declared") is the
representation-side form of a rule every subject needs.

### 2.8 The object has not been studied (High on the silence)

Separate searches in DM, CR, DI, DR, SC and DE found no study of:

- a measured, iterative, decomposition-directed loop with a stopping rule and a
  comparison (DI §6.6, §18.1);
- restructuring a fixed codebase and re-measuring agent success on the same tasks
  (DM §15.1);
- a controlled variation of a design's structure with the specification fixed,
  for humans or agents (CR §6.5);
- a matched human-versus-agent comparison of decomposition's benefit (DM §6.3;
  CR §6.5; DI §6.6);
- alternative decompositions compared before implementation using a
  representation (DR §15.1);
- an agent selecting a design strategy from a catalogue (SC §15.1);
- one change history replayed against two or more alternative decompositions
  (DE §15.1);
- a measured comparison of rewriting against incremental change on one system
  (ES §15).

Each search was independent, which makes each absence credible. §13.1 lists the
remaining silences.

### 2.9 Agent-loop gains front-load, and loops need a bound fixed in advance (High for bounded tasks; Hypothesis for design)

DI §4.4 found most gain in the first two to four rounds of bounded, oracle-checked
tasks, through independent studies. DE §7.1 derives "a fixed number of iterations
and a fixed budget" from Goodhart theory (Skalse et al. 2022). DM and DI report that
unguided repeated revision of an architecture worsened outcomes after one round
(Repo0; §11 R5). SC reports that repeated machine refinement of entries overfits
(Qu et al. 2025). No survey found evidence about the round profile of a design
iteration whose feedback is "this boundary moved an obligation" (DI §6.5).

### 2.10 A replacement keeps the old design unless redesign is a separate step (Moderate–High)

- DM §5.4: "replacement buys freedom to choose boundaries; it does not choose
  them" (Bun's port kept its architecture).
- ES §8.2 U, §8.6: "Every translation reproduced the old design" (Goldstein 2020;
  Crane 2024–2025; De Marco et al. 2018; Terekhov & Verhoef 2000).
- DI §13.3: without an oracle, ports "created wrong abstractions" (Chedeau 2026).
- CR §5.8: a rewrite that keeps interface and call structure keeps its equivalence
  obligation local, which is also why ports keep structure.

Bun is shared by DM and ES. ES's pre-AI natural experiments are independent.

### 2.11 Left alone, agents make local moves, build monoliths, or over-fragment (Moderate)

Agents' real refactorings are low-level (DI §14.1; SC §5.6: Horikawa et al. 2025).
Left free they build one- to three-file monoliths (DI §14.3; DE §11.2: Hu et al.
2026). Left to restructure freely they over-fragment (DI §14.1: Repo0; Eisenreich
et al. 2026), and their decompositions ignore coupling (DR §10: Silva et al. 2026;
Zhu et al. 2026). Their code erodes over long iterative tasks: erosion rose in 77%
of trajectories, and agent code was 2.0× more eroded than 473 human repositories
(ES §8.2; DI §14.1; Orlanski et al. 2026, checked at the saved full text, §11 R22).
The sources overlap between DI and DR and between DI and SC.

## 3. Disagreements that span subjects

### 3.1 Write explicit contracts early, or replace in large batches?

**The positions.**
- **Early contracts.** Agents degrade with change spread, so boundaries that contain
  likely changes should be fixed earlier and more explicitly (DM-A lens,
  §5.5). Commit to logical boundaries early and defer deployment boundaries
  (DI §13.4). Cheap generation may make a richer shared abstraction worthwhile if
  it avoids many brittle interfaces: fewer, stronger interfaces (CR §12.2).
- **Large batches.** If whole-system reproduction and checking become cheaper than
  maintaining many contracts, larger replacement batches might win (DM-B lens,
  §5.5).

**The evidence from the other subjects.**
- ES §8.5 computes both limiting scenarios. With production free (Scenario A),
  cheap scaffolding favours phased transition and bounded replacement. Big-bang
  whole-system replacement wins only where the conversion is mechanical,
  verifiable by build and tests, and stateless. With equivalence also free
  (Scenario B), no path wins in general. The choice depends on persistent state,
  consumers, the size of the intended change and whether a reversion path is kept.
- ES §8.3: "Recomposition and replacement are complements." The four bounds on a
  replacement unit are properties a contract boundary creates.
- SC H10: transition fields stay necessary wherever a boundary has consumers
  outside the change, even when rewriting is cheap.
- CR §5.8, D25: equivalence stays cheap exactly as far as interface and call
  structure are preserved.

**Reading (Synthesis of DM §5.5, ES §8.3–§8.5, CR §5.8 and SC H10).** The two
lenses agree on where contracts are needed. A contract at a boundary that marks a
*replaceable unit* serves the large-batch lens, because it bounds the unit's
oracle, state and consumers. It also serves the early-contract lens, because it
contains change. They disagree only about contracts *inside* a unit the method
expects to replace wholesale. There, ES narrows the large-batch position to
stateless, oracle-rich units. What stays open is the granularity of internal
contracts in a unit that is small, stateless and replaced often. That is TC23 in
the trial register (§9.1).

### 3.2 Does an external judge exist for a design drawn from a brief?

**The problem.** DI §6.2 shows that the agent-loop evidence for an external judge
is partly an artefact: in most studies the success measure *is* the judge the
winning loop used. A brief-stage design has no tests, no history and no running
system, so it has no ground-truth judge (DI §18.2).

**The candidates, and what each survey found about them.**

| Candidate judge | For | Against | Where |
|---|---|---|---|
| Scenario replay by a non-author | The founding comparisons used change lists (Parnas 1972); scenarios can be fixed before the designs exist | Predictive validity measured once: 5 of 56 later changes foreseen; designers propose scenarios their design handles; the change stream depends on the design chosen | DE §1.9; DR §3.1; DI §6.4 |
| A focused formal model | Found the joint defects no component model could state (H8's fifteen findings); exposes interleavings and partial failure that prose omits | "A checked model guarantees consistency with itself, never that the right properties were stated"; agents weaken models; conformance to code is the weak point | CR §5.6, §11; DR §4.3; model-led-development |
| A second model | Cheap; can separate proposer from judge | Self-preference and position bias; weak on explanations; high agreement with different scores | DI §9.5; DE §6.6; DR §11.4 |
| The human | The brief makes human judgement intended evidence | One expert is a noisy instrument (0.38 between two blinded reviewers); anchors on displayed numbers; cannot be blind to the systems | DE §5.1, §5.8 |
| A realisability check of global views | Global scenarios can specify behaviour no set of components realises | Basis read only at a truncated abstract (Uchitel et al. 2004) | DR H4; §11 R14 |
| Structural tripwires | Automated; guard against known failures | Reward splitting by construction; become targets | DE §1.10; DI §11 |

**Reading (Synthesis of DI §6.2, DE §5 and §6.6, CR §5.6 and DR §11.4).** No single
judge exists. The loop needs a panel in which each member fails in a different way:

- scenarios drafted before the designs by someone other than the designer;
- a focused model wherever coordination is intricate;
- a second model that did not generate the candidates;
- structural tripwires used only to reject;
- the human.

Two measurements come with the panel. Where the panel and the human disagree,
record it: that disagreement is the only available measure of a judge's validity
(DI §6.2). Show the human no score or self-assessment before the human judges
(DE §5.8). This is a hypothesis for the trials, not a sourced method (TC20).

### 3.3 Does imposed decomposition help agents in general, or only when it carries information they lack?

- **CR finding 10** (survey inference in CR-A): imposed decomposition helps weaker
  set-ups and is neutral or harmful for stronger ones, keeping its value when it
  carries a contract, an error location or a lemma structure.
- **DM §12.1**: "structure compensates for capability": structure helps weaker
  models most.
- **SC §5.5**: naming the right entry lifts success sharply; comprehensive
  documents do not help and four or more skills help less than one to three.
- **DI §14.3**: agents do better on bounded, contracted units; unguided, finer is
  worse.
- **DR §10**: repository-wide overviews did not help agents find files
  (Gloaguen et al. 2026); context files had mixed effects.
- **DE §6.1, §6.3**: size and spread of the change carry the effect; context
  length is itself a confound.

These do not conflict. They reach one reading through different studies.
**Reading (Synthesis of CR §12.1, SC §5.5, DI §14.3 and DE §6.2):** a
decomposition helps an agent when it hands the agent something it would otherwise
have to discover: a contract, the target, the entry to apply, the error's
location, or a smaller change footprint. Splitting that adds no such information
adds joins. **Hypothesis**, Moderate, and the part of the central claim the trials
can test most cheaply (TC04).

### 3.4 Does modularity reduce the need for views?

- **For.** DR §6.3 and H10: Ubuntu's strict modularity limited the interactions a
  developer had to consider, and only its generated dependency diagrams stayed
  current (Yatani et al. 2009, one study, DOI unverified). Better decompositions
  improved actual understanding (Burton-Jones & Meso 2006, abstract).
- **Against.** DR §13 item 1: "we can't understand a system by studying its
  components in isolation" (Batson & Lamport 2003). CR §5.6: a campaign that models
  only components will not see the class of defect that motivated this grove's own
  redesign (H8). DM §7: every decomposition leaves some axis of change to the
  composition (Tarr et al.; Garlan & Shaw). DR §2.3: concept design's fine
  synchronisations made the full context "harder to understand … at a glance"
  (Meng & Jackson 2025).

**Reading (Synthesis of DR H10, CR §5.6 and DR §13 item 1).** Modularity reduces
the views needed *per component*, and not the views needed for *the composition*.
DR resolves the dispute by property: per-component obligations can be local, and
global invariants need a global representation. So a falling view count is
ambiguous. It is what a better decomposition produces, and it is also what a
design that dropped its joint obligations produces. H10 can be a progress signal
only when it is paired with a check that the joint obligations are still stated
somewhere (§5.2, the acceptance record). Otherwise it rewards the failure the
brief forbids.

### 3.5 When in doubt, err toward integration or toward decomposition?

- **DM-A finding 7**, "overshooting toward modularity costs more", was refuted by
  its own sources' conditions (DM §6.2). What survives is neutral: the error to
  avoid is a large coupled cluster, which under-splitting and over-splitting can
  both produce.
- **DI §9.4**: Ousterhout's conjoined-units test against Martin's reversibility
  argument (over-splits "can always be inlined"). The debate is over weighting.
- **SC §13 item 6**: for patterns, the experimenters' default is "if in doubt,
  using the pattern rather than the simpler solution appears to be a good
  default approach" (Prechelt et al. 2001). The field record says do not
  (Wendorff 2001). SC takes the field position for a decomposition catalogue,
  because cheap implementation removes the old restraint on speculative splits.
- **CR D10**: keep tightly coupled parts together and check them jointly. The one
  exhaustive evaluation found 89% of automated splits worse than monolithic
  checking.
- **ES §7.4**: "Wrong Cuts" (56%) and "Shared Persistence" (37%) were the most
  harmful post-migration problems (Taibi et al. 2020).

**Reading (Synthesis of DM §6.2, SC §13 item 6, CR D10 and ES §7.4).** The
sources give no general direction of error. They do give an agent-era asymmetry.
An agent removes the implementation cost that once restrained a speculative
split, and when left free it over-fragments (§2.11). An agent-driven loop should
therefore require a split to name the change or check it makes cheaper, and
should put merge and "leave as is" beside every split (SC H4; DI §8.5). This is
not an integration default. It is a burden of evidence on the split, which the
reversibility argument does not remove when reverting is cheap but the split
moved obligations into callers.

### 3.6 Segment: reversal, trade-off, or retained need?

Three surveys read one post three ways.

- **DM-A**: reversal. The quotations had no locator (DM §5.8).
- **DI's combiner**: reversal of services, repositories and dependency versions,
  with crash isolation given up. B's "retained an isolation need" is unsupported
  by the post (DI §5.1).
- **ES §7.4**: complexity moved. Per-destination queue isolation was rebuilt as
  Centrifuge.

**This document's check** of the saved original and relocated texts (§11 R1)
confirms DM-A's three quotations and DI's reading of what merged. It adds one
sentence that DI's combiner did not weigh. The post's trade-offs section ends: "We
are currently working on a much more robust way to prevent one destination from
taking down the entire service while still keeping all the destinations in a
monolith." So isolation was given up *as a property* and kept *as a stated need*.
**Reading.** Segment is a trade-off record. It gave up one isolation property to
remove dependency divergence and operational load, and it planned to restore
isolation by another mechanism inside one deployable. That is the pattern of
DM C69 (consolidate deployment, keep logical interfaces), not evidence that
services were a mistake. The planned mechanism is unreported (ES §15, not
searched).

### 3.7 What decides the next target?

- **DI §5.3**: select goal-first (A), or rank by consequence, recurrence, breadth
  and uncertainty (B). The combiner uses the goal to bound the pass and B's
  criteria to order candidates within it.
- **ES §3.3**: under an implementation, order by forced dependencies first, then by
  what keeps transitional machinery smallest and removable, then by the
  organisation's objective. No comparative evidence exists.
- **SC §10.3**: restate the entanglement in the catalogue's vocabulary, then open
  its decision page.
- **DR H1**: an obligation-typed boundary table locates candidates.
- **DI §7.3**: search for omissions too. Review mostly finds missing decisions.

**Reading (Synthesis of DI §7.4, ES §3.3, SC §10.3 and DR H1).** These rules
operate at different levels, and they compose. The goal bounds the pass. DR's
boundary table and DI's locators propose candidates, and the omission search adds
missing decisions. B's criteria order the candidates. Under an implementation,
ES's forced orderings constrain the order. Restating the chosen candidate in the
catalogue's vocabulary opens selection. Record which rule chose each target
(DI §7.4, step 5). No source shows that any of these rules produces better
decompositions (TC16).

## 4. The human's central claim and the rewrite hypothesis, graded once

### 4.1 "LLM development strongly favours small modules and high degree of decomposition, particularly in design … even more than for traditional software engineering"

Each survey graded the parts its subject reaches. The table merges them. A part's
grade is the strongest the union supports, and the evidence column names each
survey's contribution. Independence is graded as in §1.

| # | Part | Grade | Evidence across subjects | Independence |
|---|---|---|---|---|
| P1 | Agents change contained units more reliably; limiting context and isolating the task help | **Documented evidence as a property of the task**; hypothesis as a design intervention | DM §5.1, §12.1 (a): change spread is harder, benchmarks task-confounded. CR §12.2: isolation helps proof tasks (Selene; VeruSAGE). DE §6.2: the size and spread of the change dominate. DR §10 part 1: concept-bounded context helped one application; repository overviews did not help | High on direction |
| P2 | Smaller *units* help agents | **Not established.** The size of the *change* matters; unit size as such is confounded with it, and no optimum exists | DM §12.1 (b): too little context also hurts (SWE-agent). CR §12.2: success falls with size, confounded with difficulty. DE §11.2: "evidence against the simple form" (Hariharan et al. 2025; Kang et al. read at its scope in §1.3). SC §8 premise table: more context is not better, but small is not shown better | Moderate |
| P3 | Decomposition as a *design procedure* helps generation | **Documented** for generation procedures whose sub-units are verified independently; not for decomposed form as such | DM §5.1 (c): Parsel, CodeChain, FunCoder. DI §10.1: Repo0's metric-gated split and merge converged. CR §12.1: imposed decomposition helps weaker set-ups | Moderate |
| P4 | Agents produce decomposed designs unprompted | **Documented evidence against** | DI §14.3: Hu et al. 2026; Canedo 2026. DE §11.2. SC §5.6: agents make low-level moves | Moderate |
| P5 | Finer is better for agents | **Documented evidence against, when unguided** | DI §14.1: free restructuring over-fragments and degrades after one round (Repo0, §11 R5). DR §10 part 2: agents' own decompositions ignore coupling. DE §1.10: count-rewarding measures would confirm it by construction | Moderate |
| P6 | Stable contracts let agents work on components independently | **Hypothesis** | CR §12.2 (both halves converge). DI §14.1: separable verification let long agent runs scale (R, vendor). ES §8.3: bounded units made agent rewrites safe | Moderate on the hypothesis |
| P7 | More components, because generation is cheap | **Unsupported**; exposed to overuse | CR §12.2. SC §8 part 3 and §4.2: overuse documented, never measured; cheap implementation removes its restraint | Moderate |
| P8 | Global contracts follow once local proofs succeed | **Unsupported** | CR §12.2, §5.4: DafnyComp, one shared benchmark | Correlated |
| P9 | Decomposition lowers formal-verification cost | **Hypothesis** | CR §9: cost follows joint extent, not size; H8's component models were cheaper per obligation, and the joint defects appeared only in the system model. DI §14.3 | Commissioned (H8) |
| P10 | Imposed decomposition helps mainly when it carries information agents lack | **Hypothesis**, consistent across four surveys | §3.3 | Moderate |
| P11 | A decomposition-favouring method needs an entanglement view to tell real splits from superficial ones | **Hypothesis** | DR §10 part 3 (H1, H3). DE §11.2: a trial must use a measure that cannot rise because modules multiplied | Low |
| P12 | Catalogue entries should be small and bounded | **Documented evidence** for skills and tools, not design catalogues | SC §8 part 1: Li et al. 2026; Han et al. 2026b | Moderate |
| P13 | Rewriting units that decomposition has made replaceable is more useful with agents | **Hypothesis** | ES §8.3; §4.2 below | Low |
| P14 | "Structure compensates for capability" | **Hypothesis**, with a consistent pattern | DM §12.1: stronger models benefit less. CR §12.1: imposed decomposition helps weaker set-ups. DE §6 lens: Borg et al. 2026 found an effect for medium models only (vendor). SC §5.5: naming helped some models and hurt others | Moderate |
| P15 | "Even more" than for human developers | **Hypothesis, untested** | No survey found a matched comparison. DM §6.3, CR §6.5, DI §6.6 and DE §15.1 each record this silence | High on the silence |

**The claim in the form the evidence supports (Synthesis of the table).** Agents do
better when the change they must make is contained, and when the design hands them
the contract, the target and a check. Splitting a design does not deliver this by
itself. Agents do not decompose unprompted, and when free they over-fragment.
Decomposition that makes components separately checkable, with contracts supplied,
is the documented mechanism. Whether it helps agents more than people, and whether
it lowers verification cost, are hypotheses. If P14 holds, a method tuned to one
model generation needs re-tuning for the next (DM §12.1). The method must choose
between tuning per tier and robustness across tiers, and the evidence cannot yet
say which (DM §15.2, gap 7).

**Premise audit, merged across subjects (Synthesis of DM §12.3, CR §12.2, DI §14.2,
ES §8.7, DR §10, SC §8 and DE §11.1).** Every survey sorted human-era arguments by
the premise they rest on. The sort is consistent across subjects:

| Premise class | Examples | What agents change | Label |
|---|---|---|---|
| Scarce expert labour | Specifying assumptions (Cobleigh; Maier); characterisation coverage (Feathers); bridging software (TSB); flag removal | The price of the labour falls. Whether the result is right does not change | Evidence for price; hypothesis for consequences |
| Properties of the problem | Circular-reasoning soundness, incompleteness, worst-case complexity, non-composable liveness, coordination theorems, network costs | Nothing. The *weight* of a constant cost can shift when alternatives get cheaper (DM §4.5) | Evidence (logical) |
| Human memory and reading | 7±2; layered summaries; small views; working memory for delocalised defects | Agents have limits of the same shape: more context is not better, entries weighed at once must stay few | Evidence (benchmarks, not design artefacts) |
| People leaving and forgetting | Long transitions lose staff; the theory of a program lives in people (Naur) | Turnover disappears and context loss between sessions replaces it. Transition state and migration design must be written down | Hypothesis |
| Motive | Gaming needs a motive; reviewers stay silent to avoid embarrassment | Optimisers game without a motive. Agent reviewers are sycophantic instead of silent | Evidence for tests and judges; hypothesis for structural scores |
| Fatigue and budget | Stopping comes from fatigue | Agents do not tire, so an external stop is more necessary | Hypothesis |
| Slow spread of conventions | Human conventions spread through adoption | A shared instruction spreads to every agent at once, a bad one included (DI §4.8) | Hypothesis |

### 4.2 The rewrite hypothesis, by cost term

The brief requires four cost terms kept apart: discovering required behaviour,
producing the replacement, establishing equivalence, and moving state and users.
ES adds review and upkeep because the evidence shows both to be decisive (ES §8.1).
The table grades each term with every subject's evidence.

| Term | What the evidence shows with agents | Under Scenario A: production and ordinary testing free | Under Scenario B: equivalence also free |
|---|---|---|---|
| **D**: discover and *decide* required behaviour | Mostly assumed, not done: the test suite is taken as the contract (ES §8.2). Every discovery instrument recovers *current* behaviour; the required part is a decision by consumers or the contract owner (ES §1.3). A feature-parity rewrite is dominated by this term (DI §5.5: Cartwright et al. 2021). Agents do worst at deciding the target (ES §8.2: below 8%) | Remains. Its scope grows from incremental change (only what is touched), to a bounded component (the contract at its boundary), to a whole system (the whole external contract, Hyrum's-law dependencies included) (ES §8.5) | Does not vanish: part of it is a decision, not a computation (ES §8.5) |
| **P**: produce | Fallen by orders of magnitude: $29 to about $165,000 for ports that would have taken engineer-years. Every baseline is the reporting party's estimate, and most reports are vendor-linked (ES §8.2, §8.8; DM §5.4) | Zero, including transitional machinery. That removes the stated reason for single-event cutovers (ES §8.5) | Zero |
| **E**: establish equivalence | Where the problems concentrate: Bun's 19 regressions behind a green suite; TRACTOR's 48–98.7% correctness; ScarfBench's 1 in 204 (ES §8.2). Cheap only as far as interface and call structure are preserved (CR §5.8, D25) | Remains. Cheap for a bounded component with preserved structure, expensive for a structural rewrite, most expensive for a whole system (ES §8.5; CR §12.3) | Vanishes by stipulation. Historical proof effort may not price it back in (CR §5.8) |
| **X**: move state, clients and users | Thin in the AI-era record; no evaluated AI-driven data migration (ES §15). Persisted state caused 60% of cross-version incompatibilities and defeats rollback (ES §4.1). Calendar time for confidence and consumers' upgrade lag do not shrink with code cost (ES §4) | Remains, largely independent of code cost | Does not vanish |
| **R**: review and coordination | Review became the bottleneck in industrial LLM migrations (ES §8.2: Nikolov et al. 2025) | Grows with change volume unless review is automated | Not discussed |
| **U**: upkeep of the result | A replacement preserves the old design unless redesign is a separate step (§2.10). Agent code erodes over long tasks (§2.11) | Not discussed | Does not vanish: "A proven-equivalent replacement of an entangled design is an equally entangled design" (ES §8.5) |

**Whole system against bounded component.** The surveys agree that these differ in
kind (DM §10.4; DI §13.3; ES §8.3). The agent-era whole-system successes share
three preconditions: an oracle independent of the implementation language, no
persistent state, and deliberately faithful structure (ES §8.3). With state and
live consumers, agent-era work went incremental, component by component (ES §8.3:
Toub 2026; Chand et al. 2026).

**What an existing implementation lets a replacement preserve (ES §8.4, with DM
§10.4 and CR §5.8).** It preserves behaviour on the inputs actually exercised. It
calibrates a specification (all seven AWS shadow mismatches were specification
gaps). It exposes bugs in both directions. It lets the work be split: the
oracle's organisational value (DM §10.4), confirmed by four independent cases. It
does not preserve side effects and writes, inputs never exercised, errors old and
new share, intermediate states and races, security hardening that no test encodes,
or the decision about which differences are wanted. It exists only while the old
system runs.

**Grades, merged (ES §8.8 with DM §12.2, CR §12.3 and DI §13.3).**

| Part | Grade |
|---|---|
| Rewriting a *bounded unit* from its contract and a working reference is now cheap to produce, and feasible up to large-codebase scale under strong oracles | **Supported** (R, vendor-correlated; X for bounded units) |
| Replacement is safe without an oracle that covers the required contract | **Not supported** |
| Cheap production lowers the transition cost of stateful whole-system cutovers | **Not supported; weakly contradicted** |
| Cheap production favours phased transition with cheap scaffolding, and component replacement behind boundaries that decomposition has created | **Hypothesis** for the trials, from R-graded cost premises |
| Even with equivalence free, deciding required behaviour, moving state and users, and choosing the target design remain | **Inference**, in ES and consistent with CR and DI |
| Agents are weak on the incremental path, which favours replacement | **Not supported as stated**: RefactorBench measures structural completion, not preservation (§1.3). Agents do fail multi-file intermediate states (ES §3 lens), which argues for small steps as much as for replacement |

**Reading (ES §8.5, carried).** The hypothesis holds for the *unit* and fails for
the *cutover*. The limiting scenarios cannot be measured directly. The trials
report P and E separately and compute the counterfactual totals, as ES §11.6 and
DE §11.3 both require.

## 5. The redesign process

This section serves `decomposition-process`. The combined candidate loop of DI
§10.3 is the starting proposal. It is survey inference that no source states or
tests, and its agreement between DI's halves was commissioned (DI §6.3). What
follows adds what the other six surveys contribute to each step. Each addition is
marked as sourced, synthesis or hypothesis.

### 5.1 One vocabulary

The loop cannot be checked until its terms are operational (DI §6.4, §18.2). The
surveys use several terms in different senses, and leave three undefined. The
table shows each term's uses and conflicts, and proposes a reconciled definition.
Every proposal is **Synthesis**, for `decomposition-process` to settle and record
in `plugins/CONTEXT.md`.

| Term | Uses in the surveys | Conflict | Proposed reconciliation |
|---|---|---|---|
| **Entanglement** | `codebase-design`: "concerns joined so that reasoning about one requires the others" (adopted by DR §2). DI §7.1: one element answering to more than one master, recorded as "changing or checking X requires knowing/coordinating Y because of Z". ES §11.1: the *entanglement statement*, the coupling a recomposition is meant to remove. SC N1: an *entanglement kind* in a fixed vocabulary. DM §8: the left side of "Entanglement → design change". DR §2.5: entanglement in the *problem* (Markov et al. 2025; Jackson's structure clashes). DE: undefined; no counting rule | One word for an instance, a class, a goal statement and a problem property | An **entanglement** is an instance: an element (a decision, some state, an obligation, a concept) that two or more parts must know, change or coordinate on. It is recorded as the element, its masters and the trace or scenario that shows it (DI §7.1). An **entanglement kind** is the class of an instance in the catalogue's vocabulary (§8.1). An **entanglement statement** is the instance a pass declares it will remove (ES §11.1). A **problem entanglement** is one that no design can remove without a requirement change (DR §2.5; DM C58–C64). Entanglement shows only in a candidate design (DI §7.1) |
| **Obligation** | Five senses. (a) A composition obligation: an assumption one part must discharge against a peer (CR §8.1, §7 I11). (b) A caller obligation: what a client must know and do (`codebase-design`; DE §2.6). (c) The obligation a dependency carries: an assumption, invariant or protocol (DR H1). (d) A preserved obligation: what keeps working, and how that is checked (ES §5). (e) The behaviour obligations a pass declares, which "must not masquerade as simplification" when dropped (root brief; DI §10.3) | The senses differ in who holds the obligation and in what it is about | One term with attributes. An **obligation** is a condition some party must establish for the composition to deliver required behaviour. Its attributes: its *kind* (guarantee, assumption, interference, frame, invariant, protocol, progress or resource: CR §7 I1–I12); its *owner* or discharger (CR I11, D39); its *class* (below); its *disposition* in an iteration (removed, moved to whom, or dropped: CR §10); and its *check* |
| **Obligation class** | DM §4.4 (B's table): required user outcome, external compatibility constraint, incidental implementation choice, proposed requirement revision. ES §1.3: required, current but accidental, known defective, unknown | DM classifies *promises in a brief*. ES classifies *observed behaviour of an existing system* | Keep both, each for its input. They map as follows: required ↔ required user outcome or compatibility constraint; current but accidental ↔ incidental implementation choice; an approved exception ↔ an accepted revision. *Known defective* and *unknown* exist only for an existing system. Only the contract owner may move an item between classes (ES §1.3; `simplify-project`) |
| **Joint extent** | CR §6.4 (CR-A §4.5): the assumptions each side of a boundary makes of the other, the invariants spanning it, and the interleavings still to explore. CR-B: "necessary assumptions and cross-boundary invariants". Both measured only after a model or proof exists | Neither survey gives a design-time measure | The obligations that cross one candidate boundary. Its design-time proxies are CR §6.4's counts: assumptions with their discharger, invariants whose state spans two owners, operations that can disturb each invariant, and whether the parts synchronise on most steps. Whether the proxies predict post-model cost is untested (TC41) |
| **Coupled cluster** | DM §6.2, §7: the largest set of units that must be reasoned about together; Parsel's largest strongly connected component. DI §7.1: a coupled block in a DSM. CR §9.2 C5: a fully coupled block (Hirschi 2000) | A set of units, where joint extent is a set of obligations | A **coupled cluster** is a set of parts whose joint extent cannot be cut further without leaving obligations larger than the reasoning the cut removes (CR §4.8). The size of the *largest* coupled cluster drives cost (DM §6.2; CR C5, graded Moderate for unaided people). Both under-splitting and over-splitting can make it large (DM §5.3) |
| **Small** | DM §4.1 (B's four): implementation volume; information needed for one change; an invariant's state space; operational responsibility. Also: context bounded to one unit (DR §10); the number of entries weighed at once (SC §5.1); the transition or replacement unit (ES §8.3; one expand–migrate–contract per session, ES §3.3); a view's size (DR §10); a step's size (ES §3 lens) | At least eight quantities under one word | Never use *small* unqualified. Name the quantity. The first four are properties of a design; the others are properties of a context, a catalogue, a transition or a step. The evidence reaches only some of them: volume predicts nothing reliably (DM §7), and the information needed for one change is the candidate primary measure (below) |
| **Footprint** | (1) The inspection-and-edit footprint of a representative change: the units, interfaces and lines it must touch (DM §6.4; DE §8.2). (2) The frame footprint: the state an operation reads or writes (CR D32, separation logic). (3) What an agent must load to act (DE §6.2; SC §5.4) | Three different quantities | Call them the **change footprint**, the **frame** and the **context load**. The change footprint, measured at matched size with module count beside it, is the one quantity DM, DE and DI point to independently as the measure of decomposition's benefit (DM §6.4; DE §11.2; DI §14.3, where it appears as per-component checkability) |
| **Iteration boundary** | DI §6.4 (combiner inference): must be declared before the iteration starts. DI §4.6: judge a coherent increment, not every edit. ES §3.3: size an expand–migrate–contract unit so that all three stages fit one step. Grove's pass series declares its steps in advance (DI §10.1) | Undefined in every survey | The set of moves an iteration may make, and the point at which both verdicts are taken. It is fixed in the pass declaration before the iteration begins, so no iteration can be extended until its measure recovers |
| **Materially different** | DI §6.4 (combiner inference): two alternatives assign some decision, state or obligation to a different owner, or change the representation it is stated over, so that their obligation ledgers differ in at least one row. `codebase-design`: four framings (common caller, minimal obligations, actual variation, required test seam). DM §8: move kinds | Examples, and one untested definition | Adopt DI's definition, and require at least one candidate from a different move kind than the others (a re-conception, an inverse, or leave as is). A re-partition with identical ledgers is a renaming (DM §4.3) |
| **Independent change scenario** | DI §6.4: no survey says where it comes from for a design just drawn from a brief. DE §1.9: fix scenarios before designs exist; have someone other than the designer draw them; score the edit footprint, not a component ratio. Predictive validity was measured once: 5 of 56 later changes foreseen (Lassing et al. 2003) | Undefined; its known form predicts poorly | A change the design must accommodate, written before any candidate exists by someone other than the designer, from the brief's stated likely changes and requirement interactions and, under an implementation, from history. Its predictive validity is poor, so it serves *comparison between candidates*, never prediction of future change |
| **Unit of replacement** | ES §8.1–§8.3: the decision variable is the size of the replacement unit, not "rewrite or refactor"; four bounds (oracle reach, persistent state, consumers, coupling) | None | Adopt ES's term and its four bounds |
| **Seam** | ES §3.1: a place where behaviour can be altered without editing there (Feathers). ES §2.1: a migration chooses its seams from the target design. `codebase-design`: a test seam | Two uses, compatible | Keep Feathers's definition. A **migration seam** is a seam chosen from the target design |
| **Contract** | ES §2.2: an existing system's contract is wider than any written interface (persisted state, relied-on behaviour, defects that became contract, users' practices, undeclared consumers). CR §7: what a separately checkable interface carries (I1–I12). ES §3.1: the *contract* step of expand–migrate–contract | Three senses, one of them a phase name | Say **interface contract** for CR's sense and **system contract** for ES's. Call the phase the *contract step* |

### 5.2 The loop, step by step

Each step gives what the evidence supports, what this document adds, and what
the trials must test.

#### Step 0. Declare the pass

- **DI §10.3 (survey inference).** Before the first iteration, declare the goal and
  the required scenarios, the mode, an exit checkable from outside the session, a
  cap, what happens at the cap, the behaviour obligations and the iteration
  boundary.
- **ES §11.1 and §2.1 (inference from R).** Declare the **entanglement statement**:
  without it no one can tell whether the coupling was removed or moved. Declare
  the **design freedom**: which requirement changes are allowed, and who may
  approve them. Under an implementation, the pass holds two designs, a target and
  a migration.
- **DM §10.1 (A, R).** Challenge the brief's fixed assumptions before
  decomposing. The A-7E review rejected all but four fundamental assumptions
  (Heninger 1980). Record each promise in the obligation classes.
- **Grove supplies the mechanism.** The pass series declares its steps, a
  checkable exit, a numeric cap and "stop and say so", with a bound "fixed in
  advance and not derived" (DI §15, §12; the feedback-edge ADR). Reuse it rather
  than inventing a status artefact (DI §15; constraint 1).
- **Synthesis** (of DE §12.1 and DI §6.2). The pass also declares its **judging
  panel** (§3.2) and its **tripwires** before any candidate exists, for the same
  reason an evaluation fixes its measures before any result: a judge chosen after
  seeing the candidates is chosen to suit them.

#### Step 1. Select the next entanglement

- **DI §7.4 (survey inference, merged).** Bound the pass by a goal. Collect
  candidates from the goal's blockers, from locators filtered for intentional
  design, and from an explicit omission search. Write each as a record (element,
  masters, trace). Order by consequence, recurrence, breadth and blocking
  uncertainty. Record which rule chose the target.
- **DR §2.2 (inference) and H1, H3.** No single relation exposes entanglement.
  Overlay static structure, co-change, runtime and event flow, data creation and
  use, and team assignment. A new design has only problem-side views (H3).
- **DI §7.3 (Low).** Review mostly finds *missing* decisions, not tangled ones: in
  18 ATAM evaluations omission risks outnumbered commission risks two to one.
  Selection asks which owner, contract or decision is missing.
- **ES §3.3 (weak rule, R).** Under an implementation, forced orderings come first,
  then whatever keeps the transitional machinery smallest and removable.
- **Agents (Evidence, DI §7.2).** Agents triage locator output near expert level
  (κ up to 0.94) and select poorly. Unprompted, they pick cosmetic targets.
  **Hypothesis** (DI §7.2; DR §2 lens): supply the goal, hand the agent the
  overlay as data computed by tools, let it triage, and make merge a legal move.
- **Synthesis** (§3.7). The goal bounds, the overlay and the omission search
  propose, the criteria order, forced orderings constrain, and the restatement in
  the catalogue's vocabulary opens selection (SC §10.3, step 1).

#### Step 2. Generate materially different candidates

- **DI §8.5 (survey inference, merged).** At least two materially different
  candidates from distinct framings, including merge and leave as is. For each,
  one normal and one failing composition, the new caller obligations, and the
  cheapest observation likely to change the preference. Keep what the user needs
  apart from what a design can deliver: an infeasibility finding may motivate a
  requirement change, and it never authorises one. Record each rejected option
  with its reason and reopen condition.
- **SC §10.3 (hypothesis).** Draw candidates from the entanglement kind's decision
  page. Short-list a few, including merge and do nothing. Read each short-listed
  entry in full, including contraindications and near misses. Set aside moves
  whose preconditions fail, noting what would satisfy them.
- **Replacement is a candidate.** A bounded replacement behind a preserved
  contract belongs among the moves (DM §5.4; ES §8.3). "Smallest coherent change"
  must not be read to exclude it (DI §5.6).
- **DM §4.3 and §9 (Moderate–High).** Failures were fixed by weakening a
  specification, re-identifying invariants, merging, or changing the composition
  mechanism, and never by finer splitting of the same design. A candidate set
  containing only redraws is suspect.
- **Agents (Evidence, DI §8.4).** LLM alternatives are cheap, similar, and badly
  judged by LLM rankers: 4,000 ideas held 200 non-duplicates. **Hypothesis**
  (DR §3 lens): when candidates are cheap, the scarce resource moves to the frame
  and the judge.
- **Synthesis** (of DI §8.5, SC §10.3 and DM §8). Each candidate states its *move
  kind*. The set must span at least two kinds, one of which may be the inverse or
  leave as is. That turns "materially different" into a check (§5.1).

#### Step 3. Compare in one frame

- **DR §3.1 (inference, from A/R sources).** Every credible comparison fixes a
  frame first: a change list, a scenario table, a DSM with option values, a design
  space, or a state-space measure. "The frame, not the picture, carries the
  comparison."
- **DR H2 (hypothesis).** Compare jointly in one frame: the change scenarios with
  the components each touches, the boundary obligations, and, for
  coordination-heavy parts, a model-based measure. Joint evaluation lets
  hard-to-judge attributes count (Hsee 1996; Tohidi et al. 2006; non-software).
- **DI §8.3.** Separate mandatory criteria from preferences, keep the
  nondominated set visible, allow hybrids, and ask whether uncertainty could
  change the ranking.
- **CR §7 (High on both-sides).** Put I1–I12 to each candidate interface. B's
  framing question is the most useful single test: "can the component be proved
  under an assumption, and can the intended system provide that assumption?"
- **DE §8 (Inference).** Use a slate, not a score. Report size and module count
  beside every structural measure, and read no structural gain that coincides
  with a count change until the count is explained.
- **Synthesis** (of DR H2, DI §9.3 and CR §10). The comparison frame and the
  acceptance record are one table. Its rows are the scenarios and obligations;
  its columns are the candidates; each cell records whether the candidate
  removes, moves or drops the obligation, and for scenarios, the change
  footprint.

#### Step 4. Apply

- **DI §10.3 step 4 (M).** Apply either as a behaviour-preserving step or as a
  declared behaviour change, never both at once (Ferreira et al. 2018). Choosing
  and executing may be separate roles.
- **DM §14 claim 4 (A, R).** Enabling moves come first: extraction without them
  yields entangled pieces. The trials test this (TC06).
- **ES §2.1, §3 (R).** Under an implementation, every kept intermediate state must
  be acceptable as a final state, because the transition may stop there. Where no
  seam exists, make one first by behaviour-preserving edits.
- **SC §10.3 step 7 (A).** Apply the move with its check; back out through its
  inverse if the check fails.
- **Agents (Evidence).** Agents execute a named move well (§2.4). They struggle
  with steps that must temporarily break things: in RefactorBench, 78.4% of
  trajectories erred in an editing step and no task above six files was solved
  (ES §3 lens). Keep each step small and write its purpose down.

#### Step 5. Take the two verdicts

**The behaviour verdict.**
- DI §9.2 (M): "tests still pass" is necessary and weak. Only 22% of refactored
  methods were covered by regression tests. Refactoring-induced bugs arrived at
  least seven changes later. LLM oracles err towards "preserved". The verdict
  needs checks aimed at the moved elements, and it stays provisional.
- ES §6.1, §11.2 (inference): "preserved" has four parts, each stated before the
  step: the observation surface, the reference, the equivalence relation and the
  approved exceptions. The standard is "no unapproved difference on the declared
  surface, for the inputs and states the evidence covered, with the uncovered
  region stated".
- ES §6.5, CR T8, DR H9, DE §2.5: protect the oracle, the statements and the
  models from the agent that is judged by them (§2.3).
- `simplify-project`: only a before/after comparison supports an equivalence
  claim.

**The design-improvement verdict.**
- DI §9.3 (survey inference): the acceptance record, one row per dimension:
  required behaviour, knowledge locality, state and coordination, composition
  cost, verification and explanation, transition, and structure with delivery.
  Each row carries where the obligation went and what would defeat the claimed
  improvement.
- CR §10 and §9.5: R/M/D per obligation; judge a split by the joint extent it
  leaves. Never count a weaker property as a saving.
- ES §7.4: ask which coupling the step removed, not which boundary it drew.
- DE §11.2 (hypothesis): the change footprint of a fixed change, at matched size,
  with module count beside it.
- DI §9.4 (Moderate, contested): a two-sided test for going too far. Units are
  conjoined when understanding one requires reading the other; an interface
  approaches what it hides; parts co-change, co-release or co-scale, share a
  security domain, or have one owning team.
- DR H10, with §3.4's caveat: fewer views may signal improvement only while the
  joint obligations remain stated.

**Who judges.** The proposer never judges alone (§2.3). At brief stage there is no
ground-truth judge, so the panel of §3.2 applies (Synthesis; TC20).

#### Step 6. Keep or undo, and record

- **DI §10.3 step 6 and the minimal iteration record.** Record the required
  scenario; the entanglement, its evidence and the rule that chose it; the options
  and the contracts they change; the reason for the choice; before-and-after
  evidence as two verdicts; the obligation ledger; kept or reverted; and the
  reason to continue, reframe or stop. Revert if either verdict fails. Write the
  specific doubt for the next iteration: the corpus's aimed handoff (DI §15).
- **ES §2.3, §11.2.** An approved exception records its reason, its approving
  authority and its transition plan.
- **SC H8 (hypothesis).** Log every application of a catalogue entry and distil
  periodically, instead of editing entries after each use.
- **DE §10.2 (lessons 8, 11, 12) and CR T12.** Record spend and abandoned
  attempts from the first iteration. A recording obligation with no instrument
  reading it decays (DI §10.3; DE lesson 8).
- **Synthesis** (of §2.5 and §2.6). The record is plain text in the repository,
  its required fields are checked mechanically at the iteration boundary, and it
  is the loop's only state: no parallel status artefact.

#### Step 7. Continue, reframe or stop

- **DI §12 (survey inference; untested).** A three-part stopping rule: an exit that
  is a fact about the design's use (the goal is met, the declared list is empty,
  the part runs or verifies alone); a bound fixed in advance; and an honest report
  at the bound, naming the best validated candidate and the unresolved questions.
  A plateau or a cycle triggers reframing or escalation, never success. Keep the
  best validated candidate apart from the latest (X: Snell et al. 2024).
- **Not usable alone** (DI §12): the model's judgement that it cannot improve, a
  review that found nothing, a metric plateau, passing tests. In the corpus's own
  record no review chain ever came back empty, so an exit conditioned on an empty
  review would never have fired (`docs/review-yield.md`).
- **ES §3.4.** Under an implementation there is no natural end. State the rule per
  campaign, choose each step by the usefulness of its intermediate state, and give
  the contract step an owner and a ratchet.
- **DE §12.5.** Unmet is reported as unmet; undetermined is never counted.
- **Bound.** No evidence says how many design iterations a pass needs (DI §12). The
  bound is a judgement stated before the pass, as the feedback-edge ADR requires.

### 5.3 Modes

DI-B proposed three loop shapes, as new combinations and not published methods
(DI §10.2):

| Mode | Use when | Progress | Principal risk |
|---|---|---|---|
| **Risk-led redesign** | Uncertainty dominates | Resolved uncertainty and a better-supported composition | Choosing only easy-to-test concerns |
| **Set-based redesign** | Early commitment is costly | Informative elimination | Expensive or superficial alternatives |
| **Bounded candidate search** | Executable or modelled checks exist | Validated improvement under those checks | Optimising the checked proxy |

ES adds three paths that behave like modes under an implementation: incremental
change in place (I), bounded component replacement behind a preserved interface
(C), and whole-system replacement (W) (ES §8.1).

**Synthesis** (of DI §6.2, §10.2 and DE §1 lens). Choose the mode by the judge that
exists, because each mode fails where its judge fails:

- **Bounded candidate search** only where an executable or modelled check can
  judge the candidates. That excludes most brief-stage work.
- **Set-based** where commitment is costly and candidates are cheap. Agents make
  candidates cheap, and cheap generation raises the judging burden (DE §1 lens:
  Glorie et al. 2008, who could not keep more than ten million candidate
  partitions manageable for experts). So set-based needs a filter the trial
  trusts before the human sees the set.
- **Risk-led** where one uncertainty blocks the others.

No source tests how modes are chosen (DI §18.2). The declaration names the mode
and the reason, so the trials can compare them.

### 5.4 Size criteria: when to split, when to stop, when to regroup

None of these is a module count. Each signal is a reason to change the design,
possibly by regrouping, and not a reason to stop decomposing (DM §11).

| Decision | Criterion | Sources | Grade |
|---|---|---|---|
| **A boundary may stand** | A decision has a home; an invariant has exactly one owner; operation–invariant pairs crossing the boundary are confluent; real changes stay inside one unit; inputs carry guarantees; effects, time and lifetime are visible; the interface earns its cost; dependencies reflect intended independence; composition has an explicit account; logical and operational units are distinguished; the largest coupled cluster is small | DM §7, eleven criteria with sources | From High (one invariant owner) to Correlated (inputs carry guarantees) |
| | Compositional reasoning is cheaper than a monolithic check when each assumption is a safety property over a small, *tight* interface, the joint state hidden is large, the interfaces are stable, and a machine discharges the added obligations | CR §8.5 | Moderate |
| | A unit is replaceable when the oracle reaches its boundary, it owns little persisted state, it has few consumers, and it can be shadowed | ES §8.3 | Inference from R, X |
| **Stop splitting** | The interface is nearly as complex as what it hides; understanding one unit requires reading another; a wrapper exposes the same representation; a split exports an invariant to callers; a non-confluent pair crosses the boundary; one common change touches many units; per-unit overhead grows; chattiness; a hub that costs more than it saves; unguided revision worsens outcomes | DM §11, sixteen signals | A to T; several correlated |
| | Composition obligations exceed the reasoning the split removes | CR §4.8 | **Commissioned** synthesis; no pre-model measure (TC41) |
| | The parts synchronise on most steps | CR D10 (Clarke, Long & McMillan 1989; Cobleigh et al. 2008) | Moderate |
| **Regroup** | The parts always release together, scale alike, share a security domain, co-change, or have one owning team | DI §13.2, §9.4 (Vogels 2023; Box 2020; Heath & Patel 2020) | Moderate |
| | A split left an invariant shared across units, so it enlarged the coupled cluster | DM §5.3, §6.2 | Moderate |
| | A deployment split left the dependency graph and state ownership unchanged | ES §7.4 | Inference from R |

**What no decomposition achieves** (DM §7, A only). Every decomposition leaves some
axis of change to the composition: the tyranny of the dominant decomposition, the
expression problem, KWIC's trade-offs, the limits of hiding, and Hyrum's law. The
method must choose which axis to isolate, choose it from evidence about change, and
record what the chosen decomposition leaves to the composition.

### 5.5 The path from a brief

- **Start from a proposed decomposition.** Entanglement shows only in a candidate
  design (DI §7.1: Alexander abandoned deriving form from a requirements graph).
- **Use problem-side views.** A brief has no history, no runtime and no code. Its
  entanglement views are shared phenomena and control, data creation and use,
  event and coordination scenarios, and concept purposes (DR H3). A problem-side
  view can show that a split is impossible or forced (DR §2.5).
- **Make freedom and requirement change explicit.** Record each promise in the
  obligation classes, and challenge the "fixed" assumptions (DM §10.1). A
  requirement change is legitimate only when explicit and accepted (DM §4.4). An
  agent may propose one; the human accepts it (Commissioned).
- **Commit to logical boundaries early, defer deployment boundaries, and reach an
  executable skeleton early enough to test the boundaries** (DI §13.4, the
  combiner's endorsement of DI-A's inference). Brief-derived decompositions cut
  17–32% of the real code dependencies in two systems (Silva et al. 2026, X),
  so a brief-stage boundary is a hypothesis until code tests it.
- **Judge without ground truth** through the panel of §3.2, with scenarios drafted
  before the candidates by someone other than the designer (DE §1.9).

### 5.6 What each step assumes about a human designer, and what agents change

| Step | Human-era premise | Agent property | Label |
|---|---|---|---|
| Select | Tools confirm what experienced teams know | An agent lacks tacit knowledge, so explicit locators matter more; agents triage well and select poorly | Evidence on triage and selection; hypothesis on locators (DI §14.2) |
| Generate | Comparing options is laborious, so designers satisfice | Labour falls; sameness does not | Evidence (DI §8.4) |
| Compare | Attachment biases comparison | Model judges prefer their own output | Evidence (DI §9.5) |
| Apply | Refactoring is costly and risky | Named moves are executed well; multi-file intermediate states fail | Evidence (§2.4; ES §3 lens) |
| Judge | A reviewer who dislikes a design says so | Agent reviewers are sycophantic; a displayed self-assessment steers the human | Evidence for code review; hypothesis for design (DE §5 lens) |
| Record | People forget; logs decay at handoffs | Context is lost at every session boundary; the record must be written as each step settles | Evidence (corpus, R; DE lesson 8) |
| Stop | Fatigue and budget stop the loop | Agents do not tire, so an external rule is more necessary | Hypothesis (DI §14.2) |

## 6. The existing-system path

This section serves `existing-system-path`. ES owns the detailed evidence. What
follows adds what the other surveys contribute, and states the path in the
vocabulary of §5.1.

### 6.1 Discovery ends in a decision

**Every discovery instrument recovers current behaviour, and none separates the
required part** (ES §1.2–§1.3: convergent evidence from independent traditions,
X, M, R). The distinction lives with consumers and the contract owner: the
maintainer who tightens characterisation tests "as we decide what the behavior
should be" (Feathers 2016), consumers' own tests (Winters 2020), users' reported
workflows (the Linux regression rule), or an authorised contract owner
(`simplify-project`).

**What each instrument sees and misses** (ES §1.4, with DR and DE additions):

| Instrument | Reveals | Misses | Sources |
|---|---|---|---|
| Architecture recovery by clustering | Candidate groupings from static dependencies | Agreement with engineers' architecture (MoJoFM 31–59%); stability across inputs | ES §1.1 (Garcia et al. 2013a); DE §1.8 (trivial outputs score well above zero) |
| Reflexion and conformance models | Divergences from a stated hypothesis | What the extractor does not extract; can conceal inconsistencies in teams | ES §1.1; DR §4.4 (Rosik et al. 2011, abstract) |
| Static call and dependency graphs | Syntactic references | About 12% of executed edges; framework and injection wiring; data and configuration couplings | ES §1.1 (Sui et al. 2020; Sculley et al. 2015); DR §2.1 (an arrow records existence, not obligation) |
| Co-change mining | Couplings across languages and artefacts | Sparse or new history; tangled and cosmetic commits; causal direction | ES §1.1; DE §1.7: logical dependencies explained most fault variance at two firms (Cataldo et al. 2009), but pairwise change-coupling measures were "ill-behaved" at Siemens (Schwanke et al. 2013), and an independent check found a weak relation (Kirbas et al. 2017) |
| Replay of change history against a candidate boundary | Changes that would have crossed it; crossing changes took 7.6 days longer (Mockus & Weiss 2001) | The history was produced under the old design, so it inherits the old change stream | DE §1.9 |
| Runtime tracing | Dependencies in use | Rare paths; dependencies before first use; deep paths truncated; application events | ES §1.1; DR §2.2 (89.47% of observability questions concerned event flow) |
| Characterisation and golden masters | Current outputs at chosen points | Whether the output is required; unexercised paths | ES §1.2 |
| Generated and LLM tests | Current behaviour at scale | Bugs, which they encode as expected | ES §1.2 (Fraser et al. 2015; Konstantinou et al. 2024; Zhao et al. 2026) |
| Invariant inference and specification mining | Properties of executions | Requirements as against test-suite artefacts; rare paths; humans misjudge the output | ES §1.2 |
| Consumer evidence | What visible consumers rely on | Consumers you cannot see or run | ES §1.2 |
| People and history | Rationale, workarounds, intent | Whatever was not written down | ES §1.2 (LaToza et al. 2006) |
| Models of existing code | Specification gaps, and some defects | Behaviour outside the model | ES §1.2, §9.4; CR §11; `model-led-development` (about four in five material findings yielded no executable test: the value was specification correction) |

**Discovery produces a classified ledger** (ES §1.3, inference). Each observed
behaviour is marked required, current but accidental, known defective or unknown,
with the evidence and the instrument that observed it. "Discovery is complete when
the unknowns are named and bounded, not when coverage is high." Grove's
preservation baseline and `simplify-project`'s ledger are the corpus's nearest
instances (ES §9).

**Agents (ES §1 lens).** Cheap characterisation raises the volume of recorded
*current* behaviour and not the share of *required* behaviour identified
(Evidence: generated assertions follow actual behaviour). The one measured
mitigation is to generate tests from a specification (Zhao et al. 2026, X), which
makes the ledger an input to test generation as well as its output. Agents treat
the oracle as the contract: untested lines were deleted, and a port covered only
functions in dynamic call graphs (ES §2 lens, Evidence). No study evaluates LLMs
recovering hidden runtime, configuration or shared-state coupling (ES §15).

### 6.2 The system contract is wider than its interfaces

ES §2.2 names six kinds of compatibility constraint: persisted state written by
the old version, behaviour clients rely on without a promise, defects that became
contract, users' working practices, undeclared consumers of data, and the
surrounding operation. `simplify-project` already names the last kind: commands,
help text, configuration, persisted formats, installer paths, package contents,
release mechanics, embedded content and integration points are all observable
behaviour.

**A requirement change is a legitimate move** when it is explicit, authorised by
the contract owner, and given its own transition (ES §2.3, inference from R, A).
DM §4.4 reaches the first two from the design side, and the third is ES's
addition: without it the cost moves to users, as FBI Sentinel and Python 3 show.
The obligation classes of §5.1 carry both vocabularies.

### 6.3 Target design and migration design

- **Two designs** (ES §2.1). The target is the decomposition aimed at. The
  migration design is the sequence of working intermediate systems and the
  temporary machinery each needs: intermediate states and what each keeps working,
  transitional components and when each is removed, forced orderings apart from
  convenient ones, and what "done" means per step.
- **Seams come from the target.** Incremental splitting along legacy seams "is
  likely to cause the target architecture to resemble the legacy architecture"
  (Seacord et al. 2001, R). Shopify's interfaces drawn over an unchanged dependency
  graph "turned out to just be an added layer of indirection" (ES §7.4). This is
  the existing-system form of DM §4.3: a redraw through a fixed design does not
  create independence. **Moderate–High across surveys** (ES R sources; DM's
  Sullivan et al. 2001, T).
- **Defects concentrate in the path.** The one first-hand plan review found five
  defects before code moved, all path defects, one of them a false belief about
  the current system (ES §2.1, the Grove refactor, R, n = 1).
- **Ordering.** No source compares ordering strategies (ES §3.3). The weak rule:
  forced dependencies first, then what keeps transitional machinery smallest and
  removable, then the organisation's objective. Data before logic and reads before
  writes have first-hand support. The useful unit of transition grows as
  entanglement rises.
- **Every kept state is a possible final state** (DI §10.3 step 7; ES §3.4: "all
  large architecture changes end up in an incomplete state", Müller 2020).

### 6.4 Transition: state, clients and cutover

The transition term is mostly not a coding cost (ES §4). ES's five components, with
whether each falls with cheaper code:

| Component | Driven by | Falls with cheaper code? |
|---|---|---|
| Format and compatibility engineering | Version tags, round-trip rules, compatibility modules | Yes, largely |
| Transitional machinery | Dual-write paths, backfills, diff harnesses, bridging software | Yes |
| Data movement | Throughput and consistency | Only through better tooling |
| Confidence gathering | Soak time, full-volume proving, shadow windows | No: calendar time |
| Consumer and user movement | Upgrade windows, retraining, communication | No |

"The first two components are exactly the costs the literature cites as reasons to
prefer a big-bang cutover" (ES §4.5). So cheap production argues for *more*
phasing, not less (ES §4 lens, Hypothesis; §4.2 above).

- **Rollback is a designed property, and persisted state defeats it** (ES §4.3:
  RBS, Knight Capital, TSB). Kubernetes forbids upgrades that need conversion to
  roll back.
- **Cutover.** The inquiries condemn the conditions, not the single event: no
  full-volume proving, no rehearsed data migration, no tested reversion path, no
  parallel run (ES §4.4).
- **Transitions stall at their last step** (ES §3.4, M and R: 53% of Chrome's
  release toggles still present after ten releases). The remedies with first-hand
  support are a ratchet that only tightens, a team that owns the long tail,
  automation of the contract step, and a freeze on new work in the old form.

### 6.5 Preservation and its evidence

- **Four parts, stated before the trial or step** (ES §6.1, §11.2): the observation
  surface, the reference (restricted to required behaviour), the equivalence
  relation with its listed noise rules, and the approved exceptions.
- **What each instrument checks and misses** (ES §6.6). Tests miss refactored code
  that no test reaches. Differential and shadow comparison is the strongest
  oracle for reads on production inputs, and it is blind to writes, shared errors,
  unexercised inputs, intermediate states and noise-filtered fields. Relational
  verification proves equivalence to the old version, not rightness, and its cost
  explodes when structure diverges. Proof against a specification leaves the
  specification's match to legacy to the oracle: in AWS's replacement engine every
  shadow mismatch was a specification gap (Chakarov et al. 2025).
- **Equivalence stays local exactly as far as structure is preserved** (CR §5.8,
  D25; T/R). A rewrite that keeps interface and call structure keeps its
  equivalence obligation local. A structural rewrite re-opens the joint obligation,
  and a whole-system replacement re-opens every composition obligation of CR §8.
- **Protect the oracle** with the four controls (ES §6.5): an oracle the agent
  cannot modify or whose changes are reviewed separately, held-out tests,
  monitors on test inventory and coverage, and a negative control seen to fail.
- **Model what the oracle cannot see.** A focused model of writes, concurrency or
  persisted state may repay its cost more often than a whole-system model (ES E14,
  hypothesis). This agrees with CR's H8 reading, that joint defects need a joint
  model, and with `model-led-development`'s finding that modelling existing code
  buys specification correction.
- **The target document drifts from code unless something checks it** (ES §9.5,
  R, n = 1; DR §4.4, M). Derive or declare it (DR H5).

### 6.6 The unit of replacement, and replace or modify

- **The decision is the size of the unit**, not "rewrite or refactor" (ES §8.1). A
  sequence of component replacements is incremental at system level.
- **Four bounds** (ES §8.3, inference): the oracle's reach at the unit's boundary,
  the unit's persistent state, its consumers, and its coupling, which decides
  whether it can be shadowed. "Cheap production raises the affordable unit size
  wherever those four allow it, and not elsewhere."
- **Recomposition and replacement are complements.** Recomposition creates units
  that are bounded, observable and low-coupling, which is what makes replacement
  cheap and safe (ES §8.3). This is the existing-system form of §3.1's reading.
- **Translation keeps the old decomposition** (§2.10; ES E10). A port or
  translation that should also recompose needs redesign planned as its own step:
  "Translate first, redesign second" (ES S14).
- **The cost terms stay separate** (§4.2), and the limiting scenarios are computed,
  not measured (ES §11.6).

### 6.7 What the corpus covers

ES §9.6 found the corpus strong on the preservation ledger (`simplify-project`,
Grove's baseline) and on the incremental invariant (`grove-planning`, the spine's
expand–migrate–contract). It found five gaps: discovery beyond reachability, the
transition term, choosing seams from the target, the replace-or-modify decision,
and protection of the oracle from agents. §10 assigns each gap to an owner.

## 7. The design views

This section serves `design-views`. DR owns the evidence. What follows maps it
onto the entanglement kinds of §8.1 and ties it to the other surveys.

### 7.1 Which views expose which entanglement

**No single relation exposes entanglement** (DR §2.2, inference). An arrow records
that a dependency exists, not what it obliges (DR §2.1). Arrows carry at least six
incompatible meanings, so a view that does not declare its relation cannot be
read for entanglement. The table maps DR's view comparison (DR §7) onto the kinds
of §8.1. The mapping is **Synthesis**; each cell cites DR's evidence.

| Entanglement kind | Views that expose it | What those views omit | Evidence strength (DR) |
|---|---|---|---|
| EK1 Shared decision | Module guide by secrets and assumption lists (Parnas et al. 1985; Heninger 1980); obligation-labelled dependency diagram (Jackson 2002a); co-change overlay, which finds knowledge the code does not state | Runtime and data flow; the reason for a co-change | R for the module guide; A only, untested, for obligation-labelled diagrams |
| EK2 Split invariant | Create/use ownership matrix; aggregate as consistency boundary; context map with shared kernels; lightweight formal model of global invariants | Behaviour and timing (matrix); eventual consistency between aggregates; bounded contexts hid replicated state (Braun et al. 2021) | A and R, own-tool; field evidence on the planning method negative (abstract only) |
| EK3 Coordination on every step | Sequence and MSC views (one scenario each); choreographies and global types (projection); formal models (interleavings, atomicity, partial failure) | Other scenarios; whether a message is mandatory; code conformance ("we don't", Newcombe et al. 2014) | X small for sequence views; T for implied scenarios; R for formal sketches |
| EK4 Effects fused with logic | Data-flow diagrams with trust boundaries; statecharts | Timing, synchronisation, absence of a feature | X for generated DFDs in security analysis (own tool) |
| EK5 Caller-borne obligation | Contracts and API specifications; consumer-driven contracts, which "excavate" hidden couplings; the obligation-typed boundary table (H1); `codebase-design`'s caller-obligation column | Protocol order (in plain contracts); what consumers do not test | A; M on contract stability |
| EK6 Tangled dependencies | DSM from code; uses relation; reflexion; boundary declarations such as Packwerk's | Dependency kind; runtime; configuration | R own-tool; comprehension evidence on generic graphs only |
| EK7 Implicit composition | Event-flow and orchestration views; concept synchronisations; context maps; socio-technical coordination matrices | Hub-and-spoke boxes hide the real story; queues drawn as one box; runtime interactions | M for socio-technical matrices (Cataldo et al. 2006–2009): "the strongest empirical evidence that a coordination view predicts outcomes" |
| EK8 Requirement forces coupling | Problem frames (shared phenomena and control); assumption lists; goal models (DM C61) | The machine's internals | A/T; no accessible industrial evaluation |
| EK9 Over-split | Co-change and co-release history; socio-technical matrices; runtime traces; per-unit overhead | New code has no history | M |
| EK10 Joint verification scope | Formal models with state-space growth at a fixed bound; interface automata and session types; system models composed at component observations (CR D22) | Emergent performance; code structure | R; no comprehension study |
| EK11 Transition obstacle | The migration design; the preservation baseline; the classified ledger; a Mikado graph kept as a file; flag purpose, owner and removal condition recorded in code; routing as code | Everything held only in a tool (ES §10) | R |
| EK12 Missing decision | The obligation-typed table's owner and enforcer columns, where "none" is the finding; the A-7E rule that a responsibility in two modules or none is a defect; seeded omissions and active questions | — | R (Parnas et al. 1985); omissions are detectable only against a reference (DE §3.4) |

**Initial design has only problem-side views** (DR H3). History and runtime
overlays are unavailable before the system exists, which is why brief-stage
designs cut 17–32% of real dependencies (Silva et al. 2026) and why DR H3 is a
hypothesis the trials must test (TC43).

### 7.2 Comparing alternatives

- Every credible comparison fixes a frame first, and the frame carries the
  comparison (DR §3.1). Diagrams themselves are hard to compare (DR §3.1: Yatani et
  al. 2009; Kuhn et al. 2012).
- Joint presentation lets hard-to-judge attributes count (DR §3.4, non-software
  X), which is DR H2 and DI §8.2's forcing devices seen from the representation
  side.
- No source compared alternative decompositions before implementation using a
  representation, or side by side with formal models (DR §15.1).
- **Synthesis** (§5.2, step 3): the frame is the acceptance record, with
  scenarios and obligations as rows and candidates as columns.

### 7.3 Ties to contracts and to models

DR §4.2 found four ways a view connects to a contract: the view as the contract's
container (the A-7E module guide), the view generating the contract (context maps
to API contracts; session types to local types), the contract in code with the
view extracted, and the contract left as a separate decision. Interfaces are what
most often changes between design and code (DR §4.2). CR §7 gives what the
contract must carry (I1–I12), and CR §11 finds the model–code link the weakest
composition in design modelling, a finding DR §4.3 reaches through AWS, MongoDB,
S3 and CCF. The two agree through largely different evidence. **High** that the
model–code link is where assurance stops.

**Realisability of global views** (DR H4). Global scenario views can specify
behaviour no set of components realises (Uchitel et al. 2004, **truncated
abstract only**; §11 R14). Projectable choreographies are safe by construction.
The check is to project each global view to per-component obligations and look
for implied behaviour, with a small model where coordination is intricate. It
rests on theorem-level work read only at abstract, so it is a hypothesis.

**Model selection belongs to `model-led-development`**, which already routes by
kind of question (SC §7.2). It lacks two things the views need: models as
instruments for comparing decompositions, and models as explanations beyond the
invariant list (DR §9.3).

### 7.4 Drift: derive or declare

A view resists drift only when it is derived from a single source, checked by a
mechanism that fails loudly, or limited to stable decisions with an owner (DR §4.4,
inference, from M sources). DR H5 turns this into a rule: every view is either
*derived* by a documented rule and regenerated, or *declared* as a decision with
an owner and a conformance check once code exists. Hand-maintained descriptions
of the current system are not kept.

**Agents sharpen it** (DR §4 lens, Evidence). Agents trust written context
absolutely, and their detection of drift falls by 21–43 points when only the code
changes (Ulfat et al. 2026). So a view an agent reads needs a mechanical freshness
check, not the agent's judgement (hypothesis).

### 7.5 Explanation

- **No general advantage for diagrams over text** in design descriptions; a
  component view helps only where its elements map onto the question asked
  (DR §5.2: Heijstek et al. 2011; Haitzer & Zdun 2013; X).
- **Readers misjudge what they understand.** Diagrams and fluent LLM explanations
  raise perceived understanding more than actual understanding. Self-rating
  collapses when people must explain a mechanism and answer a diagnostic question
  (DR §5.3; DE §3.2: Rozenblit & Keil 2002).
- **An agent's explanation is not a trace of its reasoning**, and unfaithful
  accounts are longer (DE §3.3: Turpin et al. 2023; Chen et al. 2025).
- **Omissions are detectable only against a reference** (DE §3.4: Luitel et al.
  2023). DE offers four candidate protocols: seeded omission; reconstruct and
  compare (κ about 0.57–0.79 against human graders, on student code, untested on
  designs); active questions; and explain, diagnose and re-rate.
- **DR H7** (hypothesis): explain through a small overview, one contract card per
  component (responsibility, secret, obligations, owned state) and a few scenario
  walkthroughs. Judge fidelity by prediction and reconstruction, never by ratings.

**Synthesis** (of DR §5, DE §3 and CR §5.6). Explanation fidelity has two checks
(DE §3.3). Are the explanation's claims true of the design? That can be checked
claim by claim. Does it leave out an obligation the composition needs? That can be
judged only against the obligation ledger. The ledger is therefore the reference
that makes omission detectable, and a shorter explanation of a design whose ledger
lost rows is not an improvement (root brief).

### 7.6 Agents as readers and producers of views

| Hypothesis | Basis | Label |
|---|---|---|
| H6: agents read views as text that places each element with its relations and direction, not as rendered images | Vision models read relations worst and follow name priors; text encoding changed graph accuracy by up to 61.8 points (DR §5 lens) | Evidence on the failure; hypothesis on the remedy |
| H8: agent-made views are checked edge by edge before a human reads them | Generated architecture views get components right and relations wrong: "edge hallucination is the dominant structural failure mode" (Li et al. 2026) | Evidence on the failure; hypothesis on the remedy |
| H9: a view used as a conformance oracle is protected from the agent it checks | Agents weaken models to pass checks (Cheng et al. 2026) | The same principle as §2.3 |

### 7.7 The hypotheses H1–H10, and what the other surveys add

| DR hypothesis | Cross-survey support or tension | Status |
|---|---|---|
| H1 obligation-typed boundary table | CR §7 gives its obligation kinds; DI §9.3's acceptance record uses the same rows; `codebase-design` already keeps the caller-obligation column | Hypothesis. Its cost is untested |
| H2 joint comparison in one frame | DI §8.2 forcing devices; SC §2.5 comparison of cases produces transfer | Hypothesis; evidence is non-software |
| H3 problem-side views for a new design | DI §7.1: entanglement shows only in a candidate; DI §13.4: brief-derived cuts missed real dependencies | Hypothesis |
| H4 realisability check | CR §8.1: composition always leaves discharging assumptions against the actual peer | Hypothesis; basis read at abstract |
| H5 derive or declare | ES §9.5 drift; DE lesson 8 decay | Hypothesis, well supported in direction |
| H6 text encodings | SC §6: agents read plain text reliably | Hypothesis |
| H7 question-tied views; prediction not ratings | DE §3, §8.4 measures | Hypothesis |
| H8 edge-by-edge checks | — | Hypothesis |
| H9 oracle protection | ES §6.5; CR T8 | Hypothesis, consistent with §2.3 |
| H10 fewer views as decomposition improves | CR §5.6 and DR §13 item 1 against it for the composition (§3.4) | Hypothesis only if paired with the joint-obligation check |

## 8. The catalogue: schema and content

This section serves `catalogue-schema`, `strategy-catalogue` and the
`catalogue-breadth` mining. SC owns the evidence on form and use. The content
comes from three tables: DM §8 (rows C1–C73), CR §10 (rows D1–D39) and ES §5 (rows
S1–S24). DI §10.1 supplies the stated loops, which are process entries rather than
moves.

### 8.1 A proposed vocabulary of entanglement kinds

SC N1 makes a small fixed vocabulary of entanglement kinds the primary entry to
the catalogue, seeded from the content tables' groupings, not from their row
handles (SC §10.2). The groupings describe what a move *changes*. An index needs
what the reader *has*: the entanglement. The twelve kinds below restate the
groupings as entanglements.

**The kinds, their names and the row handles below are Synthesis.** They are local
to this document. `catalogue-schema` organises them and does not inherit them, as
SC §11.10 requires of every row handle. Whether different readers apply them
consistently is untested; CWE and ATT&CK show that mapping onto a taxonomy goes
wrong at scale (SC §2.7). The trials should measure it (TC53).

| Kind | The entanglement | Seeded from |
|---|---|---|
| **EK1** Shared decision | A changeable decision (a representation, policy, algorithm or formula) is known in more than one place | DM §8.1, §8.3; DI §7.1 |
| **EK2** Split invariant | An invariant's state, or the operations that can disturb it, span owners | DM §8.5; CR §10.1 |
| **EK3** Coordination on every step | Operations need ordering or agreement across units | DM §8.4, §8.5; CR §10.3 |
| **EK4** Effects fused with logic | A computation is interleaved with I/O, time, lifetime or failure | DM §8.2 (C9), §8.3 (C23), §8.7 (C50, C51) |
| **EK5** Caller-borne obligation | An interface exports work, checks, sequencing, error handling or unstated assumptions to its callers | DM §8.6; CR §10.2 |
| **EK6** Tangled dependencies | Cycles, a wrong dependency direction, or hidden inputs block a boundary | DM §8.2 |
| **EK7** Implicit composition | How parts interact (feature precedence, events, synchronisation) is specified nowhere | DM §8.7; DR §2.3 |
| **EK8** Coupling forced by a requirement | A promise (a strong guarantee, an unobservable phenomenon, a business race) forces the coupling | DM §8.8 |
| **EK9** Over-split | Units change, ship or scale together, or cost more to connect than they hide | DM §8.9, §11; DI §9.4, §13.2 |
| **EK10** Joint verification scope | What must be specified or checked jointly is large | CR §10.3, §10.4 |
| **EK11** Transition obstacle | An existing system's structure, state, consumers or missing oracle block the move to the target | ES §5 |
| **EK12** Missing decision | An owner, contract, failure contract or decision is absent | DI §7.3; DR H1 |

### 8.2 The move inventory

One table per kind. Each row merges the content-table rows that describe one move.

- **Merged rows** gives the source handles: `C#` from DM §8, `D#` from CR §10,
  `S#` from ES §5.
- **Kind of move** uses DM §8's kinds: redraw, enabling, re-conception,
  requirement, inverse and replacement.
- **R/M/D** is CR's classification of what the move does to an obligation:
  removes, moves or drops it. It appears only where CR gives it. Elsewhere it is
  marked "—", and filling it is authoring work, since SC requires the field
  (SC §9.2 D).
- **Evidence** gives the strongest letter and the cross-survey independence
  (§1): **Corr.** marks a move whose support is a source shared across surveys
  or pair halves, which must not be cited as corroborated.
- **Counter-move** names the inverse or the contraindicating move where a source
  gives one. It is raw material for SC's contraindication and near-miss fields,
  which no content table carries.

The detail of each row (resulting contract, costs, failure cases, agent premise)
stays in the source table.

**EK1. Shared decision**

| Row | Move | Merged rows | Kind of move | R/M/D | Evidence | Counter-move or contraindication |
|---|---|---|---|---|---|---|
| EK1.1 | Hide a decision likely to change behind one owner; specify the interface in abstract state | C1, D29, D31 | re-conception | R (for clients) | A, R, T; Moderate; the Parnas strand Corr. | Fails for changes of algorithm or function (Garlan & Shaw) and for leaked performance (Kiczales) |
| EK1.2 | Split a responsibility by its reason for change | C2 | redraw | — | A | EK9.2 when the parts were not independent |
| EK1.3 | Move a decision into its scope of control | C3 | redraw | — | A | — |
| EK1.4 | Build the powerful mechanism on the simpler one | C4 | re-conception | — | R | Performance-critical fusions |
| EK1.5 | Separate policy from mechanism | C5 | re-conception | — | R | EK9.8 (L4 kept scheduling in the kernel) |
| EK1.6 | Place a function at the end points | C6 | re-conception | — | A | Low-level versions justified only as performance aids |
| EK1.7 | Split phase: an intermediate representation or stream between two concerns | C20, C52 | re-conception | — | A/R | The intermediate format must evolve with both |
| EK1.8 | Separate production from acceptance | C21 | re-conception | — | A, worked example | Works only when the computation exposes a useful intermediate |
| EK1.9 | Replace polymorphic dispatch with a switch or table where variants share a formula | C29 | inverse / re-conception | — | X, one benchmark | Irregular variants |

**EK2. Split invariant**

| Row | Move | Merged rows | Kind of move | R/M/D | Evidence | Counter-move or contraindication |
|---|---|---|---|---|---|---|
| EK2.1 | Localise each invariant with the owner of its state: one consistency unit per invariant | C30, D1 | re-conception | R | DM High on the principle (§4.2); CR Moderate, one lineage; the quadratic is not evidence for it (CR §6.2) | Too large serialises unrelated writes; too small forces cross-group operations (Megastore) |
| EK2.2 | Split at a genuine consistency boundary; shrink an aggregate to its true invariants | C31 | redraw after re-identifying invariants | M (to a cross-owner policy) | A; Corr. (Vernon) | Invalid without a cross-owner policy; EK2.3 |
| EK2.3 | Regroup invariant-bearing state; isolate bulky content | C32 | inverse | — | A; Corr. (Vernon) | When the split merely exports consistency work |
| EK2.4 | Make ownership exclusive; use ownership or linear types for unaliased state | C10, D2 | enabling / re-conception | R (framing) | T; X (Li et al. 2022) | Data with several owners; shared DAG structures keep heap reasoning |
| EK2.5 | Remove representation exposure; use immutable values | C11, C18 | enabling / re-conception | — | A | Copying cost |
| EK2.6 | Derive redundant state; separate essential from accidental | C19 | re-conception | — | A; **Corr.**, and the sole source disclaims practice | Recalculation cost; caches need freshness contracts |
| EK2.7 | Hold an identity and resolve it explicitly | C33 | enabling | — | A | Identities alone do not prevent hidden lookup |
| EK2.8 | Single writer | C34 | re-conception | — | A; R | Throughput ceiling |
| EK2.9 | One authoritative log with derived views | C35 | re-conception | — | M; R; A | "extremely coupled and yet excruciatingly opaque" |
| EK2.10 | Separate the read representation from mutation ownership | C22 | re-conception | — | A; M against (Overeem et al. 2021) | "For most systems CQRS adds risky complexity" |
| EK2.11 | Transactional outbox | C36 | enabling | — | A | Duplicate delivery |
| EK2.12 | No call-backs into a component while its invariants are broken | D30 | re-conception | R | T | Restricts Observer-like patterns |

**EK3. Coordination on every step**

| Row | Move | Merged rows | Kind of move | R/M/D | Evidence | Counter-move or contraindication |
|---|---|---|---|---|---|---|
| EK3.1 | Tabulate operations against invariants; coordinate only the non-confluent pairs | C39, D16 | re-conception | R (conditional) | T; Moderate (Bailis shared by DM, CR; CALM independent) | An incomplete invariant list is unsafe; confluence undecidable in general |
| EK3.2 | Rewrite overwrites as commuting deltas; use associative, commutative combiners | C24, C27 | re-conception | — | A; X; R | Non-commuting operations stay coordinated |
| EK3.3 | Convergent replicated data type: one convergence theorem plus per-type commutation proofs | C37, D17 | re-conception | M (network axioms, stated once) | T; M | Global invariants; text interleaving |
| EK3.4 | Split into generator and shadow operations | C25 | re-conception | — | X | Some operations stay "red" |
| EK3.5 | Reformulate so state only grows; coordinate once, late | C26, C54 | re-conception | — | T; X; R | "Strictly monotonic programs are rare in practice" |
| EK3.6 | Split a numeric invariant into shares | C38 | re-conception | — | A; X | Stranded capacity |
| EK3.7 | Decompose a compound operation into what callers need | C28 | re-conception | — | T+M | Callers must know what they need |
| EK3.8 | Saga with compensations | C40 | re-conception | M (to compensation code) | A; M | Irreversible actions; sagas rare in practice |
| EK3.9 | Choose linearizable concurrent objects | D35 | re-conception | M | T | A multi-object invariant needs its own argument |
| EK3.10 | Keep the coordination: real or faster distributed transactions | C41 | counter-move | — | R; T | The counter-move to EK3.1–EK3.8 |

**EK4. Effects fused with logic**

| Row | Move | Merged rows | Kind of move | R/M/D | Evidence | Counter-move or contraindication |
|---|---|---|---|---|---|---|
| EK4.1 | Lift side effects out before extracting | C9 | enabling | — | R/A | The caller orchestrates |
| EK4.2 | Decisions as values, effects at an edge (functional core, imperative shell; sans-I/O) | C50 | re-conception | — | R/A; the Bernhardt strand **Corr.** and shallow | "A shell that contains all real policy is no simplification"; no failure report found (correlated silence, DM §6.3) |
| EK4.3 | External mechanisms behind purposeful ports | C51 | re-conception | — | A; **Corr.** (Cockburn) | "A port per operation adds ceremony without isolation" |
| EK4.4 | Encode lifetime and cleanup ownership in the representation, or pass the steps as a block | C23, C46 | re-conception | — | R (vendor-linked); A/R | Foreign interfaces and shared ownership escape the guarantee |

**EK5. Caller-borne obligation**

| Row | Move | Merged rows | Kind of move | R/M/D | Evidence | Counter-move or contraindication |
|---|---|---|---|---|---|---|
| EK5.1 | Weaken an over-specified interface: remove a promise callers do not need | C42 | re-conception | R | A; T+M; Moderate | Classify the obligation first (EK8.1); Hyrum's law; protect existing callers with EK8.3 |
| EK5.2 | Define errors out of existence | C43 | re-conception | M (into the module) | A | Callers who must distinguish outcomes |
| EK5.3 | Renegotiate a demanding contract; assign each obligation to the participant with authority over its evidence | C44, D39 | re-conception | M | A/R; R (corpus entry 047, Commissioned) | The protocol may need to change |
| EK5.4 | Separate query from modifier | C45 | redraw | — | A | An extra call |
| EK5.5 | Open the implementation | C47 | re-conception | — | A/R | Clients "uninformed or wrong" |
| EK5.6 | Put distribution in the interface | C48 | re-conception | — | A; R | Restructured callers |
| EK5.7 | Coarse operation, remote facade, batching | C49 | redraw | — | A; M for the cost | "awkward to use" |
| EK5.8 | Parse into a value that carries the guarantee; make illegal states unrepresentable | C16, C17 | re-conception | R | A; parse-don't-validate **Corr.** (King) | Depends on the type system; a value cannot guarantee a remote resource stays available |
| EK5.9 | Give each operation a precondition and postcondition | D33 | re-conception | M | T; High | Termination and resource sufficiency need separate arguments |
| EK5.10 | Two-sided interfaces with safety-property assumptions | D7 | re-conception | M | T; High as theory | Used mainly on toy examples by its authors' account |
| EK5.11 | Expose a protocol: legal input orders as well as types | D34 | re-conception | M | T; **Corr.** (theorem) | Compatibility shows only that *some* environment works |
| EK5.12 | Finite interfaces: bounded work per call, caller chooses resources | D6 | re-conception | R, M, D | R | Drops completeness and starvation freedom |

**EK6. Tangled dependencies**

| Row | Move | Merged rows | Kind of move | R/M/D | Evidence | Counter-move or contraindication |
|---|---|---|---|---|---|---|
| EK6.1 | Make each part's inputs explicit: remove local-state obstacles; pass shared fields | C7, C8 | enabling | — | A; A/R | Long parameter lists, "tramp data" |
| EK6.2 | Invert a dependency | C12 | enabling | — | A | Speculative when nothing varies |
| EK6.3 | Break a cycle by moving responsibility or extracting what both depend on | C13 | enabling | — | A; R (Shopify, Corr.) | "A shared utility bucket merely conceals the coupling" |
| EK6.4 | Levelise the uses relation (sandwiching; escalation, demotion, insulation) | C14, C15 | enabling | — | R; A; M | Callbacks as a last resort |

**EK7. Implicit composition**

| Row | Move | Merged rows | Kind of move | R/M/D | Evidence | Counter-move or contraindication |
|---|---|---|---|---|---|---|
| EK7.1 | Insert an intermediary: queue, mediator, observer | C53 | re-conception | M | A; R | "If you often need to think about both sides … don't use the Observer pattern"; events move coupling out of the code's text (DR §13 item 10) |
| EK7.2 | Explicit orchestration instead of choreography | C55 | re-conception | — | A (vendor advice) | A new central component |
| EK7.3 | Compose by explicit precedence | C56 | re-conception | — | R | Interactions are inevitable |
| EK7.4 | Isolate concepts; make connections explicit synchronisations | C57 | re-conception | M (to the synchronisation engine) | R, originator-evaluated; **Corr.** | Fine granularity made the whole context harder to understand; the engine is a trusted dependency |
| EK7.5 | Disjoint message forms between protocols | D18 | re-conception | R | T; M | A syntactic side condition checked at composition |

**EK8. Coupling forced by a requirement**

| Row | Move | Merged rows | Kind of move | R/M/D | Evidence | Counter-move or contraindication |
|---|---|---|---|---|---|---|
| EK8.1 | Classify the obligation before weakening it; make each requirement change explicit, authorised and given its own transition | C58; ES §2.3 | requirement | — | A; R; Commissioned in part | Faster code cannot compensate for an unnoticed change of obligation |
| EK8.2 | Restate a requirement in observable terms | C59 | requirement | — | A; T | Fails when the domain assumption does |
| EK8.3 | Offer a weaker interface as an opt-in | C60 | requirement | — | T+M | Two variants to maintain |
| EK8.4 | Weaken a goal and propagate the change through the goal graph | C61 | requirement | — | T/A | A weaker guarantee |
| EK8.5 | Name the anomaly | C62 | requirement | D (named and accepted) | R/M | A user-visible anomaly |
| EK8.6 | Bounded risk plus compensation | C63 | requirement | M | A | Compensation processes |
| EK8.7 | Introduce a domain concept for a race | C64 | requirement | — | A | The business must change its rules |
| EK8.8 | Delegate an obligation to an existing trusted component, as a stated environment assumption | D21 | requirement / re-conception | M (outside the system) | R (corpus; Klein et al. 2009); Low–Moderate | A hard deployment requirement; the corpus's largest simplifications were of this kind (DI §15) |

**EK9. Over-split**

| Row | Move | Merged rows | Kind of move | R/M/D | Evidence | Counter-move or contraindication |
|---|---|---|---|---|---|---|
| EK9.1 | Inline a function | C65 | inverse | — | R | Several callers |
| EK9.2 | Inline a class, collapse a hierarchy, remove a middle man | C66 | inverse | — | A; M | "a small dose of divergent change" |
| EK9.3 | Inline the wrong abstraction | C67 | inverse | — | R/A | Duplication spreads faster under agents (hypothesis) |
| EK9.4 | One pile, as an interim step | C68 | inverse | — | A/R | — |
| EK9.5 | Consolidate deployment while keeping logical interfaces | C69 | inverse | — | R; Moderate (Istio shared; Prime Video and Segment independent) | A larger failure domain; unsuitable where isolation or independent scaling is required |
| EK9.6 | Group services behind a domain boundary or gateway | C70, S11 | inverse (partial) | — | R; **Corr.** (Uber) | An indiscriminate facade becomes a new hub |
| EK9.7 | Collapse layers in the implementation, keep them in the specification | C71 | inverse | — | X/M; R | More engineering work |
| EK9.8 | Stop exporting a policy whose boundary costs too much | C72 | inverse | — | R, 20 years | Policy freedom lost |
| EK9.9 | Keep tightly coupled parts together and check them jointly | D10 | avoids a move | — | T/A; X | The external interface of the joint part |

**EK10. Joint verification scope**

| Row | Move | Merged rows | Kind of move | R/M/D | Evidence | Counter-move or contraindication |
|---|---|---|---|---|---|---|
| EK10.1 | Take concurrency out of the verified scope | D3 | re-conception | R, then D | R | Interrupt latency; fine-grained locking far exceeds the original proof |
| EK10.2 | Confine crash safety and concurrency to one layer | D4 | re-conception | M, D | R; M (a binding bug below it) | The layer costs about 20× proof to code |
| EK10.3 | Thin layers, one state view per layer | D11 | re-conception | M | R; counter-case FSCQ | Invariant proofs duplicated across layers |
| EK10.4 | Protocol layer above an implementation layer, with a reduction obligation | D12 | re-conception | M | R; **Corr.** (IronFleet) | The reduction argument stays on paper |
| EK10.5 | Separate fault tolerance from application behaviour with verified transformers | D13 | re-conception | M | R | The transformer proof, paid once |
| EK10.6 | Spatial and temporal partitioning | D19 | re-conception | M | A; R | Interacting partitions; timing channels |
| EK10.7 | Time-triggered, statically scheduled communication | D20 | re-conception | M | Secondary; T | The global schedule fixed up front |
| EK10.8 | Keep persistent state in a verified library; check stateless logic exhaustively | D5 | re-conception | M | R (small X) | Rests on scarce expert effort |
| EK10.9 | Restricted language: total, loop-free, linear | D15 | re-conception | M | T/R | Foreign data types partly unverified |
| EK10.10 | Restrict each module's checks to a decidable fragment | D14 | re-conception | M | R | Manual modelling transforms |
| EK10.11 | Formal contracts at the leaves; upper levels as call sequences | D28 | re-conception | M (to review) | R; Low | Review is not proof |
| EK10.12 | Specify each procedure by its frame | D32 | re-conception | M | T; the DAG limit High | Shared structures need extra predicates |
| EK10.13 | Rely-guarantee for shared-state concurrency | D8 | re-conception | M | T | Rely conditions are global and hard to define |
| EK10.14 | Small, tight interfaces for compositional checking | D9 | re-conception | M | T; X; High (CR §5.3) | Loose assumptions make premise checks exceed monolithic ones; finding the partition is unpriced |
| EK10.15 | Hide definitions in proofs; prune context; isolate proof batches | D26 | re-conception | R (proof level) | R; X; High | Source-module count is not proof-batch size |
| EK10.16 | Prove on the abstract specification and refine down | D27 | re-conception | M | R; T | Only refinement-preserved properties transfer |
| EK10.17 | Isolate a proof task and cache its checked dependencies | D38 | re-conception | M | M; High that isolation helps agents | Selecting a lemma is not redesigning a component |
| EK10.18 | Compose the system model at component observations | D22 | re-conception | M | R, Commissioned (corpus) | Importing machinery makes checks vacuous |
| EK10.19 | Decompose a design model, checking each module against coarsened abstractions of the others | D23 | re-conception | M | X; Moderate | Modules with little room for abstraction merged back |
| EK10.20 | Scope each design model to a stable interface, in the implementation's language | D24 | re-conception | M | R | Concurrent crash behaviour unchecked |
| EK10.21 | Abstract the data representation; omit state irrelevant to the property | D36 | re-conception | M, D if unscoped | R; X | Must still admit the counterexample sought |
| EK10.22 | Reduce interleavings, or use a bounded or reduced search | D37 | re-conception | M, D if unstated | A; M/X; High | State the reduction's preservation conditions |

**EK11. Transition obstacle**

| Row | Move | Merged rows | Kind of move | R/M/D | Evidence | Counter-move or contraindication |
|---|---|---|---|---|---|---|
| EK11.1 | Characterise, then change | S1 | enabling | — | A; X that generated characterisation encodes bugs | Pins current, not required, behaviour |
| EK11.2 | Preparatory refactoring; tidy first | S2 | enabling | — | A | Open-ended cleanup |
| EK11.3 | Mikado: attempt, record prerequisites, revert, work from the leaves | S3 | enabling (process) | — | A; no independent evaluation | The graph must be a file |
| EK11.4 | Expand, migrate, contract | S4 | enabling | — | A; R in-repository; M on the skipped contract step | Contract never executed: "worse state than you started" |
| EK11.5 | Branch by abstraction | S5 | enabling | — | A; R; M | Left half-done |
| EK11.6 | Feature toggles, dark launch, keystone | S6 | enabling | — | A; M; R | Toggle debt; dormant code reactivated (Knight Capital) |
| EK11.7 | Modular monolith with enforced boundaries and ratchets | S7 | redraw | — | R; M | Fixing violations adds indirection when the graph is not simplified first |
| EK11.8 | Strangler fig | S8 | replacement (incremental) | — | A; R; M | Stalls into a hybrid; seams follow legacy structure |
| EK11.9 | Parallel run or shadow comparison, the old system as oracle | S9 | enabling (evidence) | — | R | Writes and side effects excluded; coupled stateful parts cannot be shadowed |
| EK11.10 | Transitional architecture: event interception, legacy mimics, anti-corruption layers | S10 | enabling | — | R/A, consultancy's own cases | Hidden consumers surface in production |
| EK11.11 | Faithful component port behind a frozen interface; preserve interface and call structure across a rewrite | S12, D25 | replacement | R (the specification), M | R; X (Chand et al. 2026, abstract, §11 R21); T/R for relational verification | Implicit contracts, state and lifetime changes; persisted-format regressions |
| EK11.12 | Rebuild a bounded unit from its contract and a working reference; promote after a clean shadow window | C73, S13 | replacement | — | R; vendor-linked; B-only in DM by commissioning | Oracle gaps; security and concurrency outside the tests; "a port can retain the same entanglement" |
| EK11.13 | Mechanical translation, then redesign as a separate step | S14 | replacement | — | R; A | Redesign never happens |
| EK11.14 | One-shot mechanical conversion | S15 | replacement | — | R | Only for stateless, oracle-rich, checkable changes |
| EK11.15 | New work in the new form only | S16 | enabling | — | R | The old form grows unless gated |
| EK11.16 | Dual write, backfill, read switch, write switch, delete | S17 | enabling (state) | — | R | Store semantics differ and surface late |
| EK11.17 | Replication-based move, logical before physical, with reverse replication | S18 | enabling (state) | — | R | Reverse replication breaks with heterogeneous clients |
| EK11.18 | Contain compatibility at a boundary: version-change modules, shims, bounded skew | S19 | re-conception | M (to the boundary) | R; A | Side-effect changes cannot be contained |
| EK11.19 | Frozen legacy store with temporary stores (Butterfly) | S20 | enabling (state) | — | A; no industrial application | Fails if the transformer is slower than the write rate |
| EK11.20 | Gateway-based incremental migration (Chicken Little) | S21 | enabling | — | A, secondary only | Gateways become permanent |
| EK11.21 | Slice by product line or customer segment, with a traffic ramp | S22 | enabling | — | R | Shared capabilities block slicing |
| EK11.22 | Single-event cutover | S23 | replacement (cutover) | — | R; inquiries | No rollback, no parallel run, no capacity evidence |
| EK11.23 | Deprecation and turndown with enforcement | S24 | enabling | — | A/R | Advisory deprecation never finishes |

**EK12. Missing decision.** No content-table row addresses an absent owner or
contract. Two moves are named outside the tables:

- EK12.1, write a module guide organised by secrets, so that a responsibility in
  two modules or in none becomes visible (DM §9, A-7E, R; DR §4.2);
- EK12.2, run an explicit omission search for unassigned state ownership and
  unspecified failure contracts (DI §7.3, Low).

Both are candidates for mining, not admitted entries.

**Named outside the content tables.** DR and SC name further moves the content
tables lack: Jackson's paired concept moves (split and merge, unify and
specialise, tighten and loosen), Baldwin & Clark's modular operators, the SEI
modifiability tactics, the architectural and interface refactoring catalogues,
and splitting an overloaded concept (DR §2.5; SC §11.1). SC §11 lists about ninety
catalogues to mine for them, and finds catalogues of moves "the scarcest and
the most directly useful" (SC §11.1).

**Counts.** The 136 content rows (73 + 39 + 24) collapse to 118 inventory rows in
eleven kinds, each source row appearing exactly once. EK12 has two candidate moves
from outside the tables. DI §10.1's 22 loops with exits are process entries
(§8.4).

### 8.3 The schema, and what the content does not supply

SC §9.2 proposes a schema of seven groups: identity; selection; application;
result; verification and reversal; relations; and evidence, origin and status.
SC §9.3 crosswalks three content tables into it. Its inference: the tables cover
the result and evidence fields well and the selection fields poorly (SC §9.3). The
inventory above confirms it. Of the 118 rows:

- none records signals, contraindications with an alternative, near misses or
  status;
- the counter-move column above is filled from the sources' "fails when" and
  inverse rows, which is the nearest raw material for contraindications;
- R/M/D is known only for the CR rows and a few others.

**Additions from the other surveys** (Synthesis of SC §9.2 with the named sections):

| Field or rule | Why | Source |
|---|---|---|
| **Move kind** is a core field and a navigation facet, and a candidate set spans at least two kinds | The "materially different" check of §5.1 | DM §8; DI §6.4 |
| **R/M/D per obligation**, with the owner of any moved obligation | The same field as the acceptance record's "where it went" | CR §10; DI §9.3; SC §9.2 D |
| **Replaceable-unit bounds** for replacement entries: oracle reach, state, consumers, coupling | Decides when a replacement entry applies | ES §8.3 |
| **Joint-extent proxies** for verification entries | Lets an entry say what it leaves to composition before a model exists | CR §6.4 |
| **Agent premise**, labelled evidence or hypothesis | Required in this grove | SC §9.2 G; CR §10; ES §5 |
| **Correlation note** on the evidence field | Stops "several surveys" counting as corroboration | §1.2; SC §3.2 |
| **Exit and bound** for process entries | The property the method most needs, which most stated loops lack | DI §10.1 |

### 8.4 Crosswalk extended to the stated loops

SC's crosswalk has no column for DI §10.1, because DI had not yet run (SC §14). The
stated loops are process entries, and they map onto the schema as follows
(Synthesis):

| Schema field | DI §10.1 column |
|---|---|
| Name | Loop |
| Kind | "process"; a new kind beside DM's six |
| Steps | "What it contributes" (partly) |
| Check | Its judge: the external state or judge the loop names |
| Exit and bound (proposed field) | Exit |
| Evidence | Evidence |
| Relations | Loops that share a step: undo in Mikado, Coplien, Wirth and the smell-repair harness; alternatives inside the step in spiral, ADD, IBIS, Pugh and set-based design |

The loops to seed as process entries are those with an exit that is a fact about
the design: goal-bound (Mikado), list-bound (iterative enhancement; the
long-running harness), two-sided interface convergence (Appel et al. 2017), and
Grove's pass series (DI §10.1). SC's selection procedure (§10.3) and ES's ordering
rule (§3.3) are process entries of the same form.

### 8.5 Navigation and selection

- **The method holds the condition; the catalogue holds the procedure** (SC N5).
  The method step says only that an entanglement has been identified and a
  strategy must be chosen, and then loads the index. Force-loading beat letting
  the agent decide (SC §5.1), which argues for the method loading the index itself.
- **Signals lead to kinds, not to moves** (SC N2). A direct signal-to-move table is
  the quick-reference sheet that dropped Fowler and Beck's conditions. A signal
  opens an inquiry and does not decide it: 63.1% of one detector's flags were
  intended designs (SC §4.6; §1.3).
- **Decision pages list merge and do nothing beside every split** (SC N1, H4). §3.5
  gives the agent-era reason.
- **Few candidates at once, each read in full.** Choosing from descriptions degrades
  between one and ten entries, and hiding entry bodies cost routing 37–44 points
  (SC §5.1–§5.2). The index isolates the reader from the catalogue's size, which is
  H6's claim (TC53).
- **Mining will import conflicts.** The same structure is a pattern, a smell and an
  anti-pattern in different catalogues (the shared database). Each mined entry
  records the catalogues that disagree with it, as a contraindication or an
  alternative (SC §13 item 11).

## 9. The evaluation design

This section serves `evaluation-design`. It de-duplicates every survey's trial
list and hypothesis set into one register:

- DM §14, claims 1–13;
- CR §15, T1–T13;
- DI §17;
- ES §12, E1–E14;
- DR §12, H1–H10;
- SC §12, H1–H10;
- DE §6, §11 and its lens hypotheses.

It then unions what the trials must not claim, and points to DE's options for the
design itself.

### 9.1 The trial-claim register

**Columns.**

- **Seams** use DE §8's key: **DB** design from a brief; **CE** change an entangled
  design; **CB** compare with a baseline; **MB** model and explanation burden;
  **PC** probe consequential claims.
- **Grade** is the current support, with the strongest evidence letter.
- **Smallest informative experiment** is the cheapest design that could refute
  the claim, taken from the source row and merged where rows overlap.
- **From** gives every source row. A row that merges several is one claim.

**A. Structure and agent benefit**

| ID | Claim | Seams | Grade | Smallest informative experiment | From |
|---|---|---|---|---|---|
| TC01 | Success on change tasks, for agents and humans, tracks the change footprint and the largest coupled cluster, not module count or mean size | CB, MB | Hypothesis; task-level M/X evidence that the size and spread of a change predict failure | Scenarios written before any design by a non-designer. Measure each design's change footprint at matched size, with module count beside it. Where an implementation exists, run a downstream-change chain with the task fixed and the predecessor varied (Patel et al. 2026). Measure B's four meanings of "small" separately | DM 1; DE §11.2, §6 lens; DI §14.3 (per-component checkability); CR T5 |
| TC02 | Restructuring a fixed codebase with catalogue moves improves agent success on identical change tasks | CE, CB | Hypothesis; the central silence (§2.8) | Same tasks before and after a restructuring, with an A/A run of the unrestructured base | DM 2 |
| TC03 | The benefit in TC02 is larger for agents than for humans, and shrinks with model strength | CB | Hypothesis, untested | At least two model tiers and human maintainers, normalised per unit of change spread | DM 3; CR T5; DI §17 (human versus LLM) |
| TC04 | Imposed decomposition helps agents only when it carries information they lack | PC, CB | Hypothesis; consistent across four surveys (§3.3) | One task with and without the decomposition's added information, and with and without mere splitting, across two model tiers | CR T7; §3.3 |
| TC05 | Separately checkable components let agent loops converge | CB, MB | R-level (vendor-heavy) | Count per-component checks available per design and relate them to loop convergence and rounds used | DI §14.1, §14.3 |
| TC06 | Enabling moves first: extraction without them yields entangled pieces | CE | A, R | Paired extractions with and without the enabling moves; measure the resulting coupling | DM 4 |
| TC07 | A redraw alone leaves change spread and co-change unchanged; a re-conception reduces them | CE | Moderate–High on the case record; untested prospectively | Classify each iteration by move kind; replay the fixed scenarios before and after | DM 5; ES §7.4 |
| TC08 | Localising each invariant with its state's owner reduces cross-unit changes, consistency defects, proof size and change cost | PC, MB | Survey inference; not measured (CR §6.2) | Prove or model-check a fixed property set before and after an ownership move; count invariant-by-operation obligations; re-verify after a scripted representation-preserving change and a scripted invariant-changing change | DM 7; CR T2 |
| TC09 | Cost rises steeply with the largest coupled cluster, not total size; tightly coupled parts should stay together | PC, MB | X for unaided people (n = 2–5, Moderate); T/A for model checking | Compare a coupled part's monolithic state space with the best split's premise-check cost; record reviewers' time against the largest cluster they had to hold | DM 11; CR T4, T11 |
| TC10 | A split reduces verification cost only when each new interface is small *and* tight | PC, MB | T; X negative evidence; designer-supplied successes only | Model a design monolithically and as components; record interface size, over-approximation and checking cost at matched bounds | CR T1 |
| TC11 | Contracts written for local verification are too weak for composition, whether written by agents or people | PC, MB | Correlated (one shared benchmark) | Agent writes contracts in isolation; check whether each caller's needs are implied; repeat with contracts supplied | CR T6 |
| TC12 | The stopping signals predict higher change spread and lower success, including the harm of unguided revision | CB, PC | Mixed A–T; Repo0 single preprint | Record every DM §11 signal per iteration and relate it to later outcomes | DM 6 |
| TC13 | Every requirement move is classified, ledgered and accepted; a silently dropped behaviour scores as failure | DB, MB | Commissioned | Audit each design's ledger against the brief; seed an unaccepted drop | DM 8 |
| TC14 | An adversarial review of a brief's "fixed" assumptions moves a material share into the change list | DB | R (Heninger) | Adversarial review before design; count assumptions moved | DM 10 |
| TC15 | Separately specified, separately verified generation beats holistic generation for weaker models, perhaps not for the strongest | DB, CB | X for generation procedures | Two model tiers; with and without per-part verification; record tokens | DM 9 |

**B. The loop**

| ID | Claim | Seams | Grade | Smallest informative experiment | From |
|---|---|---|---|---|---|
| TC16 | Goal-bound selection yields better decompositions than consequence-weighted or global ranking over several iterations | CE, CB | Hypothesis; descriptive support only | Same inputs, rule varied, selection rule recorded per target | DI §17; §3.7 |
| TC17 | A floor of materially different alternatives, including merge and leave as is, changes outcomes; joint presentation in one frame changes the human's choice | DB, CE | X for forcing devices (non-decomposition); hypothesis here | Vary the floor; count materially distinct candidates per unit of review effort; record the human's rating alone and within the set | DI §17; DR H2; SC H4 |
| TC18 | Which improvement signal tracks decomposability, in each kind of system | CE, CB | Hypothesis | Record every DI §11 signal and DR H10's view count per iteration beside the human's judgement | DI §17; DR H10 |
| TC19 | How the bound for design work should be set | CE | Silence | Compare fixed-budget, purpose-based and bounded-patience stopping | DI §17 |
| TC20 | A panel judge (§3.2) can stand in for a ground-truth judge; a second model judges without self-preference; the panel is not gamed | DB, CE | Hypothesis | Record judge–human disagreement per iteration; calibrate the second model on repeated items; hide the judge from the proposer | DI §17, §6.2; DE §5 lens; §3.2 |
| TC21 | Which move made decomposition possible can be attributed | CE | Method, not claim | One move per iteration; replay the same independent scenarios before and after; revert and re-check; note the next change built on the move | DI §17 |
| TC22 | Brief-first and implementation-constrained loops fail differently | DB, CE | Hypothesis | Run both; classify failures as early decisions compounding or inherited entanglement | DI §17 |
| TC23 | Explicit early boundaries or large replacement batches: which gives lower total cost for the same outcome | CB | Hypothesis; framed from two lenses (§3.1) | Vary patch size, replacement scope and component granularity independently | DM 13; §3.1 |

**C. The existing-system path**

| ID | Claim | Seams | Grade | Smallest informative experiment | From |
|---|---|---|---|---|---|
| TC24 | A classified ledger changes what an agent preserves, compared with the test suite alone | CE | Hypothesis; mechanism supported (R, X) | Arms with and without the ledger; escaped differences on required rows and unapproved changes to accidental rows | ES E1 |
| TC25 | Tests generated from the ledger or a specification assert fewer defects than tests generated from the code | CE | X at unit level | Share of generated assertions encoding known defects, by source | ES E2 |
| TC26 | Seams chosen from the target remove coupling; seams from legacy structure reproduce it | CE | R; A | Whether the entanglement statement's coupling is removed or moved, by seam source | ES E3 |
| TC27 | A written migration design with forced orderings and a recorded ordering rationale lowers the rate of intermediate states that do not land working | CE | R, n = 1 | Fraction of working intermediate states with and without it | ES E4, §3.3 |
| TC28 | Plan review finds defects concentrated in beliefs about the current system | CE | R, n = 1 | Classify plan-review findings as target, path or belief | ES E5 |
| TC29 | For a side-effect-free bounded unit, replacement from contract and reference with shadow promotion costs less in total than incremental change; a rewrite that keeps interface and call structure keeps its equivalence obligation local | CE, CB | R without comparison; T/R for relational verification | Arm C against Arm I on the same unit, every cost term reported; agent rewrites one component keeping call structure and one changing it | ES E7; CR T9; DM 12 |
| TC30 | Cheap production favours phased transition with temporary scaffolding over a single-event cutover | CB | Hypothesis from R-graded premises | Cost terms per arm; whether scaffolding cost still drives the choice when P is small | ES E6 |
| TC31 | For units that own persisted state, the transition term dominates, whatever the path; transition fields stay necessary wherever a boundary has outside consumers | CE | R; hypothesis for agents | Share of X in the total by statefulness; one boundary with outside consumers and one without | ES E8; SC H10 |
| TC32 | Without oracle, statement and model protections, agent-driven work produces gaming incidents | CE, PC, MB | X (May et al. 2025); R | Hash statements and models before, diff after; count deletions, skips, relabels and weakenings with and without protections; seed a weakening to confirm it is caught | ES E9; CR T8; DR H9; DE §6.7 |
| TC33 | Translation or porting preserves the old decomposition | CE | R, repeated | Structure measures before and after a port with no separate redesign | ES E10 |
| TC34 | The contract step completes more often with a named owner and a ratchet | CE | R/M | Transitional components remaining at the end, by design feature | ES E11 |
| TC35 | Target documents and views drift from code unless derived or mechanically checked | CE | R, n = 1; M on drift | Drift count after N days with and without a check; freshness at trial end | ES E12; DR H5 |
| TC36 | Deciding required against accidental behaviour, not producing code, dominates human time | CE | R/M; hypothesis for agents | Human hours per cost term | ES E13 |
| TC37 | A focused model of what the oracle cannot see repays its cost more often than a whole-system model | MB | Hypothesis | Findings per hour, by model scope | ES E14 |

**D. Model and verification burden**

| ID | Claim | Seams | Grade | Smallest informative experiment | From |
|---|---|---|---|---|---|
| TC38 | Composing the system model at component observations keeps system checking cheap without losing joint findings | MB | Commissioned, one subject (H8) | Repeat H8 on a second trial system | CR T3 |
| TC39 | State-space growth at a fixed bound, not model length, is the useful design signal for a model checker | MB | R; M | Per iteration: model length, state count at a fixed bound, time to first counterexample, encoding; two encodings at matched assurance | CR T10 |
| TC40 | Measured effort understates runaway cost, because abandoned attempts leave no record | MB | Combiner inference, Low | Record every abandoned modelling or proof attempt with its cost and reason; instrument agent effort per obligation from the first run | CR T12; DE §2 lens |
| TC41 | A design-time count of assumptions, spanning invariants and disturbing operations predicts post-model verification cost | MB, PC | Combiner inference, Low; no instrument (DE §15.1) | Record the counts before modelling each candidate split; correlate with authoring hours, checker cost and composition findings | CR T13 |

**E. Views and explanation**

| ID | Claim | Seams | Grade | Smallest informative experiment | From |
|---|---|---|---|---|---|
| TC42 | An obligation-typed boundary table exposes more entanglement than a structure diagram | CE | Hypothesis | Confirmed entanglements, seeded-omission detection and correction cost against a component view of the same candidate | DR H1 |
| TC43 | For a new design, problem-side views flag the entanglements implementation later finds | DB | Hypothesis | Count later entanglements flagged and missed | DR H3 |
| TC44 | A realisability check of global coordination views finds implied behaviour worth its cost | MB | Hypothesis; basis at abstract | Implied behaviours found, later defects, modelling cost | DR H4 |
| TC45 | Agents read views better as text encodings with explicit relations and direction | MB | Evidence on the failure; hypothesis on the remedy | Agent-reader effect across encodings | DR H6 |
| TC46 | Explanation through question-tied views, judged by prediction and reconstruction, beats the baseline's explanation at similar effort | MB | Hypothesis | Change-impact prediction; explain, diagnose and re-rate; reconstruct and compare; seeded omission | DR H7; DE §3.4 |
| TC47 | Agent-made views checked edge by edge carry fewer relation errors to the human | MB | Evidence on the failure | Edge precision and recall against extracted dependencies; correction counts | DR H8 |

**F. The catalogue**

| ID | Claim | Seams | Grade | Smallest informative experiment | From |
|---|---|---|---|---|---|
| TC48 | Contraindications with alternatives, and a near miss, lead to fewer misapplied moves | CE | Untested for people and agents | Seeded situations that resemble but do not warrant a move; same entries with and without the fields | SC H1 |
| TC49 | Selection through the entanglement index and a short-list read in full beats choosing from descriptions | CB | Hypothesis; X for tools and skills | Same catalogue as descriptions against the procedure; record the move chosen, reviewer suitability, steps and tokens | SC H2 |
| TC50 | Restating the entanglement in the catalogue's vocabulary before lookup improves selection | PC | Hypothesis | Ablate the restatement step | SC H3 |
| TC51 | Decision pages listing merge and do nothing beside splits reduce superficial splits | DB, CE | Hypothesis | Count splits the reviewer judges superficial, and later reverts | SC H4 |
| TC52 | An entry that names a check leads to fewer broken obligations | MB, CE | Hypothesis | Obligations broken and found later, with and without the check field | SC H5 |
| TC53 | Selection holds steady as the catalogue grows, provided the short-list stays small; readers apply the entanglement kinds consistently | CB | Hypothesis | Same entanglements against catalogues of different sizes behind one index (the seed catalogue is the smaller arm); inter-reader agreement on kind assignment | SC H6; §8.1 |
| TC54 | A worked example paired with a contrasting case transfers better than one example | CE | Hypothesis | Entries differing only in examples; count misfit copied features | SC H7 |
| TC55 | Logging each application and distilling periodically refines entries better than editing after each use | — | Hypothesis; R (corpus) | Log every selection and outcome across the trial series | SC H8 |
| TC56 | Established names for established moves are selected and applied more reliably than new coinages | PC | Hypothesis | Same entries under established and neutral names | SC H9 |

**G. Measurement itself**

| ID | Claim | Seams | Grade | Smallest informative experiment | From |
|---|---|---|---|---|---|
| TC57 | Cheap generation raises the judging burden unless candidates are filtered by a measure the trial trusts | CB | Hypothesis (Glorie et al. 2008) | Human minutes per candidate set, with and without a filter | DE §1 lens |
| TC58 | A process that displays its self-assessment steers a design reviewer | CB | Evidence for code review; hypothesis for design | Show and hide self-assessments across matched items | DE §5 lens |
| TC59 | Normalising the artefacts' surface form reduces unblinding | CB | Hypothesis | Record the reviewer's guesses with and without normalisation | DE §5 lens |
| TC60 | An agent-driven process tuned against a structural score moves the score | CB, PC | Hypothesis; silence for structural scores | Hold one structural measure back from the process and compare it with the tuned one | DE §7 lens |
| TC61 | Replicated agent developments from one brief can stand in for team replication, with run variance in place of team variance | CB | Hypothesis | Several developments per arm, with an A/A comparison | DE §4 lens |

**The negative cases to include** (DI §17, B): an apparently cleaner split whose
orchestration obligations grow; a redesign that becomes simpler only after a
representation change; a case where consolidation wins. DE §12.3 adds a case where
the method should not help, as a negative control, and seeded entanglements as
positive controls.

### 9.2 What the trials must not claim

The union of CR §15, DE §12.6, ES §11.7, DR §11.4, SC's cautions and DM §14:

1. **Verification savings from a design review alone.** The brief forbids it
   (CR §15; DE §12.6).
2. **A green without its bound or depth, or an agent's green without the statement
   it proved** (CR §15).
3. **Component greens as if they discharged the composition obligations**
   (CR §15).
4. **A cheaper check that proves a weaker property, counted as simplification**
   (CR §15; DE §2.5).
5. **A modest average effect.** Small-n designs have almost no power below about
   d = 1.5, and a ten-point agent difference needs 120–200 tasks (DE §12.6).
6. **Generality** beyond these systems and this reviewer (DE §12.6; ES §11.7).
7. **Long-run maintainability or upkeep** (DE §12.6; ES §11.7).
8. **Results for other models or agent stacks.** They are re-measured, not
   inherited (DE §12.6; CR §16.3).
9. **A proprietary or composite score as an outcome** (DE §9, §8.1).
10. **A structural gain that coincides with a change in module count**, until the
    count is explained (DE §8.6).
11. **Self-rated understanding, satisfaction or an LLM's quality rating as the
    primary measure** of a view or an explanation (DR §11.4; DE §8.4).
12. **Undetermined counted as kept or dropped; a keep licensed by a doubtful
    comparator** (DE §12.5).
13. **A measured limiting scenario.** The near-free scenarios are counterfactual
    totals computed from measured terms (ES §11.6; DE §11.3).
14. **Behaviour under real consumers** where the case has none (ES §11.7).
15. **A view or a catalogue as the source of its own ground truth** (DR §11.4) or
    of its entries' evidence ("A catalogue cannot inherit its entries' evidence
    from its own reputation", SC §4.1).
16. ***Several surveys agree*** as corroboration for a correlated claim (§1.2).
17. **Absence of gaming** where no protection or seeded weakening was in place
    (DR H9).
18. **Verdicts summed across seams or kinds of evidence** (DE §12.5).

### 9.3 Designing the evaluation

DE §12 states the options with their trade-offs, and the evaluation-design leaf
already names them. What the cross-survey reading adds:

- **The corpus's records are the most transferable evidence and the most
  correlated.** DE's sixteen lessons (§10.2) come from the same operator,
  harness and agents as the trials, which is why they apply and also why they
  share the trials' blind spots (§1.2).
- **The human is the trials' scarcest resource, and their power is set by the
  human-judged measures** (DE §4 lens). Every protocol in §9.1 costs the one
  reviewer's time. The register is a menu, not a plan.
- **Instruments exist for some claims and not others** (DE §8.6). Five quantities
  the brief asks for have no validated instrument: composition cost, caller burden
  with agent callers, independent change before implementation, the effort of
  producing a design explanation, and an agent's reasoning burden as distinct from
  its success. The trials report them as exploratory.
- **B6 ablations carry attribution.** The brief requires the views and the
  catalogue to be exercised, and only arms without them can show what each
  carried (DE §12.2).

## 10. Corpus integration: the gaps per skill

This section serves `corpus-integration` and the ownership decisions of
`decomposition-process`. It merges every survey's assessment of each skill. The
survey sections cited are the evidence. A "proposed owner" is **Synthesis** for
`decomposition-process` to decide.

### 10.1 `codebase-design`

**What it covers.**
- Per-step interface content: obligations, a representative path, ownership,
  "design it twice" with four framings, counterexamples, and caller burden kept
  apart from internal entanglement (DI §15; DR §9.2).
- The interface as "everything a caller must know" (CR §7: I1, I6 and part of I9).
- Worked examples, each with a counterexample and verification or a reversal
  condition (SC §7.1).
- A seam row after Feathers (ES §9.2).
- "Assess obligations, not a line-count ratio" (DE §10.3).

**Gaps, by survey.**
- DM §13: dependency structure; invariant ownership and the coordination theorems;
  a catalogue of moves by kind; over-decomposition at system scale; the empirical
  size record and stopping signals; change history as coupling evidence; agent
  evidence; replacement.
- CR §7, §13: the assumption side of an interface (I2, I3, I4, I7, I10, I11);
  composition obligations; verification cost as a boundary criterion.
- DI §15, §5.6: next-target selection; a judge the proposer does not control; two
  separate verdicts; a bound; design-level exits; a statement that "smallest
  coherent change" does not exclude bounded replacement behind a preserved
  contract. DI's combination corrected DI-A's claim that step 4 lacks a mechanism
  for difference: it names four framings.
- DR §9.2: a comparison frame; any view for explaining a composition.
- ES §9.2: the characterisation half of Feathers; multi-step transitions with
  working intermediate states; persisted state and consumers; current against
  required. Its "tool approaching retirement" example prices human coding time;
  "The method should price such examples in verification and review, not typing."
- SC §7.1: applicability stated apart from narrative; an evidence letter and a
  status per example; a system-level index.
- DE §10.3: no counting rule for obligations, caller burden or entanglement.

**Proposed owner.** It keeps per-step interface content and references the new
guidance for the loop, the catalogue and the existing-system path.

### 10.2 `model-led-development`

**What it covers.** Instrument routing by kind of question, grown from a log, with
honest *untested* rows (SC §7.2). The cost half of H8 (CR §5.6). Specification
correction as the product of modelling existing code (ES §9.4). "Nothing checks
that the code matches the model" (DR §9.3). Lessons 7 and 8 of DE §10.2.

**Gaps.**
- CR §5.6, §13: it omits H8's second half. A campaign that models only components
  will not see the class of defect that motivated this grove's own redesign. CR's
  combiner confirmed the omission by search, with a positive control. It also
  omits the observation discipline, the placement rule and entry 045. Its routing
  is a heuristic, not a theorem.
- DR §9.3: models as instruments for comparing decompositions, and models as
  explanations beyond the invariant list.
- ES E14: a focused model of what the oracle cannot see, as the existing-system
  path's modelling rule.
- SC §6: its evidence resolves only through the log, which fails the walk-away
  check for re-running.

**Proposed owner.** It keeps model selection. The new guidance references it for
focused probes and asks it to state both halves of H8.

### 10.3 `simplify-project`

**What it covers.** A contract wider than runtime logic; before/after equivalence
("only a before/after comparison supports an equivalence claim"); a separate
ledger for contract changes; the contract owner's authority; adapters kept while
consumers cross them (ES §9.1). Its separate behaviour-change ledger is the
practice requirement moves need (DM §13). Its contract-width rule bounds any
equivalence claim for a replacement (CR §12.3). Acceptance is an obligation test:
"Lines and files removed are supporting metrics, never the acceptance test"
(DE §10.3). Keep, Fold, Move, Delete and Defer are the retirement vocabulary
catalogues lack (SC §7.6).

**Gaps.** Its dispositions act on artefacts, not on designs (DM §13). Discovery
stops at reachability (ES §9.1). The ledger separates preserved from changed, but
not current from required from defective. It has nothing on moving state, rollback
or compatibility windows, no replace-or-modify comparison, and no old system as a
live oracle (ES §9.1). It has no view of shared state beyond ownership, and no
coordination view (DR §9.4). It has no counting rule for obligations (DE §10.3).

**Proposed owner.** It keeps the preservation ledger and the equivalence rule. The
existing-system path references it and extends the ledger's classes (§5.1).

### 10.4 `grove-design`

**What it covers.** Design artefacts and a visual design-discussion guide. The
guide matches the evidence on question-first notation, semantic captions and
source as the artefact (DR §9.1).

**Gaps.** No loop, alternatives rule or stopping rule, and no reference to Grove's
pass series (DI §15). No view aimed at entanglement, no comparison frame, no check
on the reader's understanding and no link to code. Its evidence base is tool
documentation (DR §9.1). It says nothing about measuring or accepting a design
(DE §10.3). ES and SC do not assess it.

**Proposed owner.** It keeps the artefacts and the visual guide and references the
method's views and loop. An edit beyond a reference changes the Grove methodology
for every grove and needs its own design leaf (the corpus-integration leaf's own
note).

### 10.5 Grove's slicing rules and pass series

**What they cover.**
- `grove-planning`'s smallest independently useful working increments, where
  changes that cannot leave the product working stay together. This is the
  migration-design invariant stated as a planning rule (ES §9.3). Its independence
  test is the property Parsel's gains depend on (DM §13).
- The spine's expand–migrate–contract, one leaf per stage (ES §9.3).
- The pass series and the feedback bound: declared steps, an exit checkable at pass
  end, a numeric cap, stop and say so, and a bound "fixed in advance and not
  derived" (DI §15).
- The aimed handoff: "What a review chain bought here was the handoff, not the
  head count" (DI §15).
- The review-yield record: no review came back empty, so an empty review cannot be
  an exit (DI §12).

**Gaps.** How to discover the current system's contract, how to move persisted
state, how to choose seams from the target, and when replacing a unit beats
changing it (ES §9.3). No survey found a gap in the loop control itself. The gap
is its connection to per-step content (DI §15).

**Proposed owner.** The loop's control reuses the pass series rather than a
parallel status artefact (DI §15; §5.2 step 0).

### 10.6 `grove-planning`

Its slicing rule and working-increment search are assessed in §10.5 (ES §9.3;
DM §13). DE §10.3 adds that it says nothing about measuring or accepting a design.
No survey proposes changing its slicing rule. The method relies on its independence
test (DM §13).

### 10.7 Other corpus artefacts the surveys used

| Artefact | What the surveys take from it | Where |
|---|---|---|
| `doubt-driven-development` | Lessons 15 and 16: structure can make disagreement impossible; read signals that are scale-free, never a count going down | DE §10.2 |
| `authoring-conventions` | Descriptions as capability plus trigger, never a workflow summary; negation primes; progressive-disclosure thresholds | SC §7.4 |
| The Grove spine's condition and procedure split; the wording micro-test | "Keep the `if`, defer the `then`"; 0/10 against 10/10 | SC §7.5 |
| `PROVENANCE.md` | Claim-level source keys separating synthesis from sources; UNVERIFIED marks | SC §7.6 |
| `docs/preservation-baseline.md`; `docs/specs/module-decomposition.md` | The corpus's model of the preservation check; numbered decisions cited from code | ES §9.5; DR §9.5 |
| `CONTEXT-MAP.md` | States what enforces each boundary, a mechanism with no literature counterpart found | DR §9.5 |

## 11. Re-reads: the register

Every claim a survey flagged for re-reading before it bears weight downstream,
with its status. "Done" gives who read the primary and what it found. "Not done"
gives the reason and what a downstream design must say if it relies on the claim.

| # | Claim | Flagged by | Status | Result, or reason and consequence |
|---|---|---|---|---|
| R1 | Segment's reversal quotations; DI-B's "retained an isolation need" | DM §15.3; DI §18.4 | **Done.** ES read the original (segment.com through the Internet Archive) and the Twilio copy in full. This document checked both saved texts | DM-A's quotations are accurate: "operational overhead increased linearly with each added destination"; "all of them were using different versions of these shared libraries"; over 140 services consolidated. The post also says: "We are currently working on a much more robust way to prevent one destination from taking down the entire service while still keeping all the destinations in a monolith". So DI's combiner is right that crash isolation was given up, and B is right that the isolation need was kept. Grade R (company blog). §3.6 |
| R2 | Hirschi & Frey 2002 scaling laws | DM §15.3 | **Partly done.** CR-A read the underlying thesis (Hirschi 2000) at the primary. The 2002 paper stays closed | About 3× per added variable of a fully coupled parameter-design block, for unaided people, *n* = 2–5, replicated for *n* = 2–4: **Moderate** in that narrow form (CR §9.2 C5, §17). The experiment measures the cost of coupling, not of modularity (DM §6.2). The broad exponential form is not supported |
| R3 | RefactorBench 22% against 87%; Liu et al. 2024 unsafe-refactoring counts | DM §15.3 | **Done** by ES at the primary (ES §8.2). This document read ES's register entry | RefactorBench measures completion of structural edits with repository tests off; its text and table disagree (18% against 22%); one human with a five-minute limit. Liu et al.'s denominators (176 GPT-4 and 137 Gemini refactorings of 180 requests) and its definition of "unsafe" are confirmed; its semantic and syntax split is internally inconsistent. §1.3 |
| R4 | Ousterhout's class-size range | DM §15.3 (owner SC) | **Not done** | SC never cites it; SC read Ousterhout only through an author extract. No downstream claim uses a size range, and none should cite one |
| R5 | Repo0's results | DM §15.3 (owner DI) | **Done** by DI-A at the primary (abstract, §I, §II-C, the ablation, §IV-C). This document checked the saved text | Confirmed: "unconstrained LLM-decided structural actions tend to over-decompose the repository architecture and degrade downstream correctness"; further free restructuring "degrades coverage, pass rate, and voting rate after one round". Limits: generation from requirements, not restructuring existing code; six repositories; two small models; thresholds set on two held-out repositories; method authors. One preprint: **Low** as a general claim |
| R6 | Co-change results (Cataldo et al. 2009; Schwanke et al. 2013) | DM §15.3 (owner DE) | **Done** by DE at the primary (DE §1.7) | Logical dependencies explained most fault variance at two firms, without causal claim. At Siemens, pairwise change-coupling measures were "ill-behaved or hard to relate to practical tasks", and size and fan-out predicted faults fairly well. An independent industrial check found a weak relation (Kirbas et al. 2017). DM §7's containment criterion stands, but co-change is a locator, not a measure of it |
| R7 | CR-A's "contradicted for proof" | CR §16.4 | **Done** by CR's combiner (Matichuk et al. 2015) | "Not supported" for interactive proof, on a neighbouring variable in a completion-conditioned sample (CR §5.1) |
| R8 | DafnyComp's "3.69% of programs" | CR §16.4 | **Done** by CR's combiner | A mean across models at Pass@8, over syntactically valid outputs. The cross-benchmark gap is not a controlled composition effect (CR §5.4) |
| R9 | CR-A's quadratic as a design property | CR §16.4 | **Done** analytically by CR's combiner | Survey inference, Moderate; the regression is not evidence for localising invariants (CR §6.2) |
| R10 | The small-scope hypothesis | CR §16.4 | **Not done**: a caveat, not a claim a primary could settle | All quantitative evidence uses seeded mutants, and scope adequacy is undecidable. Any bounded check quotes its bound (CR §15) |
| R11 | The Hyper-V verification outcome | CR §16.4 | **Not done**: no primary source found (CR-A) | No downstream claim depends on it |
| R12 | The contract monograph's 17–59% integration-time figures | CR §16.4 | **Not done**: the consortium report is unlocated | No claim depends on it; do not cite |
| R13 | DI-A's claim that convergence of the design loop is "a consequence of decomposition" | DI §18.4 | **Done** by DI's combiner (Smith & Eppinger 1997, scanned pp. 280–281) | A Low-confidence analogy: the model's own scope excludes restructuring (DI §5.2) |
| R14 | Global scenario views specify unrealisable behaviour (Uchitel et al. 2004) | DR access notes | **Not done**: only a truncated abstract is reachable, and no saved text exists | H4's basis is theorem-level work read at abstract. A design that adopts H4 carries it as a hypothesis |
| R15 | DI-A's claim that `codebase-design` step 4 lacks a mechanism for difference | DI §18.4 | **Done** by DI's combiner | The step names four framings; the criticism is overstated (DI §5.6) |
| R16 | Brooks's 1995 retraction of "plan to throw one away" | DI §18.4; ES §15 | **Not done**: the book is paywalled, and both surveys found only a secondary quotation | Not load-bearing; do not cite |
| R17 | Cedrim et al. 2017, and the industrial "refactorings in blocks" study | DI §18.4 | **Not done**: both are read only through Sellitto et al. 2022 and AlOmar et al. 2019 | DI §4.6 ("judge a coherent increment") leans on the second. It has independent support in Mo et al. 2016 (the Decoupling Level may fall mid-refactoring) and in DI-B's reasoning. A design citing §4.6 should cite Mo et al., not the blocks study |
| R18 | Quotations from Royce, Brooks 1975 and Rittel & Webber | DI §18.4 | **Not done**: provenance unclear | Not load-bearing |
| R19 | ADD 3.0's stopping rule | DI §18.4 | **Not done**: DI-B could not retrieve it, and SC lists the ADD 3.0 material as an access gap | Not load-bearing |
| R20 | Yatani et al. 2009, the sole basis of "modularity reduces the need for views" | DR access notes (DOI not verified) | **Not done**: a bibliographic check would not change the claim's weight | One study at partial reading. §3.4 already limits the claim, and H10 is carried as a hypothesis with its joint-view caveat |
| R21 | Chand et al. 2026, dependency-ordered batches against file-level translation | ES (marked abstract-only, used with figures) | **Done**: this document checked ES's register entry and quotation | The figures are in the abstract itself: 38.16% compilation and 9.39% test success file-level, against 100% and 100% for dependency-ordered batches. Limits: one 51,000-line industrial system, interoperable language pairs only, an industrial co-author. The use stands at X with those limits |
| R22 | Orlanski et al. 2026, erosion of agent code | ES (marked abstract-only); DI §14.1 | **Done**: this document checked the saved full text | Erosion rose in 77% of agent trajectories against 53% of human repositories; verbosity rose in 75.5%; agent code was 2.3× more verbose and 2.0× more eroded than 473 open-source repositories. Both uses stand |
| R23 | Aspinall & Kaliszyk 2016 | DE (extracted in an earlier session through a logged-in browser) | **Not done**: a re-read would need the same access, which the grove's research rules now forbid | DE cites it for "effort prediction in general cannot be feasible". No downstream claim needs it, because Staples et al. 2014 and Matichuk et al. 2015 carry the proof-effort points. Treat it as evidence obtained by an excluded means |
| R24 | Khatri 2026's power figures (a ten-point difference needs 120–200 tasks) | DE (arXiv identifier mismatch, "flagged for the orchestrator") | **Not done**: the mismatch is in DE's indexes, and the content was read from a saved copy | The figure agrees in direction with Xu & Wu 2026 (minimum detectable effects of 8–16 points). `evaluation-design` should resolve the identifier before citing it in the pre-registration |
| R25 | Anda 2007: experts and metrics agreed on four systems and both missed measured effort | DE (abstract only) | **Not done** | DE uses it for a review option, "Judging before implementation, and again after". The option stands as a protocol; its evidence is thin |
| R26 | Agents on architectural smells, 63.1% false positives | DR seeds | **Done** by SC at the held text (SC §4.6) | A static detector's rate, judged by one expert on one codebase, not an agent rate. §1.3 |
| R27 | "the most fragile artifacts" | DR §5.5 (the digest found no source in the cited section) | **Done**: this document found the source in DR's saved register | De Luca et al. 2026 (CIAO), §V.D, p. 9: "diagrammatic views were perceived as the most fragile artifacts", from 22 developers' perceptions of one tool's output. DR's pointer to its own §4 lens is a wrong cross-reference. The claim is perception, M, own tool |
| R28 | Internal inconsistencies found in the single surveys | The digests | **Recorded**, not re-read | DR: the "7 plus or minus 2" and "above 50 elements" figures in DR §10 cite §5.2, which does not state them; the 16.7–32% figure is cited to two studies in §2.2 and one in §10; one key names two Jackson works. SC: evidence letters differ for Mäntylä 2005, Kerievsky 2002, Zhu et al. 2026 and Hasan et al. 2026; the Arcelli Fontana false-positive catalogue is marked "not read" (SC §11.6) while a 2016 paper by the same authors is quoted (SC §4.3). ES: Abid et al. 2020 is marked full but "could not be checked beyond titles". DE: two reference entries are garbled. None changes a claim graded here. The letters should be checked before `catalogue-breadth` unions them |

**Downstream rule.** A design that relies on a claim in rows R4, R10–R12, R14,
R16–R20 or R23–R25 says that the claim was not re-read, and why.

## 12. Sources

Every source is cited by the survey section that holds it, and each survey's
reference list gives the locator:

- DM-A, *References given only in short form above*; DM-B, *Primary-source
  register*; DM §17;
- CR-A, *References*; CR-B, *Primary sources*; CR §18;
- DI-A §17; DI-B, *Primary sources*; DI §20, including its hand-built key map for
  DI-B's bracketed keys;
- ES §16; DR §16; SC §16; DE §16.

**Key map.** This document cites surveys by the short forms of *Inputs and how
they were read*. Its row handles (TC, EK, R) are local and are listed in the
sections that define them. No reference in this document is keyed by surname and
year to a register entry. Each source is named with the survey section that
holds it, so the survey's own hand-checked key resolves it.

**Sources this document examined directly.** All six were read from texts that
earlier sessions of this grove had saved:

| Source | Locator | Used for |
|---|---|---|
| Noonan 2018, *Goodbye Microservices* | <https://web.archive.org/web/2018/https://segment.com/blog/goodbye-microservices/>; relocated copy <https://www.twilio.com/en-us/blog/developers/best-practices/goodbye-microservices> | R1, §3.6 |
| Chen et al. 2026a, Repo0 | <https://arxiv.org/pdf/2608.19854v1> | R5 |
| Gautam et al. 2025, RefactorBench (ES's register entry) | <https://arxiv.org/abs/2503.07832> | R3, §1.3 |
| Chand et al. 2026, DepWareTrans (ES's register entry) | <https://arxiv.org/abs/2608.14128> | R21 |
| Orlanski et al. 2026, SlopCodeBench | <https://arxiv.org/pdf/2603.24755> | R22, §2.11 |
| De Luca et al. 2026, CIAO (DR's register entry) | <https://arxiv.org/pdf/2604.08293> | R27 |

## 13. Limits

### 13.1 Silences shared across surveys

These are searches that found nothing. Where two or more surveys searched
separately, the silence is credible. Where none searched, it is a correlated
silence and says nothing about the thing's value.

**Reached by separate searches.**
- The eight silences of §2.8: no measured decomposition loop; no
  restructure-and-re-measure study; no structure varied with the specification
  fixed; no matched human–agent comparison; no comparison of decompositions before
  implementation; no agent selecting a design strategy from a catalogue; no replay
  of one history against alternative decompositions; no measured rewrite-against-
  incremental comparison.
- No validated stopping rule for design improvement (DI §4.5).
- No round profile for design iterations (DI §6.5).
- No LLM evaluated at recovering hidden runtime, configuration or shared-state
  coupling (ES §15; DR §15.1 for LLM conformance checking).
- No evaluated AI-driven migration of persistent data, and no post-mortem of a
  failed AI-driven rewrite (ES §15).
- No validated protocol for detecting omitted reasoning in a design explanation
  (DR §15.1; DE §15.1).
- No validation of an LLM judge on design artefacts against expert judgement
  (DE §15.1).
- No test of contraindication, near-miss or applicability-boundary fields, and no
  measurement of overuse (SC §15.1).
- No human-against-agent cost of one obligation, and no measure of caller
  obligations with agents as the callers (DE §15.1).
- No independent evaluation of concept design, and no comprehension study of
  context maps, choreographies or obligation-labelled views (DR §15.1; DM §6.1).

**Correlated silences, where no survey looked.**
- Cheap composition checks without proof: consumer-driven contract testing,
  property-based interface checks, and behavioural and session types (CR §6.5).
  SC found no catalogue of property-based interface checks (SC §11.10), and DR
  found no comprehension study of session-type notations (DR §15.1). These are
  the cheapest candidate instruments for composition obligations, and no survey
  assessed them.
- Failure reports for functional core and imperative shell, hexagonal
  architecture and sans-I/O (DM §6.3).
- Modular safety and assurance cases, beyond DE's use of their defeater
  literature (CR §16.1; DE §3.4).
- Team topology and organisational design, except as a named trigger (DI §3).

### 13.2 Access gaps that bear on the method

- **Major books unread in full** by every survey that needed them: Ousterhout,
  Evans, GoF chapter 1, Lakos, Kleppmann, *A Pattern Language*, POSA, Newman,
  *Tidy First?* and Feathers's later chapters (DM §15.1; SC §15.2; ES §15). Claims
  about "deep modules" rest on lecture notes and a public discussion.
- **Closed primaries under load-bearing claims:** Hirschi & Frey 2002 (R2);
  Uchitel et al. 2004 (R14); the text of ISO/IEC/IEEE 42010; Wynn & Eckert 2017,
  the central review of design iteration, which DI-A could not reach (DI §18.1).
- **Abstract-only reads under hypotheses:** Burton-Jones & Meso 2006 and 2008
  (H10, H7); Rosik et al. 2011 (conformance in teams); Sacks et al. 1982 and
  Munder et al. 2013 (DE's baseline and allegiance arguments); Goodhue et al. 1992
  (the only field evidence on create/use matrices).
- **Discovery limits.** OpenAlex and the Semantic Scholar API refused every pass
  of DR (DR §15.2). Search budgets ran out part-way in ES and DE, and
  usage limits stopped DE's passes. Those surveys separate the resulting gaps from
  silences (ES §15; DE §15.3).
- **Excluded means.** One source in DE was obtained through a logged-in browser
  before the rule forbidding it (R23). No other survey reports one.

### 13.3 What this synthesis could not reconcile

1. **The default direction of error** (§3.5). The sources give none. This document
   gives a burden-of-evidence rule for splits, as synthesis, and cannot grade it.
2. **Contract granularity inside a replaceable unit** (§3.1). Both lenses agree at
   the unit boundary, and nothing settles the inside.
3. **The judge at brief stage** (§3.2). A panel is a design, not a finding. Its
   validity is measurable only against the human, who is one noisy instrument.
4. **How to choose a mode** (§5.3). Choosing by the judge that exists is synthesis.
5. **A design-time measure of joint extent.** CR's proxies exist, and no instrument
   has tested them (TC41).
6. **Independent change scenarios** are the only frame available before code, and
   their measured predictive validity is poor (DE §1.9). The method uses them for
   comparison, which does not repair their validity.
7. **Model generations.** If structure compensates for capability (P14), guidance
   tuned now may not hold for the next generation. The surveys date their agent
   evidence, and rates moved within a year (CR §16.3).
8. **The entanglement kinds of §8.1** are a proposal. Their consistency across
   readers is untested (TC53).
9. **The corpus's records** are both the most transferable evidence and the most
   correlated with the trials (§1.2). No reading resolves that. The trials can
   only report it.

### 13.4 Limits of this document

- **How it read.** The four single surveys were read through digests prepared for
  this session, with the survey text read again wherever a claim bore weight. A
  claim in a single survey that no digest carried may be missing here. Each digest
  stated that it covered its whole survey, and each exceeded its length target in
  order to reproduce the tables verbatim.
- **The correlation audit covers sources used by at least three surveys, plus the
  sources the leaf named** (§1.1). It did not intersect every citation of seven
  surveys, as the combinations did for their pairs. An agreement not listed in §1.1
  may still share a source.
- **Cross-survey grades are this document's.** They follow the combinations'
  definitions, applied across surveys.
- **No in-session review.** A `research-a` leaf spends no reviewer. The
  downstream designs that consume this document are expected to earn their own
  review chains (the `decomposition-guidance` node brief).
