# Design moves that make components separable: the combined evidence

## Scope and evidence policy

This document reconciles the two independent `decomposition-moves` surveys:
[`decomposition-moves-a.md`](decomposition-moves-a.md), produced by
`decomposition-moves-k3`, and
[`decomposition-moves-b.md`](decomposition-moves-b.md), produced by
`decomposition-moves-k4`. It is the evidence base for three downstream
consumers named in the grove brief:

- the **decomposition method design**, which needs component-size criteria,
  the moves an iteration can make, and signals that splitting has stopped
  helping;
- the **strategy catalogue**, which needs moves with applicability, resulting
  contracts, costs, counterexamples and evidence;
- the **evaluation design**, which needs the claims that only trials can
  settle.

It unions the two surveys' coverage, merges their transformation tables into
one, flags every disagreement between them, and carries the adversarial move
that neither survey could make on itself.

**Two new primary reads were made, and each is labelled as the combiner's.**
Every other locator is inherited from the survey that fetched it, and each
claim is attributed to the survey that read it. Two load-bearing claims had a
cheap primary check available. They are reported under *Disagreements* (§5.2)
and *The adversarial move* (§6.2). Where the two surveys report one source
differently, the discrepancy is recorded rather than smoothed over.

### Evidence letters

This document adopts survey A's letters because they are finer. B's labels map
onto them as follows.

| Letter | Kind of evidence | B's corresponding label |
|---|---|---|
| **T** | Theorem or formal model | *formal* |
| **X** | Controlled experiment, including a benchmark ablation | *experiment* |
| **M** | Empirical or observational study | none; B has few |
| **R** | First-hand engineering report or post-mortem | *field report*; *prototype/case study* |
| **A** | Advocacy, textbook assertion, or argument or example without reported evidence | *argument/example*; *practitioner argument*; *design proposal* |

B's *hypothesis* and A's *inference* both mean the survey's own synthesis. In
this document they are kept as **survey inference**, and the combiner's own
synthesis is marked **combiner inference**.

### Confidence labels

These grade **independence** first. Independence is the property a combiner
can measure and a survey cannot.

- **High:** both surveys reached the claim through materially different primary
  sources and state it compatibly.
- **Moderate:** one survey supplies the evidence and nothing in the other's
  corpus contradicts it. Or both reach it, but one of them adds independent
  sources to a shared one.
- **Correlated:** both surveys state the claim, but only through the **same**
  primary document, or through no primary source at all. Agreement of this
  kind is one reading reported twice. It is worth no more than a single
  survey's claim, and sometimes less, because it looks corroborated.
- **Low:** practitioner testimony, a single reachable source, a claim resting
  on an unread or unlocated source, or combiner inference.
- **Commissioned:** the grove brief or charter named the claim before either
  survey ran, so its appearance in both is not convergence.

## 1. Corpus independence audit

This measurement comes first because every agreement credited later depends on
it. The audit extracted every distinct URL from each survey, stripped schemes,
`www.` prefixes, trailing slashes and trailing punctuation, and intersected
the two lists. It then matched documents that the two surveys cite through
different hosts, editions or arXiv views. The instrument was checked both ways.
It returns the exact matches listed below, which is a positive result, and a
deliberately fabricated URL returns nothing.

| | Survey A | Survey B |
|---|---:|---:|
| Distinct cited URLs (normalised) | 278 | 28 |
| Shared as an identical URL | 9 | 9 |
| Shared as the same document under another URL | 8 | 8 |
| B's documents not in A | | 11 |

**Identical URLs:**
- Cockburn's *Hexagonal Architecture*;
- Carlini's C compiler report;
- Moseley & Marks, *Out of the Tar Pit*;
- Vernon 2011 parts I and II;
- Bernhardt's *Functional Core, Imperative Shell* page;
- the Istiod post;
- King's *Parse, don't validate*;
- Shopify's 2020 monolith post.

**The same document under another URL:**
- Parnas 1972 (TU/e PDF in A; Lafayette HTML transcription in B);
- Lampson 1983 (`bwlampson.site` in A; Microsoft Research in B);
- Bailis et al. on coordination avoidance (arXiv 1402.2237 in A; PVLDB vol. 8
  in B);
- Uber's DOMA post (regional and global URLs);
- FunCoder, Kang et al. and Meng & Jackson (arXiv abstract pages in A; HTML v1
  in B);
- Ousterhout's CS190 *Modular Design* lecture (the winter 2018 edition in A;
  the spring 2016 edition in B).

**B's documents not in A:**
- Hughes, *Why Functional Programming Matters*;
- Codd's 1970 abstract;
- Vernon part III, which A mentions but does not link;
- Bailis's explanatory blog post;
- *Lost in the Middle*;
- CodePlan;
- Repo0;
- the Bun rewrite;
- the JustHTML port;
- the Segment post, which B located but did not use;
- the Drexel architecture-documentation lead.

**The conclusion is the reverse of this corpus's previous combination.** The
`specification-capture` combination found 1 shared source in 65, so its
agreements were worth crediting. Here **17 of B's 28 documents are also in
A**, and the overlap is concentrated exactly where the two surveys agree
most. Of B's eighteen moves (M1–M18), thirteen rest wholly on documents that
A also cites. M16 rests partly on them: Parnas is shared, Vernon part III is
not. The exceptions are M4 (Hughes), M7 (Vernon part III, whose content A
reports without linking it), M17 (Bun and JustHTML) and M18 (Bun).
**Agreement between A and B about the classical moves is therefore
largely one corpus read twice.** It is marked *Correlated* throughout, unless
one survey reached the same move through a further, different primary source.

Independence in this pair lives in two disjoint regions:
- **A's empirical, formal and post-mortem material.** About 260 documents that
  B never met, including:
  - the size–defect studies and comprehension experiments;
  - the CALM theorem and the scalable commutativity rule;
  - the agent benchmarks: CoderEval, SWE-bench Pro, Breakpoint, Parsel and
    others;
  - the microkernel and protocol-layering record;
  - the requirement-move literature: Zave & Jackson, and van Lamsweerde &
    Letier.
- **B's replacement and architecture-generation material:** Repo0, Bun,
  JustHTML, CodePlan and Hughes.

**Two correlations lie upstream of both corpora.**

1. **The briefs were not identical.** Two of the human's additions arrived
   mid-sequence:
   - The standing *agent lens* reached A partway through its survey (A,
     *Scope and confidence*).
   - The rewrite-versus-refactor hypothesis was added during `k4`, after A was
     complete (grove brief, *Notes*).

   A's lack of replacement evidence is therefore **commissioning, not a search
   silence**. It must not be read as A having looked and found nothing. This
   breaks the research family's rule that "both researchers get the same
   brief", and it limits the union on this one subject to a single survey.
2. **The brief pre-loaded several conclusions.** Three appear in both surveys
   and are **Commissioned**:
   - The method must not reward "arbitrary module counts, superficial splits"
     (grove brief).
   - Requirement changes must be explicit.
   - The human's claim is to be split into parts and graded, with human-era
     premises named.

   Both surveys reaching "count modules and you measure the wrong thing" is
   partly the brief speaking. Only A backs that conclusion with independent
   measurement: Card et al. and El Emam et al. (§4.1).

## 2. Findings at a glance

1. **The two corpora overlap heavily on the classical moves.** 17 of B's 28
   documents are in A, so agreement on Parnas, Vernon, King, Moseley & Marks,
   Cockburn, Bernhardt, Istio, Shopify and Uber is **correlated, not
   confirmed**. The pair's independent value lies in A's empirical and formal
   corpus and in B's replacement evidence.
2. **Separability is defined by ownership and containment of change, not by
   size.** This is the strongest cross-survey result, graded **High** on its
   independent strands. A reaches it through the empirical size record and
   through Meyer, Opdyke, Page-Jones and Helland. B reaches it through
   Parnas, Vernon and Bailis, together with a sharper operational split of what
   "small" can mean (§4.1). The "not a module count" part is also
   **Commissioned**.
3. **A redraw alone rarely creates independence. Design changes do.** A
   supplies the mechanism (Sullivan et al.'s "reify the issue"), a five-kind
   taxonomy of moves, and fifteen failed first decompositions. B supplies four
   failure mechanisms that agree with it. They converge through partly
   different sources (**Moderate–High**; §4.3).
4. **The two surveys disagree about how strongly the agent evidence supports
   the human's claim.** A says the claim is supported "in a sharper form". B
   says there is "qualified support for particular interventions". Examined
   against the sources, **B's wording is the more accurate.** The benchmarks
   A cites measure how hard multi-file *tasks* are. None of them measures
   whether *decomposing a design* makes the real changes to it smaller (§5.1).
5. **A overstates the one direct test of modularity.** A primary read of Kang
   et al. confirms B's reading: the study varies the modularity of **few-shot
   demonstration code**, not the architecture of a target system. It cannot
   test the human's architectural claim either way (§5.2).
6. **A's finding 7, "overshooting toward modularity costs more", is
   misassembled.** Of its three sources, one (Hirschi & Frey) is evidence that
   *coupling* is costly, which argues for decomposition. It rests on an
   exponent that A restored itself from flattened slide text, for a paper that
   neither A nor this combination could read. One (Ethiraj & Levinthal) is a
   simulation whose sign reverses under another search regime. The robust
   claim underneath is narrower: **cost is set by the largest coupled
   cluster** (§6.2).
7. **Replacement is a real design move, and only B has evidence for it.** A's
   brief never asked the question (§1). Combining A's RefactorBench result
   with B's rewrite reports gives a hypothesis neither survey stated: agents
   may find test-backed reproduction easier than incremental cross-file
   refactoring. Bun and the C compiler show that neither route yields a better
   decomposition by itself (§5.4, §8).
8. **The two AI lenses predict in opposite directions.** A's lens argues for
   drawing contract boundaries **earlier and more explicitly**, because agents
   degrade with change spread. B's rewrite lens allows that **large
   replacement batches** might beat maintaining many contracts. Only trials
   can separate them (§5.5).
9. **Several load-bearing citations are weaker than their use in the surveys
   suggests.**
   - A's Segment quotations carry **no locator**, and B's retrieval of the
     same post timed out.
   - Functional core / imperative shell is cited by both surveys at landing-
     page depth only.
   - Concept design gets a *Full* walk-away verdict from A. B gives the same
     approach, in its agent-generation form, a *runtime-dependent* verdict.

## 3. Coverage map of the union

| Area | Survey A | Survey B | Union status |
|---|---|---|---|
| Classic modularity theory | Parnas (1972, 1976, 1979, 1985, 1994); Stevens–Myers–Constantine; Meyer; Simon; Baldwin & Clark; Sullivan et al. | Parnas 1972; Lampson; Ousterhout lecture | A's coverage contains B's, apart from one edition of the Ousterhout lecture |
| Coupling and cohesion refinements | Connascence, Beck, Martin, the Law of Demeter, command–query separation, co-change studies | Cohesion stated as shared knowledge or a shared obligation (survey inference) | A has the sources; B has a usable operational restatement |
| Code-level transformation catalogues | Fowler, Opdyke, Johnson & Foote, Kerievsky, Lakos (table of contents), SEI tactics, Norvig | Not surveyed | A only |
| Representation and effects | King, Minsky, Moseley & Marks, Split Phase, sans-I/O, hexagonal, functional core / imperative shell | King, Moseley & Marks, **Hughes**, **Codd (abstract)**, Bernhardt (synopsis), Cockburn | Correlated except Hughes and Codd (B only) and sans-I/O and Minsky (A only) |
| State, invariants and coordination | Aggregates, Helland, sagas, CQRS, CRDTs, invariant confluence, **CALM**, **commutativity rule**, RedBlue, production reports | Vernon I–III, Bailis et al. and Bailis's blog | A's coverage contains B's, apart from Vernon III and the blog |
| Design freedom and requirements | Program families, A-7E, SCV, FODA, design spaces, Zave & Jackson, problem frames, goal obstacles, RELAX | A table of obligation kinds (survey inference); M16 | A has the sources; B's four obligation kinds are a useful frame |
| Design theory outside software | Axiomatic design and critics, Alexander, Simon, Ulrich, Whitney, Ethiraj & Levinthal, Hirschi & Frey (via slides) | Not surveyed | A only |
| Over-decomposition and post-mortems | Microservices, SOA, CORBA, microkernels, layering, AOP, reuse, serverless, modular monoliths | Shopify, Uber, Istio; Segment located but not used; Prime Video not recovered | A's coverage contains B's |
| Empirical size and comprehension | About 25 studies, 1984–2024 | Not surveyed | A only |
| AI-assisted development | About 30 benchmarks, trials and reports (2023–26) | FunCoder, Kang, CodePlan, **Repo0**, Meng & Jackson, *Lost in the Middle*, Carlini | Correlated on FunCoder, Kang, Meng & Jackson and Carlini. Repo0, CodePlan and *Lost in the Middle* are B only |
| AI replacement using a reference | Not commissioned (§1) | **Bun, JustHTML**, Carlini | B only, by construction |
| Local prior work | `codebase-design`, `simplify-project`, Grove slicing rules | `codebase-design` and its examples; provenance file | Compatible (§10) |

**Left out of both surveys.** Both put these topics beyond their scope:
- formal composition proofs;
- migration procedure;
- the iteration loop;
- measurement methodology.

Neither searched non-English sources. Neither read the major books in full:
Ousterhout's *A Philosophy of Software Design*, Evans, the GoF catalogue,
Lakos and Kleppmann.

## 4. Agreements, graded by independence

### 4.1 Separability is ownership and containment, not size (High, partly Commissioned)

- **A:** every source defines separability by ownership or by change, and none
  by size (A §1.1). A supports this with the empirical record (A §1.5):
  - no size threshold survives scrutiny (El Emam et al. 2002; Fenton & Neil;
    Card, Church & Agresti, where "arbitrary module size limitations can
    increase module cost");
  - cohesion predicted freedom from faults where size did not (Card et al.,
    M);
  - maintainer cost scales with the number of methods inspected (Prechelt
    et al. 2003, X).
- **B:** the useful question is "what another component must know, assume or
  coordinate to use this one correctly". "Small enough" has four meanings:
  implementation volume, information needed for one change, an invariant's
  state space, and operational responsibility. An evaluation must say which
  it means (B, *Criteria*).

The strands are independent: A's empirical studies and B's Parnas and Vernon
reading share only Parnas 1972. The two framings compose, too. A's two tests,
*ownership* (each decision and invariant has one owner) and *containment*
(real changes stay inside one unit), are exactly the second and third of B's
four meanings. **B's four-way split is the better instrument for the
evaluation design**, because it prevents one measure from standing in for
another. The rejection of module counts is **Commissioned**. Only A's
measurements make it more than the brief restated.

### 4.2 Every invariant needs one owner, and splitting a shared invariant needs an explicit policy (High)

A reaches this through four traditions: design by contract (Meyer 1992),
refactoring theory (Opdyke 1992, T), DDD (Vernon; Evans 2015) and Helland 2007.
It adds measured consequences of *not* doing it:
- Rails applications' feral invariants (Bailis et al. 2015, M/X);
- ACIDRain (M);
- ad hoc transactions (M);
- orphaned records across microservices (M).

B reaches it through Vernon I and III and Bailis et al. 2014, and gives the
paired moves "split at a genuine consistency boundary" (M6) and "regroup
invariant-bearing state" (M7). Vernon and Bailis are shared. Meyer, Opdyke,
Helland and the four empirical studies are A's alone, and independent of B.

### 4.3 A redraw through a fixed design does not create independence; changing the design does (Moderate–High)

A states the mechanism: "Merely clustering a monolithic design into
proto-modules does not produce a modular design" (Sullivan et al. 2001, T).
A's fifteen failed first decompositions are fixed by weakening a
specification, by re-identifying invariants, or by merging, and never by finer
splitting (A §2.4).

B names four failure mechanisms:
- a wrapper that exposes the same representation;
- a split that exports an invariant to callers;
- a service boundary that adds coordination without independence;
- isolated generation whose composition omits behaviour.

B illustrates them with Shopify's "clean wrappers were not enough" case (B,
*Disagreements and failure mechanisms*).

Shopify and Vernon are shared. Sullivan et al., the KWIC-order case, POSIX
`O_ANYFD`, Segment, the component manager and L4 are A's alone. The Meng &
Jackson composition failures are shared.

### 4.4 Requirement change is a legitimate move only when explicit and accepted (Moderate, partly Commissioned)

A gives ten cases and five practices (A §3.2):
- state the original requirement, the restatement and the linking assumption;
- propagate the change through the goal graph;
- make the weaker variant opt-in;
- name the anomalies;
- keep a separate ledger.

B gives the table of four obligation kinds: required user outcome, external
compatibility constraint, incidental implementation choice, and proposed
requirement revision. B adds a point A does not state as sharply:
"weakening an unnecessary internal promise and changing the meaning of a
domain outcome are different acts", and simplicity cannot decide which one is
permissible.

Parnas KWIC is shared. Zave & Jackson, van Lamsweerde & Letier, Clements et
al. and DeCandia et al. are A's alone. Vernon III's stakeholder sign-off is
B's alone. The rule that an agent may *propose* and a human must *accept* is
**Commissioned**: the charter says requirement changes "need to be explicit".

### 4.5 Machine-level and formal costs do not change with who writes the code (High on the logic; Moderate on its scope)

A states this for:
- RPC and datacenter taxes;
- IPC;
- layering;
- partial failure;
- the coordination theorems.

A's premise audit (A §5.8) makes these costs "the most portable guidance". B
says the same of Bailis's result ("the formal condition is unchanged") and of
network hops (M13, M14). The claim is a logical consequence rather than an
empirical one, so independence of sources matters less. It is correct as a
statement about the cost; it does **not** follow that the cost's *weight* in a
decision is unchanged. If agents make the alternatives cheaper, the same
constant cost can decide differently. B makes this point about Istio
("must be revisited rather than assumed"). A does not.

### 4.6 Logical and operational units are different quantities (Moderate)

A adopts Ghemawat et al.'s phrase about conflating "logical boundaries (how
code is written) with physical boundaries (how code is deployed)" (A §4.2,
§4.6 agent lens). B puts the same point in its criteria table ("Logical and
operational units are distinguished"; Istiod). Istio is shared, while
Ghemawat et al., Segment, Prime Video and Kanev et al. are A's alone.

### 4.7 Chatty decompositions transfer cost to the caller (Moderate; upgraded)

B offers this explicitly as a **deduction**, "not a measured outcome", from
M8–M13. A independently supplies evidence for it:
- Lewis & Fowler on "chatty communications" (A);
- DeathStarBench, where RPC is "5-75% of execution time … caused by several
  microservices being too simple" (Gan et al. 2019, M, lab benchmark);
- the tail-at-scale fan-out figure (M);
- the coarse remote facade (A row 44).

B's deduction is therefore **measured at the machine level** by sources B
never met. Its claim about caller *reasoning* burden remains a deduction.

### 4.8 Agent evidence warrants trials, not a size prescription (High)

Both surveys conclude that the agent literature warrants trials of explicit
interfaces, restricted contexts and architecture revision, and that it does
not warrant treating "more components" as the treatment. The two surveys
reach this through disjoint studies apart from FunCoder, Kang and Carlini.
A's include SWE-bench Pro, Breakpoint, Parsel, SWE-agent and code health.
B's include Repo0, CodePlan and *Lost in the Middle*.

## 5. Disagreements, examined against the primary evidence

### 5.1 How strongly does the agent evidence support the human's claim?

**A:** "The agent evidence supports the human's claim, in a sharper form" (A,
finding 9). A grades parts (a) isolation, (b) unit size and (c) decomposition
in design as **Documented**, and (d) "even more than for humans" as
**Hypothesis**.

**B:** "Existing experiments provide qualified support for particular
interventions; they do not establish an optimum component size or the claim
that agents benefit more than humans on equivalent work."

**Examination.** Both surveys agree on (d). The disagreement is over (a) to
(c), and it turns on what A's benchmarks measure.
- **For (a) isolation**, CoderEval, ClassEval, REPOCOD, SWE-bench Pro,
  SWE-PolyBench and Chen & Jiang compare *different tasks* that happen to
  need more or fewer files. A says so itself: "Every benchmark except
  Breakpoint compares *different* tasks, so the spread of a change is
  confounded with how hard the task is." Breakpoint varies the number of
  simultaneous corruptions, not the design. So what is documented is a
  **task property**: changes that spread are harder for agents. The
  **design intervention** the human's claim concerns is not documented:
  decomposing a system so that its real changes spread less.
- **The two can come apart.** Splitting a design into more files can
  *increase* the file count of a given change. So A's own evidence is
  compatible with over-decomposition hurting agents, as A's premise audit
  concedes (A §5.8, second row).
- **For (c) decomposition in design**, Parsel, CodeChain and FunCoder are
  generation procedures on competition-style problems with verified sub-units.
  B's reading is that they show "a generation procedure on coding benchmarks",
  not "long-lived architectural granularity". A's own inference agrees with
  that reading: "The gains come from sub-units that can be *verified
  independently* … They do not come from the modular *shape*."
- **Repo0 (B only; August 2026 preprint)** is the closest to an architectural
  intervention either survey found. It applies add, split, merge and revise
  moves to an explicit component graph before generation. It also reports
  that **unguided repeated revision can worsen outcomes**. A never met it.
  A's central silence ("No study restructures a codebase and re-measures
  agent success") survives in its narrow form, because Repo0 generates rather
  than restructures an existing codebase. But A's finding 9 phrasing should
  not be read as "no architectural experiments exist". B makes the same
  warning.

**Resolution.**
- *Adopted:* B's wording, with A's evidence.
- *Part (a):* documented as a task property; a hypothesis as a design
  intervention.
- *Part (b):* documented within limits. SWE-agent shows that too little
  context also hurts. Frontier models are less sensitive, per Borg et al.
  2026, whose authors are from the vendor of the code-health metric.
- *Part (c):* documented for generation procedures with independently verified
  parts. It is not documented for decomposed form as such.
- *Part (d):* a hypothesis in both surveys.

The "sharper form" A actually establishes is *isolation and independent
verifiability, not smallness*. On that B agrees.

### 5.2 What does Kang et al. 2024 test?

**A:** "The only direct test of modular form found that 'modularity is not a
core factor for improving the performance of code generation models'" (A §5.4).
In finding 9 this becomes "Modular *form* alone showed no benefit in the one
direct test."

**B:** it compares "modular versus inlined **few-shot examples**". It "does not
manipulate a target repository's invariant ownership, contracts or
architecture. It therefore cannot settle the human's architectural claim."

**Combiner's primary check.** The arXiv HTML v1 of the paper was read for this
combination. It describes the manipulation as comparing "how the four code
collections, categorized by their modularity levels, affect performance", in
"the case of utilizing code LLMs with few-shot in-context learning". The
benchmarks are APPS and CodeContests. The models are Code Llama 7B/34B and
DeepSeekCoder 6.7B/33B. **B's reading is confirmed.** The result is evidence
about demonstrations in prompts. It is not a null result for architectural
modularity. A's finding 9 and the matching row of A §11 should not be carried
forward in their stated form.

### 5.3 Should the method err toward integration?

**A**, finding 7: "Three kinds of evidence point the same way: overshooting
toward modularity costs more than overshooting toward integration." A cites
Ethiraj & Levinthal, Hirschi & Frey and L4.

**B** makes no such claim. B's stance is that the failure mechanisms "are
reasons to change the design, potentially by regrouping, rather than reasons
to stop pursuing decomposition".

The human's own standing statement is that LLM development "strongly favours
small modules and high degree of decomposition", to be examined as a claim.

**Examination.** §6.2 below takes A's three sources apart. In brief, only
Ethiraj & Levinthal speaks to the direction of error, and A reports that its
sign reverses under recombination alone. **Resolution:** A's finding 7 is not
adopted as stated. The narrower claim is adopted: cost is dominated by the
largest coupled cluster (Parsel's bound; Simon; Hirschi & Frey as
summarised). That claim is neutral between the two directions of error. It
predicts that the error to avoid is a *large coupled cluster*, which can come
from under-splitting (one big entangled unit) or from over-splitting (a split
that leaves an invariant shared across units). B's stance and the human's
claim are both compatible with it.

### 5.4 Does replacement belong among the design moves?

**B:** yes. B's M17 is "Rebuild a bounded implementation from its contract and
reference". The evidence is JustHTML (a port in about 4.5 hours with
implementation-independent tests) and Bun (the existing suite passing on all
platforms in 11 days, at about $165,000 in API-equivalent cost). The
reference also acts as an oracle, as in Carlini's case. B stresses that
"replacement and decomposition are nevertheless separate decisions".

**A:** no row. This is **not a disagreement of judgement** (§1). A's brief
predates the rewrite hypothesis.

**What A's corpus contributes anyway.** None of it was combined by A for this
purpose:
- *RefactorBench (abstract only):* agents solve "only 22% of tasks with base
  instructions" on multi-file refactoring, against 87% for a time-limited
  human.
- *Liu et al. 2024 (abstract only):* 13 of 176 ChatGPT refactorings and 9 of
  137 Gemini refactorings were unsafe.
- *Stripe:* agents are "incredibly good at building software from scratch
  when there are relatively few constraints".

**Combiner inference (Low).** Agents may be comparatively weak at the
incremental, cross-file path and comparatively strong at test-backed wholesale
reproduction. If so, that asymmetry supports the rewrite hypothesis's premise
from a direction neither survey took. Two limits hold:
- Bun's intended mechanical port "retained familiar architecture", and
  attempted crate separation "still required dependency-cycle repairs" (B).
- Carlini's agents stalled on one giant task until the harness made the work
  separable (A and B).

So **replacement buys freedom to choose boundaries; it does not choose them.**
The vendor involvement is also shared: B notes it for Bun and Carlini, and A
notes it for OpenAI, Anthropic and Cursor. That makes the pro-replacement
reports partly correlated in *interest* as well.

### 5.5 Do agents make early contracts more valuable, or less?

**A's agent lens:**
- YAGNI's premise, "code is easy to change", fails for agents on changes that
  spread. So "fix the boundaries that contain likely changes earlier".
  Hypothesis, with first-hand support from OpenAI: strict layering is "an
  early prerequisite".
- Specifications become cheap to draft, so Parnas's family method pays more
  often (hypothesis).

**B's rewrite lens:**
- Cheap replacement changes the modularity argument. Hiding a decision "can
  define what is safe to replace independently".
- On the other hand, "if whole-system reproduction and checking become cheaper
  than maintaining many contracts, larger replacement batches might win".

**Examination.** These are not contradictory, but they pull in opposite
directions on one decision: how much contract to write early. A's premise is
agents' **sensitivity to change spread**, which rests on the benchmarks
examined in §5.1. B's premise is **near-free construction and testing,
including equivalence**, which the brief directs every survey to carry as the
limiting case. Both are **hypotheses**. B adds the distinction that
reconciles them: "high internal decomposition and large replacement batches
are compatible". A contract may be worth writing *because* it marks a unit
that can be replaced, even when individual edits are not the expected mode of
change. **Unresolved; for the trials.** The evaluation design should vary
patch size, replacement scope and component granularity independently, as B
asks.

### 5.6 Walk-away verdicts that differ on the same approach

| Approach | A's verdict | B's verdict | Examination |
|---|---|---|---|
| Concept design / concepts with synchronisations | **Full**: "Concept specifications and synchronisations are prose or ordinary code" | Needs "the synchronization engine's semantics; rules alone do not remove that dependency" | The two verdicts concern different artefacts. A judges concept design as a notation, from Jackson's essays. B judges the Meng & Jackson generation architecture, where declarative synchronisations are *interpreted* by an engine. By A's own reasoning about aspect-oriented programming ("Without the weaver the program does not do what its code says", **Nil for reasoning**), an engine-interpreted synchronisation layer is at risk of the same verdict. **Adopt B's for the agent-generation variant and A's for the notation.** Combiner inference. |
| Hexagonal architecture; functional core / imperative shell | **Full**: "there is nothing to uninstall" | Needs "real adapters and their environment"; "the latter assessment is limited to the synopsis" | Compatible. A judges legibility of the boundary; B judges runnability. B's scale ("legible is weaker than can run") is the more discriminating. |
| Microservices (Shopify, Uber) | "Decomposition legible; operation lost" | "Private implementation and operational knowledge are not supplied by the reports" | Compatible. |
| Corpus skills | **Full** | Assessed as synthesis, not tested | Compatible. |

B's two cautions apply to both tables. Neither survey ran an uninstall
experiment ("reasoned assessments … **not uninstall or reproduction
experiments**"), and text alone "earns no portability claim".

### 5.7 Grades that differ for the same source

| Source | A's grade | B's grade | Adopted, and why |
|---|---|---|---|
| Vernon 2011 aggregate examples | **A**, "the example is fictitious" | *practitioner example*; part III a *counterexample* | **A.** A constructed example is an argument, however experienced its author. B's "practitioner" describes the author, not the evidence. |
| Carlini's C compiler | **R** | *capability experiment*, not a controlled comparison | **R.** B's caveat is kept: no control condition. |
| Meng & Jackson 2025 | **R**, one case study | *prototype/case study* | Equivalent. Both record "We have yet to conduct a systematic comparison". |
| Kang et al. 2024 | **X/M** | *experiment* | **X**, with the scope B gives it (§5.2). |
| Bernhardt, functional core / imperative shell | Landing page only | *author synopsis* | Equivalent depth. See §6.3. |
| Shopify 2020 | **R** | *field report* | Equivalent. A adds the 2024 follow-up (McGibbon & Salzberg), which B lacks. |

### 5.8 The Segment and Prime Video reversals: different access

- **Segment.** A cites "Noonan 2018 (R)" with verbatim quotations: "operational
  overhead increased linearly"; "all of them were using different versions";
  "140+ services merged into one". **A gives no URL for it anywhere in the
  document.** B located the original on Twilio's site through search excerpts,
  but "full-page retrieval timed out twice", and B deliberately does not use
  it. **Resolution:** A's Segment claims are **Low (unlocated)** until a
  locator is supplied. They are used below only as a reported case, never as
  the sole support for a move. A's review citation (Su, Li & Taibi 2023) does
  independently list Segment among four reverse migrations.
- **Prime Video.** A read an archived copy (locator given). B's search "did not
  recover an inspectable primary original" and excludes the headline. This is
  an access difference, not a contradiction. A's archived reading stands at
  **R**, subject to the usual caveat about an archived vendor post.

### 5.9 Minor divergences

- **Ousterhout on size.** B reports that the 2016 lecture "even offers a rough
  human-oriented class-size range while emphasizing depth over size". A,
  reading the 2018 edition and the Ousterhout–Martin discussion, does not
  report a range. The two editions differ. B does not quote the range, so its
  content is **unverified here**. Both surveys agree that it carries no
  demonstrated agent optimum.
- **FunCoder.** The two readings are compatible. A: "+9.8% on average", "5.09×
  more tokens", "well-defined problems". B: the tested combinations improve
  over direct generation while using more tokens. A's "5–12× token cost" in
  finding 9 combines FunCoder's 5.09× with a self-planning figure that A says
  came from "the research pass's arithmetic", not from the source. The upper
  bound is therefore **survey inference, not a reported figure**.

## 6. The adversarial move

The research family requires the combination to ask, of every agreed claim,
whether the two surveys reached it through *different* primary sources. §1
answered that in aggregate. This section applies it to the claims that matter
most downstream, and adds the misassemblies found on the way.

### 6.1 The strongest-looking agreements are the most correlated

These claims appear in both surveys, carry intuitive force, and would look
doubly confirmed to a later reader. Each rests on a single shared primary
document:

| Agreed claim | Shared source | Independent support elsewhere? | Grade |
|---|---|---|---|
| Hide representation decisions behind one owner | Parnas 1972 | A: Parnas, Clements & Weiss 1985 (R); Sullivan et al. 2001 (T); Garlan & Shaw's counter-case | **Moderate** because of A's additions; the shared KWIC reading is correlated |
| Parse into a value that carries the guarantee | King 2019 | A: Minsky 2011 (A/R) | **Correlated**, A-level only |
| Derive redundant state rather than store it | Moseley & Marks 2006, whose authors call the architecture "a purely hypothetical approach … not in any way been proven in practice" | None | **Correlated**; the sole source disclaims practical evidence |
| Functional core, imperative shell | Bernhardt, read at landing-page or synopsis depth by both | A: sans-I/O docs (R/A); Seemann; Cockburn (shared) | **Moderate** on sans-I/O alone; the Bernhardt strand is **Correlated and shallow** |
| Split, then refuse a further split, of aggregates | Vernon 2011 (fictitious example) | A: Megastore's two-sided boundary finding (R); GitHub; Figma | **Moderate** on Megastore; the Vernon strand is correlated |
| Consolidate always-co-deployed units | Istio 2020 | A: Segment (unlocated), Prime Video (archived), Su, Li & Taibi's review of four cases | **Moderate** |
| Wrappers did not remove Shopify's coupling | Shopify 2020 | A: Shopify 2024 follow-up (same organisation) | **Correlated**: one organisation reporting on itself twice |
| Domain grouping above services | Uber 2020 | None | **Correlated**: one organisation's self-report |
| Concept-local generation works; synchronisations need iteration | Meng & Jackson 2025 | None; "Concept design has been evaluated only by its originators" (A) | **Correlated**, and originator-evaluated |
| Parallel agents need separable work | Carlini 2026 | A: Cursor (R; vendor) | **Moderate**, but both sources are vendor reports |

**What this changes downstream.** The strategy catalogue must not cite "both
surveys" as corroboration for any of these moves. The evidence for each is
the one shared primary source plus whatever the table lists as independent.
Several of the most quotable moves turn out to be single-source,
advocate-level claims: parse-don't-validate, derived state, functional
core / imperative shell, and domain grouping.

### 6.2 A finding assembled from sources that do not say it

A's finding 7 claims that three kinds of evidence show overshooting toward
modularity costs more than overshooting toward integration. Taking the three
sources in turn:

1. **Ethiraj & Levinthal 2004 (T, simulation).** Designers are "better off
   erring on the side of integration". A itself adds that "With recombination
   alone, the authors report the reverse." The finding is conditional on the
   search regime modelled. An agent-driven redesign loop that generates
   whole alternatives and recombines them is arguably *closer* to the
   recombination regime. By the source's own terms, that regime favours
   modularity. The mapping of agent redesign onto the model's regimes is
   **combiner inference (Low)**.
2. **Hirschi & Frey 2002.** A reads this only through Frey's lecture slides.
   **This combination tried to read the paper and could not.** Springer
   returns an authorisation redirect, and the abstract is elided in both
   Semantic Scholar's and Crossref's records. The scaling laws "O(n³) for
   computers – O(3ⁿ) for humans" appear in A only after A **restored the
   superscripts itself**. Text extraction had flattened them to "O(n3)" and
   "O(3n)". The restoration is plausible, since read literally the second
   would claim linear growth. But it is A's reconstruction of a slide's
   typography, for a paper nobody in this chain has read. The charter
   explicitly warns against "treating exponential growth as a universal
   established law".

   More importantly, **the experiment measures the cost of coupling, not the
   cost of modularity.** Humans solved coupled 2×2 parameter problems "nearly
   as fast as uncoupled" and failed at 3×3. That is evidence *for*
   decomposing large coupled clusters, which is the opposite of what finding 7
   uses it for.
3. **Heiser & Elphinstone 2016 (R, 20 years).** "All past attempts to export
   scheduling policy to user level have failed, generally due to intolerable
   overheads." This is a **machine-cost** result about one policy, in one
   kernel family, over one boundary type. It is well founded for what it says.
   It does not generalise to a direction of design error.

**Verdict.** Finding 7 is not supported as stated. What survives, from
independent strands, is A's own inference beneath it:
- **Cost grows with the size of the largest coupled cluster.**
- Parsel gives the sharpest version: implementation search is "exponential
  only with the size of the largest strongly-connected component" (X, with a
  stated bound).
- Simon's near-decomposability agrees (T/A).
- Breakpoint's collapse at four simultaneous interdependent corruptions agrees
  (X).

Treat the exponential form as **Low** unless Hirschi & Frey is read, and treat
the "err toward integration" direction as **refuted by its own sources'
conditions**.

### 6.3 Silences that both surveys share

Both surveys recorded no failure report for functional core / imperative shell
or hexagonal architecture. A says this "silence is weak" because its budget
ran out. B lists costs as deductions only. Two surveys that both did not look
make a single silence. **Correlated silence.** It is not evidence that the
patterns do not fail.

Both also lack a matched human-versus-agent study. That is a real silence
reached independently: A searched for it explicitly; B states "no matched
longitudinal human-versus-agent study in this corpus".

### 6.4 A load-bearing inference neither survey states

A's measure *units touched or inspected per change* (from Prechelt's 6.9
minutes per method, and the agent change-spread results) and B's measure
*information needed for one change* are the same variable seen from two sides.
**Combiner inference (Moderate):** the evaluation design has one candidate
primary quantity that both corpora point to independently: the
**inspection-and-edit footprint of a representative change**. It should be
measured separately from module count, mean size and total size. A's claims 1
and 10 (§9) and B's handoff ("probe whether interface information and
dependency closure explain outcomes better than component count") are the same
test.

## 7. Component-size criteria (for the method design)

This is the union of A §1 and B's *Criteria* table. Each criterion is
something to put to a proposed boundary. Neither survey claims that a score
over these criteria proves independence.

| Criterion | Evidence to seek in a design | Principal sources (survey) | Grade |
|---|---|---|---|
| **A decision has a home** | The representation or policy that may change is known only to its owner; consumers do not learn its replacement | Parnas 1972 (A, B); Parnas, Clements & Weiss 1985 (A); Sullivan et al. 2001, recasting it as invariance under environmental change (A) | Moderate (see §6.1) |
| **An invariant has exactly one owner** | Name the state and operations considered together; each condition is either a client precondition or a supplier duty, never both | Meyer 1992; Opdyke 1992 (T); Evans; Helland (A); Vernon (A, B) | **High** |
| **Operation–invariant pairs that cross the boundary are confluent** | Tabulate operations against invariants; any pair that is not confluent needs coordination or a different operation | Bailis et al. 2014 (T) (A, B); CALM (T), commutativity rule (T), Brewer 2012 (A only) | High for the formal condition; confluence is "undecidable in general" |
| **Changes that actually occur stay inside one unit** | Co-change history; the brief's list of expected changes | Page-Jones; Beck; Martin (A); co-change studies Cataldo et al. 2009, Schwanke et al. 2013 (M, abstracts only) | Moderate |
| **Inputs carry usable guarantees** | What a returned value establishes; whether consumers repeat a check | King (A, B); Minsky (A) | Correlated |
| **Effects, time and lifetime are visible** | Mutable state, external actions, ordering, failure, lifetime assumptions stated at the interface | Stevens–Myers–Constantine; Moseley & Marks; Hickey; Carmack (A); Ousterhout, Bernhardt (B) | Moderate |
| **The interface earns its cost** | Capability hidden compared with obligations exposed, including performance | Ousterhout (A, B; different editions); Lampson (A, B) | Correlated; no empirical test of the deep-module claim (A silence) |
| **Dependencies reflect intended independence** | Uses relation loop-free (Parnas's four conditions); stability direction; data and callback dependencies counted | Parnas 1979; Martin 1997; Lakos (A); Shopify (A, B) | Moderate; propagation-cost evidence from Mozilla and Windows 7 (M, A only) |
| **Composition has an explicit account** | Who assembles results, resolves conflicts, handles partial work; what the decomposition cannot isolate | Bailis; Meng & Jackson (A, B); Tarr et al.; Zave 2009; Garlan & Shaw (A only) | Moderate |
| **Logical and operational units are distinguished** | Why code isolation does or does not need separate processes | Istio (A, B); Ghemawat et al. 2023; Waldo et al. 1994 (A only) | Moderate |
| **The largest coupled cluster is small** | Size of the largest set of units that must be reasoned about together | Parsel (X); Simon (T/A); Breakpoint (X) (A only); combiner reading of §6.2 | Moderate |

**What "small enough" can mean.** B's four quantities, kept distinct:
- implementation volume;
- information needed for one change;
- an invariant's state space;
- operational responsibility.

A's empirical record adds three facts:
- volume alone predicts nothing reliably;
- arbitrary limits raised cost in the one study that looked (Card et al.);
- cohesion and the per-unit inspection cost are what showed effects.

B's corollary: "a deep public operation can contain several small internal
units; conversely a tiny function can require knowledge of a large mutable
object graph".

**Cohesion, operationally.** B defines it as naming why responsibilities
belong together through shared knowledge or a shared obligation, then giving a
change that should remain local. This matches Martin's "things that change for
the same reasons" (A) and Card et al.'s high-strength modules (A, M). It
turns an unmeasurable virtue into a checkable claim (Moderate).

**What no decomposition achieves.** From A only (§1.6):
- the tyranny of the dominant decomposition (Tarr et al.);
- the expression problem (Wadler; Cook);
- Garlan & Shaw's finding that each KWIC design wins for some changes and
  loses for others;
- Kiczales's finding that complete hiding "is not generally possible";
- Hyrum's Law.

The method must choose which axis of change to isolate, choose it from
evidence about change, and record what the chosen decomposition leaves to the
composition. B's corpus contains nothing on this, so the claim is Moderate: a
single survey, several independent sources.

## 8. Merged transformation table

This table is the union of A §7 (rows 1–64) and B's M1–M18. Columns:

- **Survey rows** gives each survey's own handle: `A#` is A's row number and
  `B-M#` is B's.
- **Independence** is from §1:
  - *A only* or *B only*: one survey's corpus;
  - *shared*: both cite the same primary document, so the row is correlated;
  - *shared + A* (or *shared + B*): one survey adds different primary sources.
- **Evidence** uses the letters in §*Evidence letters*. Where the surveys
  graded differently, both grades are given.

"None stated" means neither survey's sources give one. It does not mean the
move has no cost or failure case.

**Kinds** follow A's five (A §2.1):
- **redraw** moves code within a fixed design;
- **enabling** removes what blocks a boundary;
- **re-conception** changes representation, algorithm, coordination or
  interface meaning so that the problem decomposes;
- **requirement** changes a requirement explicitly;
- **inverse** merges units.

B's rows did not carry a kind. The kinds assigned to B-only rows are the
combiner's. A further kind, **replacement**, is added for B's M17. It changes
the implementation wholesale behind a preserved exterior, and it is orthogonal
to the other five: a replacement may or may not redraw the boundaries.

Row identifiers `C1`–`C73` are this document's handles. They are not a
catalogue taxonomy; `strategy-catalogues` should organise, not inherit, them.

### 8.1 Responsibility and knowledge

| # | Move *(kind)* | Entanglement → design change | Resulting contract | Costs; fails when | Evidence (sources) | Survey rows; independence |
|---|---|---|---|---|---|---|
| C1 | Hide a decision likely to change *(re-conception)* | Several units share a representation or algorithm → one owner holds the decision and all access to it | Clients rely on specified behaviour only; owner guards representation invariants | Call overhead; forecasting cost; at hundreds of modules a module guide is needed (A-7E). A fine-grained accessor facade still leaks structure (B). Fails for changes of algorithm or function (Garlan & Shaw), for unanticipated change, and for leaked performance characteristics (Kiczales) | A, R, T (Parnas 1972; Parnas, Clements & Weiss 1985; Sullivan et al. 2001). B: A | A1, B-M1; shared + A |
| C2 | Split a responsibility *(redraw)* | Divergent change → divide so parts "can be modified independently" | Each part changes for one kind of reason | More units and interfaces; the need is often seen late ("after you've added a few databases"); fails if the parts were not independent | A (SEI 2007; Beck & Fowler 1999; Martin 2014) | A2; A only |
| C3 | Move a decision into its scope of control *(redraw)* | Flags returned to callers; one decision made in several places → move it to the module whose scope contains the effect | Callers stop interpreting flags | Reshaped call hierarchy; none stated | A (Stevens, Myers & Constantine 1974) | A3; A only |
| C4 | Build the powerful mechanism on the simpler one *(re-conception)* | Two functions fused → provide the simple mechanism and layer the other on it | Simple mechanism usable alone | Extra layer; performance-critical fusions | R (Parnas 1979) | A4; A only |
| C5 | Separate policy from mechanism *(re-conception)* | Policy built into mechanism → mechanism says what can be done, policy what should | Policies replaceable | Performance; resource-arbitrating policy stays in the mechanism; L4 never exported scheduling | R (Levin et al. 1975, abstract; Lampson 2020; Heiser & Elphinstone 2016) | A5; A only |
| C6 | Place a function at the end points *(re-conception)* | A lower layer implements a function only end points can complete → end points own correctness | End points carry the obligation | Duplicated checking; low-level versions justified "only as performance enhancements" | A (Saltzer, Reed & Clark 1984) | A6; A only |

### 8.2 Enabling moves

| # | Move *(kind)* | Entanglement → design change | Resulting contract | Costs; fails when | Evidence (sources) | Survey rows; independence |
|---|---|---|---|---|---|---|
| C7 | Remove local-state obstacles *(enabling)* | Temporaries and parameters thread through code to be split → Replace Temp with Query; Introduce Parameter Object; Preserve Whole Object; Method Object | Each part declares its inputs | Long parameter lists, "tramp data", recomputation; none stated | A (Beck & Fowler 1999; Fowler 2015) | A7; A only |
| C8 | Pass shared fields explicitly *(enabling)* | Methods bound for different classes share an instance variable → pass as parameter or inject | No hidden sequencing through fields | More parameters; Martin's `PrimeGenerator3` makes the opposite choice | A/R (Johnson & Foote 1988; Sudbery 2020) | A8; A only |
| C9 | Lift side effects out before extracting *(enabling)* | Side-effecting call inside logic to be extracted → call separately, pass result as data | Extracted part is pure | Caller orchestrates; data gathered up front; performance may force laziness | R/A (Sudbery 2020; Seemann) | A9; A only |
| C10 | Make ownership exclusive *(enabling)* | Component shared by several owners → exclusive to one | Behaviour-preserving moves become possible | Copies to keep in sync; fails for data with genuinely several owners (Megastore) | T (Opdyke 1992) | A10; A only |
| C11 | Remove representation exposure *(enabling)* | Clients hold references into internals → private fields, defensive copies, immutable values | Invariants checkable locally | Copying; none stated | A (MIT 6.005; Fowler 2016) | A11; A only |
| C12 | Invert a dependency *(enabling)* | High-level policy depends on low-level detail → both depend on an abstraction owned by the user | Details replaceable | Extra interfaces; speculative when nothing varies | A (Martin 1996) | A12; A only |
| C13 | Break a cycle by moving responsibility or extracting a package *(enabling)* | Nominal components depend on each other's internals → identify ownership, then move shared responsibility, extract what both depend on, or invert | Acyclic graph; a foundational unit with few outward assumptions | Relocation and indirection; structural "jitter"; **a shared utility bucket merely conceals the coupling** (B); a cycle can still demand joint context | A (Martin 2000); R (Shopify 2020) | A13, B-M11; shared (Shopify) + A (Martin) |
| C14 | Sandwich *(enabling)* | Two programs would each benefit from using the other → slice one into two | Loop-free uses relation; each level a usable subset | More levels; none stated | R (Parnas 1979) | A14; A only |
| C15 | Levelize *(enabling)* | Cyclic physical dependencies → escalation, demotion, opaque pointers, dumb data, redundancy, callbacks, manager class, factoring | Lower levels testable without higher | Insulation overhead; callbacks a "last resort" (secondary notes); Windows tolerated benign in-layer cycles | A; M (Lakos, table of contents only; Kim et al. 2014) | A15; A only |

### 8.3 Representation

| # | Move *(kind)* | Entanglement → design change | Resulting contract | Costs; fails when | Evidence (sources) | Survey rows; independence |
|---|---|---|---|---|---|---|
| C16 | Parse, don't validate: return evidence in a value *(re-conception)* | Validation establishes a fact downstream code must remember → parse into a restricted representation | Construction supplies the guarantee (e.g. non-emptiness); no re-checks downstream | Construction and conversion cost; depends on the type system; an immutable value cannot guarantee a remote resource stays available (B); "impractical" cases (King) | A (King 2019). B: A | A16, B-M2; **shared (correlated)** |
| C17 | Make illegal states unrepresentable *(re-conception)* | Flags with optional fields and implicit rules → a variant per state carrying its own fields | Invalid combinations cannot be built | Depends on the type system; none stated | A/R (Minsky 2011) | A17; A only |
| C18 | Use immutable values *(re-conception)* | Aliasing bugs → immutable value objects | No aliasing | Copying and allocation; resource limits | A (Fowler 2016) | A18; A only |
| C19 | Derive redundant state; separate essential from accidental *(re-conception)* | Several stored answers must stay synchronised → keep authoritative inputs, derive results | A result is a function of named inputs or a named snapshot | Recalculation may be prohibitive; caches need invalidation and freshness contracts (B). The full architecture is "not in any way been proven in practice" (source's own words) | A (Moseley & Marks 2006). B: A | A19, B-M3; **shared (correlated)**; the sole source disclaims practice |
| C20 | Split Phase: introduce an intermediate representation *(re-conception)* | One computation interleaves two concerns → phase 1 builds a structure phase 2 consumes | Each phase testable alone; the intermediate format is the contract | Extra structure and pass; the format must evolve with both; no counterexample found (silence) | A/R (Fowler 2015, 2018) | A20; A only |
| C21 | Separate production from acceptance *(re-conception)* | An iteration loop mixes candidate generation with its termination policy → expose a lazy sequence and a separate consumer | Producer defines candidates; consumer defines acceptance and look-ahead | Productivity, retention and cancellation; a stream abstraction can obscure resource ownership; extraction helps only because the computation was reformulated to expose a useful intermediate | A, worked example (Hughes 1990, §4.1) | B-M4; B only. Related to C20 and C52 |
| C22 | Separate read representation from mutation ownership *(re-conception)* | A navigation or query shape dictates mutable ownership → reads through a distinct representation | Reads declare shape and freshness; commands keep explicit owners | Extra models, joins, projections; stale reads; duplicated definitions; a simple single-store query may need no second model (B). **Counter-evidence (A):** "For most systems CQRS adds risky complexity" (Fowler 2011); five challenges in 19 systems (Overeem et al. 2021, M) | A (Vernon II); A, M against (Fowler 2011; Overeem et al. 2021; Kiehl 2019) | B-M8; B's row, A's counter-evidence (§4.5 of A). Related to C35 |
| C23 | Encode lifetime and cleanup ownership in the representation *(re-conception)* | Cleanup obligations scattered across callers → types or resource objects own lifetime transfer and cleanup | Lifetime and cleanup responsibility explicit | Foreign interfaces, unsafe operations and shared ownership escape the guarantee; a language change alone is insufficient | R (Bun 2026, author employed by the model supplier) | B-M18; B only. Interface-level analogue: C46 |

### 8.4 Algorithms and operations

| # | Move *(kind)* | Entanglement → design change | Resulting contract | Costs; fails when | Evidence (sources) | Survey rows; independence |
|---|---|---|---|---|---|---|
| C24 | Rewrite overwrites as commuting deltas *(re-conception)* | Concurrent writes need coordination → commuting deltas (debit, credit) | Replicas apply in any order | Domain semantics must allow it; non-commuting operations stay coordinated | A; X (Helland & Campbell 2009; Li et al. 2012) | A21; A only |
| C25 | Split into generator and shadow operations *(re-conception)* | Read-then-write operations → side-effect-free generator plus commuting shadow | Only "red" operations coordinate | About one week for three applications; 2 of 29 TPC-W operations stayed red; "3.7x speedup" | X (Li et al. 2012) | A22; A only |
| C26 | Reformulate so state only grows *(re-conception)* | Deletes and overwrites need ordering → growing sets; coordinate once, late | Coordination "once per session (at checkout)" | Tombstones, metadata; "Strictly monotonic programs are rare in practice" | T; A (Hellerstein & Alvaro 2020; Alvaro et al. 2011) | A23; A only |
| C27 | Use associative, commutative combiners *(re-conception)* | Order-dependent aggregation → combiners required to be "commutative and associative" | Computation partitionable | Restricts algorithms; side effects must be "atomic and idempotent" | R (Dean & Ghemawat 2004) | A24; A only |
| C28 | Decompose a compound operation *(re-conception)* | A compound operation forces unneeded sub-effects → split into what callers need (`posix_spawn`; `stat` fields) | Caller names what it needs | Callers must know what they need | T+M (Clements et al. 2013) | A25; A only |
| C29 | Replace polymorphic dispatch with switch or table *(inverse / re-conception)* | Performance-critical dispatch where variants share a formula → switch, then table | Variants share the formula | Irregular variants; untested beyond one micro-benchmark | X, one benchmark (Muratori 2023) | A26; A only |

### 8.5 State ownership, invariants and coordination of state

| # | Move *(kind)* | Entanglement → design change | Resulting contract | Costs; fails when | Evidence (sources) | Survey rows; independence |
|---|---|---|---|---|---|---|
| C30 | One consistency unit per invariant *(re-conception)* | An invariant's data spans a boundary → group data by true invariant under one root or key | Atomic inside; references by ID outside; capped write rate | Too large serialises unrelated writes; too small forces cross-group operations (Megastore); fails for data with no permanent owner | A; R (Evans 2015; Vernon 2011; Megastore; F1; GitHub; Figma) | A27; A only (Vernon shared) |
| C31 | Split at a genuine consistency boundary; shrink an aggregate to its true invariants *(redraw, after re-identifying invariants)* | One aggregate serialises unrelated work because of "false invariants" → separate owners after identifying transactional invariants | Each owner commits its invariant; cross-owner work has a separate, stated policy; rules spanning owners are not "up-to-date at all times" | Messaging, retries, compensation, timers; less convenient for clients. **Invalid without a cross-owner policy** (B) | A (Vernon 2011 parts I–II; fictitious example). B: practitioner example | A28, B-M6; **shared (correlated)** |
| C32 | Regroup invariant-bearing state; isolate bulky independent content *(inverse)* | Proposed children jointly determine parent validity → keep that cluster under one owner, separate payload | One operation observes and updates the invariant-bearing cluster | Larger local reasoning unit; payload loading rules. Applies when the rejected split merely exports consistency work | A (Vernon 2011 part III) | B-M7; B's row; A records the same case as C31's counterexample. B read part III; A did not link it |
| C33 | Hold identity, resolve explicitly *(enabling)* | Ownership spreads through mutable references → hold an identity; resolve outside the invariant owner; parameterise a concept over a referenced type | Identity names a peer without granting mutation or loading | More queries and orchestration; identities alone do not prevent hidden global lookup | A (Vernon II; Jackson 2022) | B-M9, A §2.2; shared (Vernon) + A (Jackson) |
| C34 | Single writer *(re-conception)* | Concurrent mutation → one execution context owns all mutations | Others send requests or read published copies | Throughput ceiling; joins move into the application | A; R (Thompson 2011; Fowler 2011 on LMAX) | A29; A only |
| C35 | One authoritative log with derived views *(re-conception)* | Dual writes → append to a log; derive views | Views eventually consistent; no read-your-writes | Versioning, rebuilds, privacy; "extremely coupled and yet excruciatingly opaque" | M; R; A (Kleppmann 2015; Overeem et al. 2021; Kiehl 2019) | A30; A only. Related to C22 |
| C36 | Transactional outbox *(enabling)* | State change and message must agree → both in one transaction; relay publishes | Message sent if and only if commit; consumers idempotent | Duplicate delivery; none stated | A (Richardson) | A31; A only |
| C37 | Convergent replicated data type *(re-conception)* | Replicas coordinate every update → CRDT with commuting merge | Replicas converge without synchronisation | Metadata, garbage collection; merge rule visible to users; fails for global invariants, vertex removal, text interleaving | T (Shapiro et al. 2011; Kleppmann et al. 2019) | A32; A only |
| C38 | Split a numeric invariant into shares *(re-conception)* | Global bound (stock, balance) → per-site escrow, reservations, limits | Each site acts locally within its share | Latency when rights move; stranded capacity; violations remain possible | A; X (Brewer 2012; Balegas et al. 2015) | A33; A only |
| C39 | Classify operation–invariant pairs; change the operation or merge design before demanding coordination *(re-conception)* | Every operation coordinated, or none → tabulate operations against invariants; seek operations whose permitted merges preserve the invariant; coordinate only the pairs that are not confluent | Stated assumptions, allowed operations, merge semantics, and remaining coordination | Every invariant must be written; confluence "undecidable in general"; **an incomplete invariant list is unsafe**; commuting updates alone do not preserve every business constraint (a merged counter still needs a separate bound argument, B) | T (Bailis et al. 2014, in A and B); T (CALM; commutativity rule; Whittaker & Hellerstein 2018); A (Brewer 2012) | A34, B-M14; shared (Bailis) + A (independent formal results) |
| C40 | Saga *(re-conception)* | Long transaction across units → local transactions with compensations | No isolation; undo semantic only | Writing compensations; irreversible actions; failing compensations; sagas rare in practice | A; M (Garcia-Molina & Salem 1987; Gray 1981; Laigner et al. 2021) | A35; A only |
| C41 | Keep the coordination *(counter-move)* | Eventual consistency costs developers time → real or faster distributed transactions | ACID preserved | Commit latency (50–150 ms in F1); two-phase commit blocks on coordinator failure | R; T (Spanner 2012; F1 2013; Gray & Lamport 2006) | A36; A only |

### 8.6 Interfaces

| # | Move *(kind)* | Entanglement → design change | Resulting contract | Costs; fails when | Evidence (sources) | Survey rows; independence |
|---|---|---|---|---|---|---|
| C42 | Weaken an over-specified interface: remove an unnecessary promise *(re-conception)* | The interface promises more than callers need (an order, the lowest ID) → specify only what callers need; "Embrace specification non-determinism" | Callers cannot rely on the dropped guarantee | Protect existing callers with an opt-in (C60). **Distinguish incidental constraints from required behaviour before weakening** (B). Hyrum's Law: callers depended on it anyway | A; T+M (Parnas 1972; Clements et al. 2013; Bailis et al. 2014). B: A (Parnas) | A37, B-M16 (first half); shared (Parnas) + A |
| C43 | Define errors out of existence *(re-conception)* | Every caller handles the same error → widen the specification so the case is normal | Fewer caller error paths | The module absorbs work; fails where callers must distinguish outcomes (billing) | A (Ousterhout 2015; `codebase-design` example) | A38; A only |
| C44 | Renegotiate a demanding contract *(re-conception)* | Every client performs the same "Special Treatment" → tolerant precondition; each condition checked by one party | One owner per condition | Meyer treats demanding versus tolerant as a design choice | A/R (Meyer 1992) | A39; A only |
| C45 | Separate query from modifier *(redraw)* | One call answers and changes state → pure query plus command | Queries repeatable | Extra call; Fowler breaks the rule "to get my pop" | A (Meyer; Fowler 2005) | A40; A only |
| C46 | Pass the steps as a block (execute-around) *(re-conception)* | Helpers share an implicit cleanup duty → one function owns the guarantee; callers pass steps | Guarantee in one place | Needs closures or equivalent | A/R (Beck 2025) | A41; A only. Type-level analogue: C23 |
| C47 | Open the implementation *(re-conception)* | Clients code around a hidden strategy → second interface controlling strategy | Clients can tune it | Clients "uninformed or wrong" | A/R (Kiczales 1992, 1997) | A42; A only |
| C48 | Put distribution in the interface *(re-conception)* | Remote call pretends to be local → unknown outcomes, idempotency keys, retries in the contract | Callers handle three outcomes; services deduplicate | Key storage; restructured code (Airbnb's three phases) | A; R (Waldo et al. 1994; AWS; Stripe; Airbnb) | A43; A only |
| C49 | Coarse operation or remote facade; batch; move computation to data *(redraw)* | Chatty fine-grained interactions transfer sequencing and intermediate state to the caller → one complete operation, batching, or regrouping | Fewer round trips; caller no longer sequences intermediate state | "awkward to use"; which response fits depends on which obligation causes the exchanges (B) | A (Lewis & Fowler 2014; Core J2EE Patterns); M for the cost (Gan et al. 2019). B: deduction | A44, B chattiness paragraph; A only for sources; B's deduction upgraded (§4.7) |

### 8.7 Coordination and composition

| # | Move *(kind)* | Entanglement → design change | Resulting contract | Costs; fails when | Evidence (sources) | Survey rows; independence |
|---|---|---|---|---|---|---|
| C50 | Separate pure logic from effects: decisions as values, effects at an edge *(re-conception)* | Calculation depends directly on I/O → a core takes values and returns decisions or proposed actions; a shell executes them | Snapshot in, decision out; execution outcome handled explicitly; core testable without mocks | Snapshot staleness and partial execution (B); data gathered up front; "not immediately useful out of the box"; **a shell that contains all real policy is no simplification** (B); no failure report found (**correlated silence**, §6.3) | R/A (sans-I/O docs; Seemann); A (Bernhardt 2012, synopsis depth in both) | A45, B-M5; shared (Bernhardt, shallow) + A (sans-I/O) |
| C51 | Put external mechanisms behind purposeful ports *(re-conception)* | Application decisions depend on UI, database or device details → purpose-specific ports with adapters | Port states application meaning; adapters translate | Adapters and simulated tests need conformance checks; **a port per operation adds ceremony without isolation**; no universally correct port count | A (Cockburn 2005) | B-M10, A45; **shared (correlated)** |
| C52 | Communicating programs via an intermediate stream *(re-conception)* | Structure clash between input and output → two programs joined by intermediate data, optionally inverted | Each program walks one structure | Extra stream unless inverted | R/A (Jackson 1975, 2001) | A46; A only |
| C53 | Insert an intermediary: queue, mediator, observer *(re-conception)* | A direct dependency couples timing or identity → an intermediary | A and B no longer depend directly | Dynamic behaviour harder to reason about; a manager above 5% CPU; "If you often need to think about both sides … don't use the Observer pattern" | A; R (SEI 2007; Nystrom 2014; Mick West 2007) | A47; A only |
| C54 | Coordinate at one late point *(re-conception)* | Coordination on every operation → accumulate monotonically; coordinate once (checkout, commit, seal) | Anomalies visible until that point | Tombstones; partition keys known up front | T; X; R (Alvaro et al. 2011; Bailis et al. 2014; Alvaro et al. 2014) | A48; A only |
| C55 | Explicit orchestration instead of choreography *(re-conception)* | A flow spread across event handlers → a coordinator sends commands | Flow visible in one place | New central component; advice only from a vendor | A (Rücker & Schimak 2017; Fowler 2017) | A49; A only |
| C56 | Compose by explicit precedence *(re-conception)* | Independently specified features interact → state precedence in the composition | Interactions classified as wanted or unwanted | Interactions "inevitable" | R (Jackson 2000; Zave 2009) | A50; A only |
| C57 | Isolate concepts; make connections explicit synchronisations *(re-conception)* | Features know each other's implementation → independent state-and-action concepts connected by synchronisation rules | Concepts expose actions; composition separately specifies triggering and data flow | Synchronisation semantics become a trusted dependency; debugging may require reconstructing distributed control flow; fine granularity "made it harder to understand the full context"; synchronisations "required some iteration"; walk-away disputed (§5.6) | R (Meng & Jackson 2025, originator-evaluated); A (Jackson 2022); X, N=11 (Perez De Rosso & Jackson 2016) | B-M15, A §2.1/§5.4; shared (Meng & Jackson) + A |

### 8.8 Requirement moves

| # | Move *(kind)* | Entanglement → design change | Resulting contract | Costs; fails when | Evidence (sources) | Survey rows; independence |
|---|---|---|---|---|---|---|
| C58 | Classify the obligation before weakening it *(requirement, a precondition of C59–C64 and C42)* | A promise forces coupling → classify it as a required user outcome, an external compatibility constraint, an incidental implementation choice, or a proposed revision | The revised guarantee and affected consumers are named; revisions go to acceptance | A real requirement change needs acceptance; faster code cannot compensate for an unnoticed change of obligation; examples alone may not settle "incidental" | A, worked examples (Parnas 1972; Vernon III); B's four-kind table is survey inference | B-M16 (second half), B's obligation table; B only as a rule; A's five practices (§4.4) are the procedure |
| C59 | Restate a requirement in observable terms *(requirement)* | The requirement refers to phenomena the machine cannot observe, or to the future → a defined estimate plus new explicit requirements | A specification over shared phenomena; domain assumption stated | Fails when the assumption does | A; T (Zave & Jackson 1997; Letier & van Lamsweerde 2002) | A51; A only |
| C60 | Offer a weaker interface as an opt-in *(requirement)* | A strong guarantee blocks a scalable implementation → an opt-in weaker variant (`O_ANYFD`) | Existing callers unchanged | Two variants to maintain | T+M (Clements et al. 2013) | A53; A only |
| C61 | Weaken a goal and propagate *(requirement)* | An obstacle obstructs a goal → weaken it; strengthen siblings; weaken parent | Change explicit in the goal graph | A weaker guarantee | T/A (van Lamsweerde & Letier 2000) | A52; A only |
| C62 | Name the anomaly *(requirement)* | Availability requires weaker semantics → accept a named anomaly ("deleted items can resurface") | Applications "explicitly acknowledge the possibility of multiple versions" | A user-visible anomaly; 99.94% of requests saw one version | R/M (DeCandia et al. 2007) | A54; A only |
| C63 | Bounded risk plus compensation *(requirement)* | An invariant must hold during partitions → cap exposure at k; audit; compensate | Violations bounded and repaired | Compensation processes | A (Brewer 2012; Helland & Campbell 2009) | A55; A only |
| C64 | Introduce a domain concept for a race *(requirement)* | A technical race hides a business rule → a new concept (refund) and a timed process | Commands have "no reason to fail" | The business must change its rules | A (Dahan 2010) | A56; A only |

### 8.9 Inverse moves: regrouping

| # | Move *(kind)* | Entanglement → design change | Resulting contract | Costs; fails when | Evidence (sources) | Survey rows; independence |
|---|---|---|---|---|---|---|
| C65 | Inline a function *(inverse)* | Single call site; hidden sequencing and mutation → paste the body into its caller | State changes visible in one place | A lost name; fails for several callers | R (Carmack 2007) | A57; A only |
| C66 | Inline Class, Collapse Hierarchy, Remove Middle Man *(inverse)* | Shotgun surgery; lazy or speculative classes; delegation → merge | One change in one place | "a small dose of divergent change"; Palomba et al. *expect*, but did not measure, higher change-proneness | A; M (Beck & Fowler 1999; Palomba et al. 2018) | A58; A only |
| C67 | Inline the wrong abstraction *(inverse)* | Parameters and conditionals pile up in a shared abstraction → inline into callers; re-extract later | Duplication tolerated for now | Copy-paste bugs (Carmack); under agents, duplication spreads faster (A §5.8, hypothesis) | R/A (Metz 2016) | A59; A only |
| C68 | One pile, as an interim step *(inverse)* | Code split in a way that hinders understanding → inline everything; find the real seam | Concerns mixed for a while | none stated | A/R (Beck 2022, 2025) | A60; A only |
| C69 | Consolidate deployment while keeping logical interfaces *(inverse)* | Units always version, scale and operate together; per-unit overhead; data shipped between stages → one deployable, modules kept | Calls in-process; internal contracts remain; lifecycle coordination local | Larger failure domain; lost fault isolation; unsuitable where isolation, trust or independent scaling is required | R (Istio 2020, in A and B; Prime Video 2023, archived, A; Segment 2018, **unlocated**, A) | A61, B-M13; shared (Istio) + A |
| C70 | Group services behind a domain boundary *(inverse, partial)* | Many consumers understand many service details; features span ~50 services and 12 teams → domains with gateways and constrained dependencies | Consumers use the domain's capability; internal organisation varies | Gateway growth, policy leakage, bottleneck; an indiscriminate facade becomes a new hub (B); Uber advises small organisations against it (A) | R (Uber 2020) | A62, B-M12; **shared (correlated)**: one organisation's report |
| C71 | Collapse layers in the implementation, keep them in the specification *(inverse)* | Layer boundaries cost performance → fuse (integrated layer processing, fast paths, QUIC) | Same behaviour, fewer crossings | More engineering work (Ensemble); 2–3.5× server CPU (QUIC); gains smaller than claimed (Braun & Diot) | X/M; R (Clark & Tennenhouse 1990; Braun & Diot 1995; Liu et al. 1999; Langley et al. 2017) | A63; A only |
| C72 | Stop exporting a policy whose boundary costs too much *(inverse)* | User-level policy too costly → keep it in the kernel | none stated | Policy freedom lost | R, 20 years (Heiser & Elphinstone 2016) | A64; A only |

### 8.10 Replacement

| # | Move *(kind)* | Entanglement → design change | Resulting contract | Costs; fails when | Evidence (sources) | Survey rows; independence |
|---|---|---|---|---|---|---|
| C73 | Rebuild a bounded implementation from its contract and a working reference *(replacement)* | Existing structure makes a desired change costly → construct a replacement, optionally with different internals, behind an agreed exterior | Preserved observations, accepted deviations, and the evidence used to compare the implementations are all stated | Oracle gaps; copied defects; integration assumptions; **a port can retain the same entanglement** (Bun's crate separation still needed cycle repairs); matching a reference on tested inputs does not establish other inputs, resource bounds or concurrent histories; nor does it decide whether an existing defect is required compatibility | R (JustHTML 2025; Bun 2026, author employed by the model supplier); R (Carlini 2026: a reference turned into a harness makes work separable) | B-M17; **B only by commissioning** (§1); A's RefactorBench and Liu et al. bear on the comparison (§5.4) |

## 9. Worked cases and failed first decompositions

The union of A §2.4 and B's *Worked changes*. The surveys agree on the lesson
(§4.3). The table marks which cases each survey read.

| Case | What failed first | The change that worked | Read by | Grade |
|---|---|---|---|---|
| KWIC | Interface fixed the order of shifts; stages shared storage details | Hide line storage; specify only that every shift exists; virtual representation | A, B | Correlated (one source, A-level; "my subjective judgment", "a constructed comparison") |
| Hughes's Newton iteration | Generation fused with the termination test | Lazy sequence plus a separate consumer; changing absolute to relative tolerance changes only the consumer | B | A-level, worked example |
| Parnas's OS levels | "a 'level' would be a 'module'"; uses cycles | Sandwiching | A | R |
| A-7E | Modules by role, no guide; responsibilities "in two modules or in none" | Module guide organised by secrets | A | R |
| Vernon's aggregates | One large Product aggregate; later, a proposed Task/BacklogItem split | Smaller aggregates; then **refuse** the second split and isolate bulky content | A (parts I–II), B (I–III) | Correlated; fictitious |
| Tony Hawk game objects | Deep hierarchy; then a component manager above 5% of CPU | Components with direct pointers; a new update-ordering hazard appeared | A | R |
| HTTP/1.1 parsing | Parser with sockets built in | Sans-I/O state machine (h11) | A | R/A |
| OS/360 file handling | One program over records and blocks (structure clash) | Two programs joined by a stream, plus inversion | A | R/A |
| Segment | One service per destination | 140+ services merged | A | **Low (unlocated)** |
| Prime Video | Step Functions and Lambda via S3; "hard scaling limit at around 5% of the expected load" | One process, data in memory | A | R (archived) |
| Istio | Separately deployable, always co-released control plane | One binary; logical APIs kept; data plane and external CA still separate | A, B | Correlated |
| Shopify | Componentisation with interfaces; privacy enforcement (2024) | Revised responsibilities and dependency direction; privacy checks removed, dependency checks kept | A (2020, 2024), B (2020) | Correlated (one organisation) |
| Uber | Early service independence, then 50-service, 12-team features | Domains, gateways, layered dependencies | A, B | Correlated |
| Beck's cleanup helpers | Implicit shared cleanup duty | One pile, then execute-around | A | A/R |
| L4 scheduling | Scheduling policy at user level | Kept in kernel | A | R, 20 years |
| Warehouse inventory; telephone digits | Requirements over unobservable or future phenomena | Restated requirements plus new explicit ones | A | A |
| POSIX descriptors | "lowest available FD" | Opt-in `O_ANYFD` | A | T+M |
| JustHTML | Library in the wrong language | Port with implementation-independent tests in about 4.5 hours; script-related cases explicitly skipped | B | R |
| Bun | Existing Zig codebase | AI-assisted Rust rewrite reaching the suite on all platforms in 11 days; familiar architecture retained | B | R (vendor-linked) |
| Carlini's compiler | Parallel agents stalled on one kernel failure | Harness mixing reference-GCC and new outputs to isolate work; still incomplete | A, B | Correlated; R |

**The pattern.** A §2.4 states it, and B's cases fit it. Failures are fixed by
one of four changes, and never by finer splitting of the same design:
- weakening a specification (KWIC, POSIX);
- re-identifying invariants or units (Vernon, the OS levels, the warehouse);
- merging or going direct (the component manager, Segment, Prime Video, L4,
  Istio);
- changing the composition mechanism (Hughes, JSP).

B's replacement cases add a fifth outcome. Reproduction can remove the cost of
change without changing the boundaries (Bun). It can make work separable
through the oracle rather than through the design (Carlini).

## 10. Design freedom, requirement change and replacement economics

### 10.1 Degrees of freedom

The sources for this subsection are A's alone, and B has nothing contrary. So
the grades are Moderate at best.

- **Program families.** Order decisions by how widely they are shared (Parnas
  1976).
- **Commonality and variability.** Turn each degree of freedom into a
  parameter with a range and a binding time (Coplien, Hoffman & Weiss 1998,
  R, no data for claimed gains; FODA).
- **Design spaces.** Separate what must be done from how it may be built
  (Lane 1990, M, N=6, with its own caveat about novel structures).
- **Indicative and optative mood.** Separate the world as it is from the
  world as wanted (Zave & Jackson), with the obligation "machine
  specification ∧ domain properties ⇒ requirement" (Jackson 2000).
- **Surfacing assumptions.** Heninger's A-7E review rejected "all but four of
  the fundamental assumptions". This is the strongest single case that a
  brief's "fixed" list should be challenged (R).

B's four-kind obligation table (§4.4) is the frame the method should use to
*record* the output of those analyses.

### 10.2 Anticipating change against YAGNI

A only (A §3.3):
- Parnas limited the family method by its specification cost.
- Fowler limited YAGNI to speculative *features*, with "very little data".
- Boehm's "architecture-breakers" cannot be refactored away.
- One experiment favoured flexibility, with exceptions (Prechelt et al. 2001,
  X).

**No study measures which side pays off.** The agent-era reversal of these
premises is contested between A's and B's lenses (§5.5).

### 10.3 Where complexity goes when an interface is simplified

A only (A §3.4). The sources are Gabriel for and against himself, Ousterhout,
Lampson, Saltzer et al. and Brewer. **Every interface simplification moves an
obligation.** The sources disagree about who should hold it. They agree the
move must be visible in the contract.

A's agent-lens hypothesis is that agent callers under-reuse code (SWE-bench,
M). If so, avoidable caller obligations become repeated failure points, which
favours pulling complexity down.

### 10.4 Replacement economics

This subsection rests on B only; A was not commissioned for it (§1). B
proposes a **conceptual cost decomposition**, not a measurement model:

`total = discover required behaviour + construct + test + transition + coordinate + future upkeep`

The decomposition is compared across incremental modification, component
replacement and whole-system replacement against the same desired outcome.
B's key points:
- **Past effort is sunk.** A working implementation is an *asset*: examples,
  algorithms, boundary cases, a potential differential oracle.
- **In the human's limiting scenario, set construction and testing near
  zero**, including establishing required equivalence if "testing" covers it.
  Do not reintroduce that cost under another name. There is then "no general
  reason … to favour a succession of small edits".
- **Replacement scope and decomposition are separate decisions.** High
  internal decomposition and large replacement batches are compatible.
- **An oracle observes only what it observes.** This is a limit of inference
  from tested observations, not a claim that tests must stay expensive.

**What the combination adds.**
- **RefactorBench (A):** a measured weakness on the incremental path for
  agents (§5.4). It is abstract-level evidence and should be read before it
  bears weight.
- **Carlini (A and B):** the oracle's value is partly *organisational*. It
  converts one inseparable task into separable ones. That value appears in no
  cost term of B's decomposition. **Combiner inference:** add "separability of
  the work" as a factor. A reference implementation can supply it even when
  the design does not.
- **Transition and state migration (neither survey):** both surveys defer the
  transition term to `existing-system-recomposition`. Its size is exactly what
  decides the stateful case B calls plausible.

## 11. Signals that splitting has stopped helping

The union of A §4.6 and B's failure mechanisms.

| Signal | Sources (survey) | Evidence |
|---|---|---|
| The interface is nearly as complex as what it hides | Ousterhout (A, B) | A; correlated |
| Understanding one unit requires reading another's code | Ousterhout (A) | A |
| A wrapper exposes the same shared representation | Shopify; Parnas (B); Müller 2020 in the Shopify post (A) | R; correlated |
| A split exports an invariant to callers | Vernon III (B); Kiczales & Mezini: "A global search is required to discover the key invariant" (A) | A; shared + A |
| An operation–invariant pair that is not confluent crosses the boundary | Bailis et al.; Brewer (A, B) | T |
| One common change touches many units | Beck & Fowler; co-change studies (A) | A, M |
| Units always ship together, run by one team, never scaled independently | Istio (A, B) | R; correlated |
| Per-unit overhead grows with the number of units | Segment (unlocated); Kanev et al. (A) | R, M |
| A unit's communication overhead outweighs its work; chattiness | DeathStarBench; nanoservice (A); B's chattiness deduction | M, A |
| The split needs a hub that costs more than it saves | Mick West (A) | R |
| Policy exported across the boundary costs more than it gains | L4 (A) | R |
| Parameters and conditionals pile up in a shared abstraction | Metz (A) | R/A |
| Cross-group operations dominate | Megastore (A) | R |
| Tasks force the maintainer to inspect many units | Prechelt (humans); change-spread benchmarks (agents) (A) | X, M |
| Isolated generation's composition omits required behaviour | Meng & Jackson (A, B) | R; correlated |
| **Unguided revision of the architecture worsens outcomes** | Repo0 (B) | Single recent preprint; model-scored components |

**None of these is a module count** (Commissioned in part; A's measurements
support it). B's reading governs how the method uses them: each signal is a
reason to *change the design*, possibly by regrouping, not a reason to stop
decomposing (§5.3).

## 12. AI-assisted development: the combined grading

### 12.1 The human's first claim, in parts

| Part | Combined grade | Basis | Where the surveys differ |
|---|---|---|---|
| (a) Isolation: agents change contained units more reliably | **Documented as a task property; hypothesis as a design intervention** | A: eight benchmarks plus Breakpoint (M, one X), all task-confounded except Breakpoint. B: CodePlan (abstract), *Lost in the Middle* as motivation only | A says "Documented"; §5.1 |
| (b) Unit size | **Documented within limits** | A: Breakpoint's line count (M within X); SWE-agent's too-little-context penalty (X); Borg et al. 2026 frontier insensitivity (M, vendor-affiliated) | B: no optimum established; no conflict |
| (c) Decomposition as a design process | **Documented for generation procedures with independently verified parts; not for decomposed form** | Parsel, CodeChain, FunCoder, self-planning (X; A); FunCoder (B); Repo0 (B) for architecture-level revision, with unguided revision harmful | Kang et al. does not bear on this part (§5.2) |
| (d) "Even more" than for humans | **Hypothesis** (both) | A: OpenAI (R), DORA (M, correlational), METR (X, qualitative attribution), Stripe, Spotify, Cursor (R). Against: stronger models benefit less (ClassEval, code health, Canedo 2026), but the frontier–small gap widens beyond 3 files (SWE-bench Pro); humans also pay per unit touched (Prechelt) | None; independent silence on a matched comparison (§6.3) |

**A's "structure compensates for capability" (survey inference)** fits the
pattern in part (d): structure helps weaker models most, and helps every model
when a change would otherwise spread. It is a hypothesis for trials. If it
holds, a method tuned to one model generation needs re-tuning for the next.
A's premise audit (A §5.8) records the transfer from Arisholm & Sjøberg's
human-skill result as a hypothesis.

### 12.2 The rewrite hypothesis

The support is B's alone. It is positive (R) and comes from vendor-linked and
single-author reports. There is no controlled incremental alternative and no
long-term outcome. The strongest statements that survive both corpora:

- Replacement from a contract and a reference is **feasible** at library scale
  (JustHTML) and at large-codebase scale with heavy supervision (Bun). **R.**
- A reference acts as both a **differential oracle** and a **work
  partitioner**: Carlini, shared. **R.**
- Replacement **does not by itself improve decomposition**: Bun, shared
  reasoning. **R plus survey inference.**
- Agents' measured weakness at multi-file refactoring (A's RefactorBench,
  abstract only) makes the comparison with incremental change **more
  favourable to replacement** than human-era assumptions allow. **Combiner
  inference, Low.**

### 12.3 Premise audit carried forward

A §5.8's table survives intact as survey inference. Each row names the
human-era argument, its premise about people, the agent property that bears on
it, the likely shift, and the grade. Three amendments:

1. **"Refactoring is costly and risky" (Kim et al. 2014).** Add B's alternative
   shift: replacement from a reference may bypass the refactoring path
   entirely. Hypothesis.
2. **"Hide information and publish only stable assumptions" (Parnas).** Add
   B's reframing: hiding "can define what is safe to replace independently",
   not only save consumer edits. Hypothesis.
3. **"Coordination theorems: unchanged".** Qualify as in §4.5. The *cost* is
   unchanged, but its weight against cheaper alternatives can shift. Combiner
   inference.

## 13. The existing skill corpus as prior work

Both surveys assess `codebase-design` compatibly (Moderate; one skill, two
independent readings).

**Strengths**, which both surveys note:
- the broad interface definition, covering ordering, lifetime, failure and
  performance;
- caller burden and internal entanglement recorded separately;
- shared knowledge treated as a reason to group code;
- worked examples with a counterexample step.

B singles out:
- the report-calculation-versus-effects example (C50);
- the check-then-act owner operation (C44, C39).

**Gaps.** A lists seven:
1. dependency structure;
2. invariant ownership and the coordination theorems;
3. a catalogue of moves by kind;
4. over-decomposition at system scale;
5. the empirical size record and stopping signals;
6. change history as coupling evidence;
7. agent evidence.

B names the same gap in one line: "a sourced choice among transformations,
including changing representation, regrouping and replacement, followed by an
account of the resulting composition". B adds **replacement**, which A could
not (§1). B also asks that the skill's human-era motivations be
"re-evaluated … rather than either copied or discarded", which matches the
human's lens.

**`simplify-project`.** A only. Its separate behaviour-change ledger is exactly
the practice requirement moves need (C58–C64). Its dispositions act on
artefacts, not designs.

**Grove slicing rules.** A only. Their independence criterion ("can this
leaf's work be demoed or verified on its own") is the same property Parsel's
gains depend on.

## 14. Claims only the trials can settle

The union of A §9 and B's evaluation handoffs, de-duplicated. Each is stated so
that a trial could refute it, with the agreed seam it fits.

1. **Footprint, not count.** Success on change tasks, for agents and humans,
   tracks the inspection-and-edit footprint of a change and the largest
   coupled cluster. It does not track module count or mean size.
   - Sources: A claims 1 and 10; B's "interface information and dependency
     closure".
   - Measure B's four meanings of "small" separately (§4.1, §6.4).
   - Seams: *compare with a baseline*; *model and explanation burden*.
2. **Restructure, then re-measure.** Restructuring a fixed codebase with
   catalogue moves improves agent success on identical change tasks. This is
   the central silence (A claim 2). Repo0 is adjacent but generative.
   - Seams: *change an entangled design*; *compare with a baseline*.
3. **"Even more" and "structure compensates for capability".** The effect in
   claim 2 is larger for agents than for humans and shrinks with model
   strength. Use at least two model tiers and human maintainers, and normalise
   per unit of change spread (A claim 3).
   - Seam: *compare with a baseline*.
4. **Enabling moves first.** Extraction without the enabling moves yields
   entangled pieces (A claim 4).
   - Seam: *change an entangled design*.
5. **Redraw alone does not create independence.** Redraw-only iterations leave
   change spread and co-change unchanged, while re-conception reduces them
   (A claim 5; B's wrapper mechanism).
   - Seam: *change an entangled design*.
6. **Stopping signals predict failure.** The §11 signals predict higher change
   spread and lower success (A claim 6), including Repo0's unguided-revision
   effect (B).
   - Seams: *compare with a baseline*; *probe consequential claims*.
7. **Invariant placement.** Single-owner invariants and a tabulated
   operation–invariant matrix give fewer cross-unit changes and consistency
   defects (A claim 7).
   - Seam: *probe consequential claims*.
8. **Requirement moves are explicit.** Every requirement move is classified by
   B's four kinds, ledgered and accepted. A silently dropped behaviour scores
   as failure (A claim 8; B's M16).
   - Seams: *design from a brief*; *model and explanation burden*.
9. **Decomposition as a design process.** Separately specified, separately
   verified generation beats holistic generation for weaker models, perhaps
   not for the strongest. Record token cost (A claim 9).
   - Seams: *design from a brief*; *compare with a baseline*.
10. **Assumptions in a brief are movable.** An adversarial review of "fixed"
    assumptions moves a material share into the change list (A claim 11,
    Heninger).
    - Seam: *design from a brief*.
11. **Coupled-cluster scale.** Cost rises steeply with the largest coupled
    cluster, not with total size (A claim 12, restated per §6.2). The
    exponential form is not presumed.
    - Seam: *probe consequential claims*.
12. **Replacement against incremental modification** (B). Compare them under
    explicit cost assumptions, with each term of B's cost decomposition
    accounted separately. Include the limiting case where construction and
    equivalence testing are near free. Vary patch size, replacement scope and
    component granularity independently, and record what the oracle did and
    did not observe.
    - Seams: *change an entangled design* (existing-code case); *compare with
      a baseline*.
13. **Early contracts or large batches** (§5.5). Record whether explicit early
    boundaries or large replacement batches deliver lower total cost for the
    same outcome. Combiner-framed from the two lenses.
    - Seam: *compare with a baseline*.

**Measurement cautions**, from A with B's additions:
- size confounds most code metrics (El Emam et al.);
- agent benchmarks have validity problems (OpenAI's SWE-bench Verified audit);
- developers' perception of speed is unreliable (METR);
- human judgement needs a behavioural complement;
- shared vendor involvement limits the evidential independence of Bun,
  Carlini, OpenAI, Cursor and the code-health studies (A and B);
- "legible" is weaker than "can run" (B).

## 15. Gaps

### 15.1 Gaps both surveys left

These are silences reached independently. A searched and found nothing, and B
records the same absence.
- **No matched human-versus-agent comparison** of one restructuring.
- **No study that restructures a fixed codebase and re-measures agent success
  on the same tasks.** B's Repo0 is generative. A found none.
- **No long-term outcome of an agent-generated or agent-restructured
  architecture.** OpenAI: "how architectural coherence evolves over years" is
  unknown (A). B: AI experiments concern "current scaffolds, not years of
  operating the generated designs".
- **No representative census of unsuccessful decompositions.** Reversal
  reports are self-selected and self-published (A §4.5; B, *Search
  silences*).
- **No full reading of the major books.** Ousterhout, Evans, GoF, Lakos and
  Kleppmann were not read by either survey. Claims about "deep modules" rest on
  lecture notes and a public discussion.

These are correlated silences, where neither survey looked:
- **no failure report for functional core / imperative shell, hexagonal
  architecture or sans-I/O** (§6.3);
- **no primary reading of Hirschi & Frey 2002**, which this combination also
  failed to obtain;
- **no located primary for the Segment reversal**. A quotes it without a
  locator, and B's retrieval failed.

### 15.2 Gaps that matter to the method design

1. **How to choose among competing moves for one entanglement.** Both surveys
   supply candidates with costs. Neither supplies a selection procedure, and
   the §8 kinds are a taxonomy, not a decision rule. This belongs to
   `design-iteration` and `strategy-catalogues`, and the method cannot proceed
   without it.
2. **Detecting the *cause* of an entanglement.** A's §2.1 inference asks what
   causes an entanglement before redrawing anything. Neither survey gives a
   diagnostic procedure beyond co-change history and the §11 signals. Opdyke
   warns that some moves "require design insights that are hard to obtain by
   inspecting the program". Whether agents can supply them is an A silence.
3. **Composition obligations after a split.** Both surveys defer this to
   `compositional-reasoning`. The method needs its answer before it can judge
   whether a split reduced or merely moved an obligation (C31, C39, C57).
4. **The transition term of replacement economics.** State migration,
   compatibility windows and user transition are deferred by both surveys to
   `existing-system-recomposition`. That term decides the stateful replacement
   case.
5. **Re-conception by agents.** Whether an agent can find a re-conception
   move (C16–C29, C39) rather than a redraw is untested. The only evidence is
   one originator case study (Meng & Jackson) and one preprint (Repo0). This is
   the move kind the literature credits with creating independence, so the
   gap matters most here.
6. **Whether the unit being changed should be a whole-component replacement or
   an edit.** B's cost decomposition names the terms, but no evidence yet
   estimates them for agents (§10.4).
7. **Model-generation dependence.** Several structure effects shrink for
   stronger models (A §5.7). The method must decide whether to be tuned per
   model tier or robust across tiers. The evidence cannot yet say which.

### 15.3 Claims to re-read before they bear weight downstream

| Claim | Why | Owner |
|---|---|---|
| Segment reversal quotations | Unlocated in A; B's retrieval failed | Any later survey that uses it |
| Hirschi & Frey scaling laws | Slides only; exponent restored by A; paper closed | `compositional-reasoning` or `decomposition-evaluation` |
| RefactorBench 22% against 87%; Liu et al. unsafe-refactoring counts | Abstract only; load-bearing for §5.4 and §12.2 | `existing-system-recomposition` |
| Ousterhout's class-size range | Reported by B without its content | `strategy-catalogues` if cited |
| Repo0 results | One recent preprint; model-scored components; thresholds tuned on held-out examples | `design-iteration` (B's handoff) |
| Co-change results (Cataldo et al. 2009; Schwanke et al. 2013) | Abstracts only; they back the containment criterion | `decomposition-evaluation` |

## 16. Handoffs to sibling surveys

The two surveys' cross-links, united.
- **`design-iteration`:**
  - Repo0's revision process and its unguided-revision harm (B);
  - set-based concurrent engineering;
  - *A rational design process: how and why to fake it*;
  - stepwise refinement;
  - Questions, Options and Criteria;
  - the Mikado method;
  - ADaPT (A).
- **`compositional-reasoning`:**
  - Bailis's coordination result and the synchronisation semantics (B);
  - modular reasoning and obliviousness;
  - behavioural subtyping;
  - the formal CALM proofs;
  - Gotsman et al.;
  - seL4;
  - DafnyBench and vericoding (A);
  - the Hirschi & Frey verification (this document).
- **`existing-system-recomposition`:**
  - the rewrite reports and their transitions (B);
  - Feathers's seams;
  - expand–migrate–contract;
  - Shopify's Packwerk record;
  - Windows 7;
  - Mozilla;
  - Uber;
  - Airbnb's LLM migration;
  - RefactoringMirror (A);
  - RefactorBench as evidence for the rewrite comparison (this document).
- **`design-representations`:**
  - whether dependency views communicate obligations (B);
  - design structure matrices;
  - problem diagrams;
  - feature diagrams;
  - the four KWIC architectures;
  - context maps;
  - `grove-design`'s visual guide (A).
- **`strategy-catalogues`:**
  - organise, rather than inherit, the `C#` handles (both surveys' instruction
    on local handles);
  - Fowler's catalogue with its inverse pairs;
  - GoF;
  - Kerievsky;
  - the SEI tactics;
  - Lakos;
  - the Taibi taxonomy;
  - microservices.io;
  - Jackson's paired moves;
  - Baldwin & Clark's operators;
  - Norvig (A).
- **`decomposition-evaluation`:**
  - propagation cost;
  - Decoupling Level and hotspots;
  - design rule spaces;
  - code health;
  - size confounding;
  - benchmark validity;
  - METR's perception gap;
  - Prechelt's per-method model (A);
  - B's four meanings of "small" and the footprint measure of §6.4 (this
    document).

## 17. Sources

Every source is cited with its locator in the survey that read it, and the
reference lists at the end of each survey resolve their short forms:
[`decomposition-moves-a.md`](decomposition-moves-a.md), *References given only
in short form above*, and [`decomposition-moves-b.md`](decomposition-moves-b.md),
*Primary-source register*. The table below gives locators for the sources this
document examined directly or whose readings it adjudicated.

| Source | Locator | Read by |
|---|---|---|
| Kang, Seo & Kim 2024, *Revisiting the Impact of Pursuing Modularity for Code Generation* | <https://arxiv.org/html/2407.11406v1> | A (abstract page), B (HTML v1), **this combination (HTML v1: setup, benchmarks, models)** |
| Hirschi & Frey 2002, *Cognition and complexity: An experiment on the effect of coupling in parameter design* | <https://doi.org/10.1007/s00163-002-0011-3> | A (via Frey's slides); **this combination: closed access, abstract elided in Semantic Scholar and Crossref** |
| Frey 2004, axiomatic design lecture slides | <https://ocw.mit.edu/courses/esd-33-systems-engineering-summer-2004/d10273bc48e3d198781615c1a156f8d7_s4_axomtc_dbd_v7.pdf> | A |
| Ethiraj & Levinthal 2004 | <https://faculty.wharton.upenn.edu/wp-content/uploads/2004/09/Modularity-and-Innovation.pdf> | A |
| Heiser & Elphinstone 2016 | <https://trustworthy.systems/publications/nicta_full_text/8988.pdf> | A |
| Zelikman et al. 2023, Parsel | <https://arxiv.org/abs/2212.10561> | A |
| Chen et al. 2024, FunCoder | <https://arxiv.org/html/2405.20092v1> | A, B |
| Chen et al. 2026, Repo0 | <https://arxiv.org/html/2608.19854v1> | B |
| Meng & Jackson 2025 | <https://arxiv.org/html/2508.14511v1> | A, B |
| Hariharan et al. 2025, Breakpoint | <https://arxiv.org/abs/2506.00172> | A |
| Deng et al. 2025, SWE-bench Pro | <https://arxiv.org/abs/2509.16941> | A |
| Gautam et al. 2025, RefactorBench | <https://arxiv.org/abs/2503.07832> | A (abstract) |
| Carlini 2026 | <https://www.anthropic.com/engineering/building-c-compiler> | A, B |
| Sumner 2026, *Rewriting Bun in Rust* | <https://bun.com/blog/bun-in-rust> | B |
| Willison 2025, JustHTML port | <https://simonwillison.net/2025/Dec/15/porting-justhtml/> | B |
| Segment, *Goodbye, Microservices* | <https://www.twilio.com/en-us/blog/developers/best-practices/goodbye-microservices> | B located, not retrieved; A cites "Noonan 2018" without a locator |
| Kolny 2023, Prime Video (archived) | <http://web.archive.org/web/2023/https://www.primevideotech.com/video-streaming/scaling-up-the-prime-video-audio-video-monitoring-service-and-reducing-costs-by-90> | A |
| Su, Li & Taibi 2023 | <https://arxiv.org/abs/2308.15281> | A |
| Vernon 2011, parts I–III | <https://www.dddcommunity.org/wp-content/uploads/files/pdf_articles/Vernon_2011_1.pdf>, [part II](https://www.dddcommunity.org/wp-content/uploads/files/pdf_articles/Vernon_2011_2.pdf), [part III](https://www.dddcommunity.org/wp-content/uploads/files/pdf_articles/Vernon_2011_3.pdf) | A (I, II), B (I–III) |
| Bernhardt 2012 | <https://www.destroyallsoftware.com/screencasts/catalog/functional-core-imperative-shell> | A, B (landing page or synopsis only) |
| Sullivan et al. 2001 | <https://www.cs.drexel.edu/~yc349/papers/2005-2001/fse2001.pdf> | A |
| Card, Church & Agresti 1986 | <https://ntrs.nasa.gov/api/citations/19870015475/downloads/19870015475.pdf> | A |
| El Emam et al. 2002 | <https://ieeexplore.ieee.org/document/1000452> | A |
| Prechelt et al. 2003 | <http://page.mi.fu-berlin.de/prechelt/Biblio/inherit_jss2003.pdf> | A |
