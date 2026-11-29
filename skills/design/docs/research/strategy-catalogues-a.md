# Strategy catalogues: how design catalogues are built, organised, navigated, selected from and refined

## Scope and confidence

This survey asks how substantial catalogues of design patterns, refactorings, design strategies,
tactics, heuristics, smells and anti-patterns have been:

- discovered and organised;
- navigated and selected from;
- refined through use.

It asks what catalogue structure carries reasoning and transformation, not only a pattern name
and a diagram. It concerns the catalogue's **form and use, not its content**: the content will come
from the transformation tables of `decomposition-moves`, `compositional-reasoning` and
`existing-system-recomposition`, and from a later mining of established catalogues, for which §11
supplies the source list.

It is the single survey `strategy-catalogues-k11` in this grove. It follows the root brief's
research arrangement and carries the brief's standing lens on AI-assisted development.

**Consumers, and where each should read.**

- **The catalogue design and authoring:**
  - §1, catalogue forms;
  - §3, discovery and refinement;
  - §4, failure modes;
  - §9, the candidate entry schema;
  - §10, candidate navigation structures;
  - §11, the catalogues worth mining;
  - §12, hypotheses for the catalogue and the trials.
- **The method design's step that selects a strategy for an identified entanglement:**
  - §2, selection and navigation;
  - §5, agent use;
  - §8, the collected agent lens;
  - §10, candidate navigation structures;
  - §12, hypotheses.

**Evidence letters.** These are the letters of the earlier surveys in this grove, so the
catalogue design can union them without remapping:

| Letter | Meaning |
|---|---|
| **T** | Theorem or formal model |
| **X** | Controlled experiment, including a benchmark ablation |
| **M** | Empirical or observational study |
| **R** | First-hand engineering report, post-mortem or official inquiry |
| **A** | Advocacy, textbook assertion, or argument without reported evidence |

A letter describes the *kind* of evidence, not its quality. A catalogue is usually **A** about its
own entries. A study *of* a catalogue's use is **M** or **X**. Several of the M and X studies come
from a catalogue's or tool's own authors, and each such case is marked.

**Labels.**

- **Inference** marks this survey's synthesis across sources. It is never a source's claim.
- Under **Agent lens**, **Evidence** marks documented findings about agents, and **Hypothesis**
  marks adaptations that need the trials. §8 collects the lenses. Human-era evidence remains
  evidence.

**How the evidence was gathered.**

- Ten delegated web-research passes each covered one cluster:
  - pattern languages and the theory of pattern form;
  - design and architecture pattern catalogues, tactics and decision guidance;
  - refactoring and transformation catalogues and their use in practice;
  - anti-pattern and smell catalogues and their measured effects;
  - evidence on design patterns' effects, overuse and critiques;
  - discovery, validation, revision and provenance of entries, including catalogues outside
    software;
  - selection and navigation aids, including the cognition of retrieval and transfer;
  - LLM agents with catalogues, tools and skills;
  - machine-usable catalogues before LLMs;
  - an inventory of established catalogues worth mining.
- Each pass returned verbatim quotations with locators, an access mark and a proposed letter,
  and saved the extracted source text. The ten registers hold 480 entries, 88 of them the
  inventory's catalogues, and sources overlap between registers.
- 40 source texts that earlier sessions of this grove had already extracted were re-read at the
  saved text rather than fetched again.
- The first run of the passes was stopped by an account rate limit after fetching about 800
  files and before writing any register. A second run reused those fetches under the same briefs,
  rules and search budgets, and completed every register.
- The passes used at most 20 web searches each; only the machine-usable-catalogues pass used all
  20, and its unrun searches are listed in §15.2. No pass used a browser, sent a personal
  identifier to any service, presented a crawler user-agent or got past a bot wall.
- No pass was to read repository files. Two passes ran the shared quotation checker, which reads
  the repository's documentation to build its corpus; nothing from it was displayed or used. One
  pass briefly wrote a temporary file outside its scratch directory. This survey read the corpus
  skills itself (§7).
- A mechanical check matched every quotation of twelve characters or more in this document,
  apart from the titles in §16, against the saved source texts and the repository, excluding the
  passes' own notes and this survey. All 712 matched. A deliberately false control phrase had to
  fail, and did. A second pass listed the source file behind each quotation, so that its
  attribution could be checked by hand.
- Final letters, every Inference label and all synthesis are this survey's.

**What limits confidence.**

- Most evidence about a catalogue is its authors' own assertion (A). Where a catalogue reports
  validation, its authors usually assessed it themselves.
- Every evaluation of a selection aid found was run by the aid's authors, on few problems and
  mostly with students. None was independent.
- The cognitive evidence on retrieval and transfer comes from psychology problems outside
  software. It transfers to catalogue selection by analogy.
- The agent evidence concerns skills, tools and refactoring prompts, not design catalogues. It is
  recent, mostly 2025–2026 preprints, often from the systems' own authors. Vendors supply the
  formats and most design rules without published data.
- Several load-bearing books were read only through tables of contents, samples, restatements or
  quotation by others (§15.2). *A Pattern Language* itself was read only through quotation.
- No source tests the fields this survey proposes that established catalogues lack:
  contraindications with alternatives, near misses and checks (§15.1).

## Findings at a glance

1. **Catalogue forms converge on a stable core, and their authors say what each field is for.**
   Name, context, problem, forces, solution, consequences, known uses and related entries recur.
   The information needed to decide whether an entry applies is a small part of what is needed to
   apply it, so forms are layered for short-listing (§1.1; A).
2. **"When not to use" has a dedicated field mainly in symptom and rule catalogues.** Wake's
   Contraindications, the anti-pattern Known Exceptions, the design-smell Exceptions and CWE's
   discouraged mitigations have one; a few solution catalogues added one later, such as Azure's
   "might not be suitable when". In the solution-indexed pattern forms read in full, the guidance
   is dispersed across forces, consequences and context (§1.2; A).
3. **Forms that carry a transformation share five parts:** a before-condition, steps, an
   after-condition, an inverse or alternative, and a transition state. Larger-scale entries add
   the decisions revisited, execution tasks and client impact. The invariant a move preserves
   weakens as its scale grows, so each entry must state its own (§1.3; A).
4. **Choosing is the hardest step and the least supported.** Practitioners named choosing the
   change the most time-consuming (48%) and most challenging (50%) part of large refactoring, with
   the least tool use. Metrics explained over 70% of simple smell judgements but about 30% of the
   decision to refactor. Unaided designers satisfice (§2.1; M).
5. **Problems map to moves many-to-many, and conditionally.** The better catalogues route by
   condition, sometimes through a worse intermediate state; derived tables drop the conditions.
   Most refactoring is prompted by requirement change rather than smells (§2.3; M, A).
6. **No selection aid has independent evidence.** The strongest result is confounded and leaves
   42% of choices wrong. Aids fail when the reader's words differ from the catalogue's, and most
   vanished after their projects (§2.4; X, M).
7. **Retrieval, not application, is the bottleneck, for people and for agents.** Surface
   similarity governs retrieval and structure governs application. Comparing two cases produces
   transfer; a single example is copied, flaws included (§2.5, §4.8; X).
8. **Entries are mined, admitted and marked by conventions that disagree.** The rule of three
   has several incompatible forms, most maturity marks are set by the entry's author, retirement
   is explicit mainly outside the pattern literature, and no study shows readers use status marks.
   Origin, evidence and status are best kept as three separate axes (§3; A, M).
9. **Documented failure modes:** effects that belong to one entry, situation and reader;
   overuse, reported but never measured; entries that omit costs found later; vague definitions
   that tools operationalise differently; catalogues too large to navigate; and claims that drift
   as they are cited (§4; X, M, R).
10. **Agents fail at selection in the same way, and earlier.** Choosing from names and
    descriptions is the weak link and degrades between one and ten entries. Hiding entry bodies
    cost routing 37–44 points. Descriptions are mostly defective and easily manipulated. Naming
    the right entry for an agent lifts success sharply; compact entries beat comprehensive ones;
    left alone, agents make low-level moves; checks in the loop help (§5; X, M).
11. **The walk-away check sorts catalogues into three kinds**: borrowable without their tools,
    borrowable only as entries, and not borrowable. Plain text in the repository serves both a
    human after the tool is gone and an agent (§6).
12. **The corpus is prior work for this catalogue.** It has worked examples with
    counterexamples, a question-indexed routing table grown from a log with *untested* rows,
    provenance keys separating synthesis from sources, and measured rules for making entries
    findable by agents. It has no system-level index and no retirement practice (§7; R).
13. **A candidate entry schema in seven groups** gives every field a job, its sources and the
    evidence on its effect. The content tables of the three content surveys supply the result and
    evidence fields but not the selection fields: signals, contraindications with alternatives,
    near misses, checks and status (§9).
14. **Candidate navigation:** an index of entanglement kinds with a decision page for each, a
    signal index that leads to kinds rather than moves, a precondition filter, typed relations in
    the entries, and a condition in the method that loads the index. A seven-step selection
    procedure follows from them (§10).
15. **Catalogues of moves are the scarcest and most useful to mine.** §11 lists about ninety
    catalogues with size, form, access and priority.
16. **Ten candidate choices are stated as hypotheses, H1–H10 (§12),** including
    contraindications with near misses, short-list selection, restating the entanglement, "do
    nothing" and merge beside every split, a check for every move, and pairing examples with
    contrasting cases.

## Coverage map

| Cluster | Traditions and fields searched | Source types | Strongest sources | Gaps |
|---|---|---|---|---|
| Pattern form and pattern languages | Alexander's form and later work; software pattern forms (GoF, Portland, canonical, POSA); pattern-writing guides; pattern languages as graphs and sequences; confidence marks; critiques | Books, essays, workshop papers, wiki pages, one formal model | Alexander et al. 1977 (quoted); Coplien 1996; Meszaros & Doble 1998; Fowler 2006; Borchers 2000; Noble 1998; Henninger & Corrêa 2007; Dearden & Finlay 2006 | APL, POSA5 and Coplien & Harrison read only through quotation and contents; Manolescu et al. 2007 and Porter et al. 2005 inaccessible |
| Design and architecture catalogues, tactics and decisions | GoF, EIP, microservices.io, Azure, AWS, Patterns for API Design; SEI tactics; ADD; decision models and records; pattern selection experiments | Books and sites, technical reports, theses, experiments, case studies | Bass et al. 2012; Bachmann et al. 2007; Zimmermann 2009; Harrison et al. 2007; Pavlič et al. 2014; Farshidi et al. 2020; Santilli et al. 2026 | GoF chapter 1 and POSA1's selection procedure not open; Márquez et al. 2023 blocked |
| Refactoring and transformation catalogues | Opdyke; Fowler; Kerievsky; OORP; database, interface and architectural refactorings; Context Mapper; HaRe; tidyings; studies of refactoring practice and tools | Theses, books and sites, catalogues, surveys, field studies, lab experiments | Opdyke 1992; Fowler 2018; Demeyer et al. 2003; Zimmermann 2015; Stocker & Zimmermann 2021, 2025; Kim et al. 2014; Silva et al. 2016; Murphy-Hill & Black 2008 | Roberts 1999, Kerievsky chapters 3–5, Feathers chapter 25 and Ambler & Sadalage's format not read |
| Anti-patterns and smells | AntiPatterns; Fowler & Beck; Wake; design, architectural and microservice smells; hotspots; smell taxonomies; detectors; effects of smells | Books and sites, taxonomies, mining studies, controlled experiments, surveys | Brown et al. 1998 (site); Wake 2003; Samarthyam et al. 2013; Mäntylä 2005; Sjøberg et al. 2013; Hall et al. 2014; Jerzyk & Madeyski 2023; Mo et al. 2015 | Full AntiPatterns template not seen; Garcia et al. 2009 blocked; no taxonomy compared for navigation |
| Pattern effects, overuse and critiques | Controlled experiments and replications on GoF patterns; mining studies of change and defects; reviews; overuse reports; language-dependence critiques | Experiments, mining studies, reviews, first-hand reports, essays | Prechelt et al. 2001; Vokáč et al. 2004; Krein et al. 2016; Bieman et al. 2003; Riaz et al. 2015; Wendorff 2001; Ellis et al. 2007; Norvig 1996 | Zhang & Budgen 2012, Yskout et al. 2012 and Ampatzoglou et al. 2013 inaccessible; overuse never measured |
| Discovery, validation, revision and provenance | Pattern mining; shepherding and workshops; rule of three; maturity marks; revision and retirement in CWE, ATT&CK, AIPs, WCAG, lint rule sets, TRIZ, HHS guidelines, design systems | Community guides, catalogue documentation, validation studies, first-hand reports | Coplien 1996; Kohls & Panke 2009; Dwyer et al. 1999; MITRE CWE and ATT&CK documentation; Russell et al. 2006; Köppe et al. 2016 | Almeida et al. 2024 and Seidel 2017 on validation blocked; no study of readers using status marks |
| Selection aids and the cognition of retrieval | Pattern selection aids and recommenders; heuristic card decks; TRIZ; problem-first catalogues; decision-making studies; analogical retrieval, comparison and transfer; design fixation | Experiments, observational studies, meta-analyses, tool papers | Gick & Holyoak 1980, 1983; Gentner et al. 1993, 2003; Catrambone & Holyoak 1989; Yilmaz et al. 2010; Jansson & Smith 1991; Zannier et al. 2007 | No independent evaluation of any aid; Kotzé et al. 2008 inaccessible; no comparison of index types |
| LLM agents with catalogues | Agent skills and their benchmarks; tool and API retrieval; description quality; long-context retrieval; LLM refactoring and smell repair; taxonomy mapping; context files | Benchmarks and ablations, mining studies, vendor documentation, experience reports | Liu et al. 2026; Han et al. 2026a, 2026b; Zheng et al. 2026; Li et al. 2026; Song & Wei 2026; Modarressi et al. 2025; Liu, Jiang et al. 2024 | No study of agents selecting a design strategy; iSMELL paper blocked; vendor thresholds unmeasured |
| Machine-usable catalogues before LLMs | Program-transformation systems; the Programmer's Apprentice; design assistants; case-based reasoning; design rationale; pattern markup and repositories; security taxonomies | Research reports, schema documentation, steward methodology, small user studies | Visser 2001; Smith 1990; Neighbors 1989; Lane 1990; Aamodt & Plaza 1994; Ye & Fischer 2002; MITRE CWE 2024; Strom et al. 2020 | Balzer 1985, Smyth & Keane 1998 and Frakes & Pole 1994 unread; search budget exhausted |
| Inventory of catalogues worth mining | Code, data, interface and architecture move catalogues; criteria and forces; state and coordination; transition; smells; solution catalogues; verification structure | Catalogues, books, sites, papers | See §11 | Team Topologies, Hanmer's fault-tolerance patterns, Garcia et al. and Event-B refinement patterns not reachable |

**Seeds from sibling surveys.** Four earlier surveys handed this subject sources and
instructions. They are seeds, not findings: each source went to the pass whose cluster it
belongs to, and the content they carry went to §11's list of catalogues worth mining.

- **From `decomposition-moves`:**
  - an instruction to organise, rather than inherit, its row handles `C1`–`C73`, which "are not a
    catalogue taxonomy";
  - an instruction not to cite "both surveys" as corroboration for a move whose sources are
    correlated;
  - Fowler's catalogue with its inverse pairs; Gamma et al.; Kerievsky; the SEI tactics; Lakos;
    the Taibi taxonomy; microservices.io; Jackson's paired moves; Baldwin & Clark's operators;
    Norvig.
- **From `compositional-reasoning`:**
  - its §10 table of 39 design choices as raw material, and B's list of fields worth retaining:
    "local proof benefit, contract content, assumption owner, composition rule, failure/progress
    scope, maintenance exposure and evidence kind";
  - the instruction that "where the obligation goes" is the field that separates a strategy that
    reduces verification cost from one that relocates it;
  - the contract meta-theory, and the verified-library, transformer, layer and separation-kernel
    patterns;
  - three content gaps both of its surveys left: consumer-driven contract testing,
    property-based interface checks, and behavioural and session types.
- **From `existing-system-recomposition`:**
  - its §5 table of 24 transition strategies, "raw material for the strategy catalogue, not the
    catalogue itself";
  - *Patterns of Legacy Displacement*; Newman's decomposition patterns; the *Object-Oriented
    Reengineering Patterns* migration strategies; Chicken Little and Butterfly; Stripe's
    version-change modules; Kubernetes' skew rules.
- **From `design-representations`:**
  - the nine context-map relationships as a small catalogue; Context Mapper's architectural
    refactorings; Jackson's paired concept design moves; Service Cutter's sixteen coupling
    criteria; hotspot patterns as a detectable smell catalogue; the MADR template;
  - agents on architectural smells, where 63.1% of flagged smells were false positives, and the
    process-model guidelines as view-design rules.

**Deliberately left out.** §15.3 lists what was set aside and why.
## 1. Catalogue forms

*Consumers: the catalogue design (which fields an entry carries, and how the collection is
organised) and the schema proposal in §9, which cites the field origins given here.*

### 1.1 A stable core, with a stated job for each field

**Every compared form converges on the same core.** Name, context, problem, forces and solution
recur in the Alexandrian, GoF, Portland, canonical (Coplien), POSA and PLML forms. Most add a
resulting context or consequences, a rationale, known uses and related entries. The pattern
literature says what each field is for (all A, from catalogue authors).

| Field | Its stated job | Source |
|---|---|---|
| Name | A handle for the profession's vocabulary. For moves: "Unlike pattern names (which typically are nouns), AR names should be verbs (just like names of code refactorings)" | Fowler 2006; Zimmermann 2015 |
| Problem | "often serves as the primary index for pattern selection" | Coplien 1996 |
| Context | Applicability, which narrows with use: "as designers find special situations that invalidate the pattern, the context grows to become more restrictive". PLML: "<context> This can also be thought of as "applicability"" | Coplien 1996; Fincher et al. 2003 |
| Forces | "a way of exploring the indications and contra-indications for the pattern". EIP's forces "often consider alternative solutions that seem promising but don't pan out" | Fowler 2006; Hohpe & Woolf 2003 |
| Solution | An instruction, usually after "Therefore" | Alexander et al. 1977; Evans 2015 |
| Resulting context, consequences | "Each pattern is designed to transform a system in one context to a new context." Consequences are "what your pattern is about" | Coplien 1996; Sane 1995 |
| Known uses | Evidence of recurrence: "Describes at least one actual instance of use. Describes evidence of generality across different instances." | Lea's checklist |
| Rationale | The "why?": teaching elements that give "the justification and rational explanation of the pattern" | Software Patterns Criteria 1998 |
| Related entries | What leads to this entry, what follows it, and what competes with it | §1.6 |

**Forms are layered for short-listing.** "The information required to determine whether a
pattern is applicable may be a small subset of the information required to actually apply the
pattern" (Meszaros & Doble 1998; A). Their recommended reading path runs from a problem/solution
summary table, to name, problem and solution, to context and forces, and last to rationale and
examples. The stated reasons are human: limited reading time and "seven (plus or minus two)"
items in short-term memory. *A Pattern Language* is layered in a similar way. A picture of "an
archetypal example" comes first, then a headline in bold type that "gives the essence of the
problem in one or two sentences". The body that follows it gives "the evidence for its validity"
(Alexander et al. 1977, as quoted by Gabriel 1996; A).

**Inference:** the core fields serve two acts. A reader first decides whether an entry applies,
using name, problem, context and summary. Only then does the reader apply it, using solution,
mechanics and examples. §9 keeps the two sets of fields apart for that reason, and §5 gives the
agent evidence that the deciding information cannot be confined to a one-line summary.

**Fowler warns against filling a form for its own sake.** "people feel that they have to put
something in to every heading for every pattern. [...] It's better to leave something out than
put in a weak placeholder" (Fowler 2006; A). PLML's steward made every element optional except an
identifier: "I think the more items you make mandatory, the less it is likely that PLML will be
useful, or will be used" (Fincher 2004; R). §13 records the opposing view.

### 1.2 Where "when not to use" lives

**In solution-indexed pattern forms, contraindications are spread across other fields.**

- Fowler: "Whenever I think I have a pattern, I try to think about when I would not use the
  pattern. This often leads me to alternative patterns, which is why my patterns often come in
  groups of alternatives" (Fowler 2006; A).
- Sane: "Equally important, you must list situations where the pattern is not applicable. Few
  solutions are without limitations: the lack of criteria for not using the solution may indicate
  missing elements in your pattern" (Sane 1995; A).
- Wellhausen and Fießer ask that "every force is re - solved [sic] by a consequence", and that a
  force the solution does not resolve be moved into the context (Wellhausen & Fießer 2011; A).
- Kerievsky put the cases where a pattern is not worth it inside the Motivation prose: "a lot of
  calculation logic I either write or come across isn't sufficiently complicated to justify using
  Strategy" (Kerievsky 2002; A).

No pattern form read in full has a dedicated counterexample field (§15).

**Symptom-indexed and rule catalogues do give it a field.** They include Wake's Contraindications,
the anti-pattern Known Exceptions, the design-smell Exceptions, the "When to Ignore" sections,
the C++ Core Guidelines' Exception, Vernon's "Reasons to Break the Rules" and CWE's mapping notes
(§4.3 quotes each). Some solution catalogues added one later:

- Azure's entries end "When to use this pattern" with "This pattern might not be suitable when"
  (Microsoft Azure Architecture Center; A). The AWS entries read have no such section.
- *Object-Oriented Reengineering Patterns* gives each transformation Pros, Cons and Difficulties,
  plus a section "When the legacy solution is the solution", and names "a competing pattern that
  should be applied" in that case (Demeyer et al. 2003; A).
- One expert judged an entry's silence on this a sign of immaturity: "If people cannot state for a
  particular perspective when it is not applicable, it just means that it is not mature. Because
  they have not seen it go wrong" (Funke & Lago 2025, quoting a participant; M).

**Proposed variants of the field.**

- **Prophylaxis:** a subsection saying which language features make the pattern unnecessary
  (Dominus 2006; A). A c2 page tabulates patterns against the features that replace them (A). The
  need is real: "16 of 23 patterns have qualitatively simpler implementation in Lisp or Dylan than
  in C++ for at least some uses of each pattern" (Norvig 1996; A).
- **Adaptation points** in a smell definition, through which a project's design ideas can
  suppress a false positive (Speicher 2020; M).
- **A named competing entry** for the contraindicated case (Demeyer et al. 2003).
- **A mitigation grade** for practices "known to be ineffective or highly risky" (MITRE CWE schema; A).

### 1.3 Forms that carry a transformation rather than an end state

**Most pattern catalogues describe a target structure. The decomposition catalogue needs entries
that describe moves.** Jackson: "While many pattern collections are available, collections of
design moves are harder to come by. Code refactoring [12] is a notable exception" (Jackson 2022;
A). Alexander made the same turn. Sequential use of his language "dropped into the background"
while he worked on the patterns themselves. His later work describes design as "structure-preserving
transformations," maintaining the whole at each step, but gradually introducing differentiations
one after the other" (Alexander 1999; A). He conceded that "A computational theory of
wholeness-extending transformations does not yet exist" (Alexander 2005; A).

**The forms that do carry a transformation share five parts:**

- **a before-condition:** a smell, an entanglement or explicit preconditions;
- **mechanics:** the steps;
- **an after-condition:** the resulting structure and what it guarantees;
- **an inverse or competing move;**
- **a transition state** where the move cannot be made at once.

| Form | Before-condition | Mechanics | After-condition | Inverse or alternative | Transition |
|---|---|---|---|---|---|
| Opdyke's refactorings (1992) | Preconditions in a predicate vocabulary; "for a few refactorings, one or more of their preconditions are in general undecidable" | Composition of lower-level refactorings | Behaviour preserved "provided that their preconditions are met" | — | — |
| Roberts, via Mens & Tourwé 2004 | Preconditions | Sequences with dependency analysis | Postconditions, translatable to preconditions of a composite | — | — |
| Fowler, *Refactoring* 2nd ed. | Smells, routed conditionally (§2.3) | "The mechanics sections in my book aren't the only mechanics for a refactoring" | Sketch | "inverse of" links; aliases | — |
| Kerievsky 2004 | Code problems (smells) | Composite sequences of low-level refactorings, refined over versions: five for State | A pattern reached, approached or removed | Refactorings "to, towards, or away from" patterns | — |
| Tsantalis & Chatzigeorgiou 2009 | Preconditions typed as compilation, behaviour-preservation and quality | Tool-applied | A system-wide placement metric | — | — |
| Database refactorings (Ambler & Sadalage) | — | Three coupled changes: schema, data migration, access code | — | — | "A transition phase is a period of time when the database supports both the old access pattern and the new ones simultaneously" |
| SEI modifiability tactics (Bachmann et al. 2007) | The model parameter to change | "Splitting a responsibility transforms the architecture in the following fashion" | Changed coupling and cohesion | Patterns as bundles of tactics; variants add or remove a tactic | — |
| Zimmermann's architectural refactorings | An architectural smell; "Architectural decision(s) to be revisited" | Execution tasks | Evolution outline (before and after) | Inverse pairs such as Split and Merge Component Responsibilities | — |
| Interface Refactoring Catalog | Smells; "Where (and under which circumstances) is this refactoring eligible? And why?" | Instructions (steps) | Target solution sketch, with client impact and an explicit downside | Inverse named ("Merge Operations is the inverse refactoring.") | Backward-compatible variants |
| Context Mapper | Preconditions: "The selected bounded context must contain at least two aggregates" | Automated model transformation | Output cardinalities; "always a correct CML model" | Inverse named (AR-4 and AR-7) | — |
| HaRe (Haskell) | Separate conditions for each direction; an "Analysis required" field | — | — | Bidirectional by construction | — |
| *Object-Oriented Reengineering Patterns* | Detection: symptoms and metrics | Steps naming Fowler refactorings | Tradeoffs: pros, cons, difficulties | A competing pattern named | Migration strategies (a cluster) |
| Branch by Abstraction; Strangler Fig | — | — | — | — | Old and new coexist; "transitional architecture" to be deleted |
| Jackson's concept moves | — | — | The trade-off named (simplicity against flexibility, and others) | Dual pairs: split and merge, unify and specialize, tighten and loosen | — |
| Beck's tidyings | "Pattern:" the situation to recognise | "Transformation:" the move | — | — | When to tidy, in a separate part of the book |

Sources: Opdyke 1992; Mens & Tourwé 2004; Fowler 2018; Kerievsky 2004; Tsantalis &
Chatzigeorgiou 2009; Ambler & Sadalage 2006, via Fowler & Sadalage 2016; Bachmann et al. 2007;
Zimmermann 2015, 2017; Stocker & Zimmermann 2025; Context Mapper documentation; the HaRe catalogue; Demeyer et al. 2003; Fowler 2014, 2024; Jackson 2022; Beck 2022–24. All A, from the
catalogues' authors.

**Entries at larger scale add decisions, tasks and people.** "an architectural refactoring
revisits certain architectural decisions [3] and selects alternate solutions to a given set of
design problems" (Zimmermann 2015; A). Its template adds stakeholder concerns, affected elements
and execution tasks, including documentation and communication. The OORP authors judge a
reengineering pattern by "the clarity with which it exposes the advantages, the cost and the
consequences of the target artifacts with respect to the existing system state, and not how
elegant the result is" (Demeyer et al. 2003; A). The interface catalogue records who bears a
move's cost: "As a downside, the client implementation might become more complex because it has
to decide which operation to call" (Stocker & Zimmermann 2025; A).

**The invariant a move preserves weakens as its scale grows.** Code refactoring preserves
observable behaviour (Fowler 2004a). "By only ruling out changes to intended semantics, and not the
more strict observable behavior, an architectural refactoring allows more radical changes"
(Stocker & Zimmermann 2021; M/A). API refactoring preserves its "feature set and semantics". **Inference:**
a decomposition strategy has to state which invariant it preserves. This is the entry-level form of
the root brief's requirement that "dropping a difficult obligation must not masquerade as
simplification".

**Composites are the unit practitioners use.** "71 percent said these basic refactorings are
often a part of larger, higher-level effort to improve existing software", and "There's usually a
bigger architectural change behind them" (Kim et al. 2014; M). Mined from project histories, the
most frequent composite refactorings are Class Decomposition (33.2%) and Method Decomposition
(23.7%) (Brito et al. 2022; M). Kerievsky's entries are composites by design. Their afterword warns
against memorising the steps: "Don't use this as a reference book, but as a primer" (Brant &
Roberts, in Kerievsky 2004; A).

### 1.4 Symptom-indexed forms: smells and anti-patterns

**An anti-pattern runs from a bad solution to a better one.** The authors' tutorial presents it
as "Solution + Solution" rather than "Problem + Solution". "AntiPatterns begin with a compelling,
problematic solution", and "The documented symptoms can then be critical cues used in the
diagnosis and recognition of a specific problematic solution" (Brown et al. 1998, through the
authors' 1999 tutorial; A). A contemporary summary says "a formal AntiPattern has 17 sections"
(Software Patterns Criteria 1998; A); the full template was not found in an open text (§15.2).
Entries are grouped by viewpoint (development, architecture and management), and each is placed
at its "most applicable scale" (Brown et al. 1998, catalogue page; A).

**Smell entries range from prose without thresholds to fixed fields.**

- Beck and Fowler give none: "One thing we won't try to give you is precise criteria for when a
  refactoring is overdue. In our experience, no set of metrics rivals informed human intuition"
  (Fowler & Beck 2018; A).
- Wake fixes Symptoms, Causes, What to Do, Payoff and an optional Contraindications (Wake 2003;
  A).
- The principle-based design-smell template adds Rationale, Violated principles, Impacted quality
  attributes, Also known as, Variants, Exceptions, Detection strategy and Suggested refactoring.
  Each smell is "named by the principle which is violated most by the smell" (Samarthyam et al.
  2013; M).
- Architectural smells state trade-offs: "Architectural smells always involve a trade-off between
  different properties" (Garcia et al. 2009; R).
- Hotspot patterns are formal predicates over dependencies and co-change, with a rationale
  (Mo et al. 2015; M).
- One microservice review chains principle → smell → refactoring, with conditions and a literature
  weight for each refactoring (Neri et al. 2020; M).
- DECOR writes smells as rule cards in a domain-specific language (Moha et al. 2010; M/A).

**The polarity of a warning entry is easily misread.** Readers of anti-pattern pages "forget
half-way through that it is an anti-pattern, and start reading it as a positive pattern". The
wiki's remedy was explicit "supposed" slots (c2 wiki, AntiPattern pages; A).

### 1.5 Decision-indexed forms

**Tactics.** "A tactic is a design decision that influences the achievement of a quality attribute
response". Tactics are catalogued without trade-offs: "Within a tactic, there is no consideration
of tradeoffs. Tradeoffs must be explicitly considered and controlled by the designer" (Bass et al. 2012; A). The ML tactic template adds "primary QA, secondary QAs, and measured
impact", and it renamed conditional tactics from "Use …" to "Consider …" (Järvenpää et al. 2024;
A).

**Decision models.** A catalogue can be organised around recurring decisions rather than
solutions: "only the issue, expressing the need for a decision and the related background
information (e.g. alternatives, decision drivers) has to recur" (Zimmermann 2009; M/R).

- The SOA model grew to "389 issues with close to 2000 alternatives".
- Its authoring rules require that all alternatives of an issue "must solve the same problem",
  ordered from common and recommended to exceptional, with the fallback last (Zimmermann 2009).
- "Subjective information must be clearly separated from objective information", and "the
  editorial status should indicate the maturity of the knowledge" (Zimmermann 2009).
- A later catalogue of recurring API decisions includes "Do Nothing" among the options (Zdun et
  al. 2018; M).

**Patterns as pre-filled decisions.** "Using a pattern in system design is, in fact, selecting one
of the alternative solutions". "architectural decisions are specific, but tentative; patterns are
proven, but general" (Harrison et al. 2007; A). A decision record in MADR carries decision
drivers, considered options, consequences and a Confirmation step, and marks superseded records
(MADR; A).

**Criteria catalogues.** Service Cutter's sixteen coupling criteria each state "an architecturally
significant requirement why two nanoentities should or should not be owned by the same service". The
criterion card has a Description, the artefacts that supply its evidence ("User Representation"),
the literature, a type and a perspective (Gysel & Kölbener 2015; A).

**Some entries are recognised rather than chosen.** The context-map relationships "do seldom
represent a solution we can choose. More often than not, organization structure will impose
patterns and our only hope is to recognize them before embarking in a no-win situation". "Every
pattern has a different cost allocation" (Brandolini 2009; R).

### 1.6 Relations and the structure of the collection

**A language, unlike a catalogue, links its entries.** EIP puts it this way: "Patterns don't live
in isolation; the application of one pattern usually leads you to new problems that are solved by
other patterns. This is what makes the collection a pattern language and not just a pattern
catalog" (Hohpe & Woolf 2003; A). Salingaros: "a catalogue is only a dictionary" (Salingaros 2000;
A). Fowler dissents: "Certainly none of my books have been pattern languages, neither is GOF"
(Fowler 2006; A). Formally, "A pattern language is a directed acyclic graph (DAG)", in which the
edges entering a node are its context (Borchers 2000; T).

**The relation vocabularies differ between collections.**

| Source | Relations |
|---|---|
| Noble 1998 | uses, refines, conflicts; with secondary relations defined from them |
| Buschmann, Henney & Schmidt 2007 | complements (competing or cooperating), compounds, sequences, stories |
| microservices.io | predecessor ("creates the need for this pattern"), successor, alternative |
| Meszaros & Doble 1998 | leads to, set up by, specialises, generalises, alternatives, look-alikes to distinguish |
| van Welie & van der Veer 2003 | has-a, is-a, related-to |
| PLML (Fincher et al. 2003) | is-a, is-contained-by, contains |
| MITRE CWE | ChildOf, ParentOf, CanPrecede, CanFollow, Requires, PeerOf; chains and composites |
| Bai et al. 2026 (agent skills) | depends_on, specializes, composes_with, similar_to, conflicts_with |

Noble's conflicts relation marks a decision point: "if a pattern seems as if it may be applicable,
then the conflicting patterns should be examined because they present alternative choices, but
once one pattern has been chosen, the other conflicting patterns can be ignored" (Noble 1998; A).
Some relations cannot be written down in advance. "a conflict is, by definition, a pair whose
co-use predictably degrades success, and that evidence simply does not exist until execution is
observed" (Bai et al. 2026; X).

**Organising schemes are many, and none is predictive.**

- GoF: purpose × scope.
- POSA5 names ad hoc, level, domain, partition and intent schemes.
- Smell catalogues are organised by effect, by violated principle, by artefact or location, and by
  viewpoint and scale (Sharma & Spinellis 2018; M).
- CWE defines abstraction levels by counting descriptive dimensions: a Base entry uses "2 or 3",
  a Variant "3 to 5" (MITRE CWE glossary; A).
- CAPEC ties each level to a task: "Meta level attack patterns are particularly useful for
  architecture and design level threat modeling exercises" (MITRE CAPEC schema; A).
- ATT&CK crosses tactics (the goal) with techniques (the means) (Strom et al. 2020; R).

Of the pattern schemes, Dearden and Finlay concluded: "These structuring proposals all provide a
way of taxonomising a pattern collection, but they do not actively support the process of
identifying new patterns. The organisation is not predictive" (Dearden & Finlay 2006; M).

**Views are kept apart from entries in the better-maintained catalogues.**

- In CWE, "A category is not a weakness, but rather a structural item that helps users find
  weaknesses that share the stated common characteristic" (MITRE CWE glossary; A).
- Van Welie treats classifications as "merely different 'views' on a language while the
  fundamental pattern relationships are still being respected since those are embedded in the
  patterns themselves" (van Welie & van der Veer 2003; A).
- Azure rewrites each pattern's summary for each pillar view (Microsoft Azure Architecture Center;
  A). In the copies saved for this survey, the reliability view listed a pattern that the main
  index lacked, so two views of one catalogue were out of step.

**Granularity is unsolved.** "Deciding where to place the boundaries between patterns is one of the
hardest problems I wrestle with" (Fowler 2006; A).

- Kohls would cut patterns at "whole" decision points (Kohls 2010; A).
- Baumgartner and Kohls propose categories of human "basic level", covering about 20–25 to about
  150 instances (Baumgartner & Kohls 2013; A).
- ATT&CK added sub-techniques to "Make the abstraction level of techniques similar across the
  knowledge base" (Strom et al. 2020; R).
- Neighbors stated the dilemma for libraries of reusable parts: many small parts ease
  specification and flexibility but make classification and search harder; a few large parts do
  the reverse (Neighbors 1989; R).

### 1.7 Status, confidence, evidence and provenance fields

§3.4 compares the maturity marks and the processes behind them. The fields that carry them are:

- **Confidence:** *A Pattern Language*'s 0–2 asterisks; the star notation that later
  collections took over from POSA5, "Two stars indicate that the pattern effectively solves a
  genuine problem in its current form" (Uludağ & Matthes 2019; A); PLML's `<confidence>`;
  Borchers's ranking.
- **Evidence:** PLML's `<evidence>`, with example and rationale as sub-elements; the HHS Strength
  of Evidence and Relative Importance; the "measured impact" of the ML tactic template.
- **Status:** CWE's Status; ATT&CK's version and deprecated and revoked flags; decision models'
  editorial status; the AIP lifecycle states.
- **Provenance:** the industrial template's "Author(s): Author's name here or "as told to" for
  pattern mining" and "Pattern Source" (AG Communication Systems template; A). CWE's
  Content_History and Previous_Entry_Name.
- **Proposed provenance:** Kohls and Panke would add the mining method and mining field, the cases
  that induced the entry, those that later corroborated it, and "Summaries of the feedback –
  positive and negative" (Kohls & Panke 2009; A).
- **The corpus's form:** claim-level source keys, row keys into a log, and the status *untested*
  (§7).

### 1.8 Machine-readable forms

**Two designs recur.**

- **Prose fields inside a schema.** PLML, CWE and CAPEC XML, ATT&CK STIX JSON, and the Jerzyk and
  Madeyski catalogue, whose "data sources in the directory are files, where each file represents
  one Code Smell", with "the header, and the text" (Jerzyk & Madeyski 2023; A). The reasoning stays
  prose; status, relations and classification become fields.
- **Reasoning held in a formalism.**
  - KIDS tactics were algorithm theories with soundness theorems (Smith 1990; R).
  - The Programmer's Apprentice defined a cliché as "a set of roles and constraints" (Rich & Waters
    1987; R).
  - DECOR smells are rule cards (Moha et al. 2010).
  - The Design Pattern Intent Ontology formalises the problems each GoF pattern solves (Kampffmeyer
    & Zschaler 2007; A).
  - Lane's design space encodes 622 weighted rules (Lane 1990; X).

**Inference:** the first design keeps an entry legible to a human reader and addressable by a
machine, and it survives the walk-away check (§6). The second makes applicability checkable by a
tool, but only for readers of the formalism. A catalogue can use both. Prose can carry the
reasoning while a small formal part, such as a precondition, a detection predicate or an
input/output shape, supports mechanical filtering. That is the Context Mapper arrangement, which
offers only the refactorings "for which your selected model element fulfills the preconditions"
(Context Mapper documentation; A).

### Agent lens

- **Evidence.** Skill files for agents reuse the core of the pattern form with less: a name and a
  short description, a body read on demand, and bundled files. "At startup, the agent pre-loads
  the name and description of every installed skill into its system prompt" (Zhang et al. 2025, Anthropic; A). Ecosystem studies find most entries defective against that
  form: "91.8% of skills contain at least one detected defect", and 52.3% lack trigger guidance
  (Zhang et al. 2026; M). Measured effects of the fields are in §5.
- **Evidence.** A prompt-pattern catalogue for LLMs kept "the naming, intent, motivation, and
  sample code" of software patterns and found that "The structure and classification ... require
  more adaptation" (White et al. 2023; A).
- **Hypothesis.** The fields that exist for human reading speed and memory are the layered summary,
  the picture and the "seven (plus or minus two)" limit (§1.1). An agent does not share those
  premises in the same way, but §5 shows it has its own limits of the same shape: selection from
  summaries, position effects and distractors.
- **Hypothesis.** Fields that record reasoning an agent cannot infer are more valuable to an agent
  than fields that restate what it already knows. These are the applicability boundaries, the
  counterexamples, the preserved invariant and the evidence. SkillsBench's authors propose adding
  "applicability boundaries, and a required lightweight fallback path" to skill metadata. They
  trace the harm skills do to "a single "correct" pipeline without applicability boundaries or
  lightweight fallbacks" (Li et al. 2026; X). The proposed field itself is untested.
## 2. Selection and navigation

*Consumers: the method design's step that selects a strategy for an identified entanglement, and
the catalogue design's indexes. §10 turns this evidence into candidate navigation structures.*

### 2.1 Choosing is the hardest step, and the least supported

**Practitioners find the choice harder than the change.**

- Ivers et al. surveyed large-scale refactoring efforts. "Respondents commonly reported choosing
  what change to make as most time consuming (48%) and most challenging (50%), but only 25%
  reported it as making extensive use of tools" (Ivers et al. 2022; M).
- Mäntylä compared developers' judgements of the same code. "Interrater agreement was high for
  simple code smells and low for the refactoring decision." "The code metrics explained over 70%
  of the variation regarding the simple code smell evaluations, but only about 30% of the
  refactoring decision" (Mäntylä 2005; M).
- Asked what they lacked, developers said: "Refactoring tools should provide better support for
  understanding which choices developers have for refactoring/restructuring their code to improve
  the quality" (Yamashita & Moonen 2013; M).
- A review of thirty years of refactoring research lists "recommendations of specific refactoring
  activities" as an open challenge beyond the transformation itself (Abid et al. 2020; M).

**Finding the right entry is hard even in a small catalogue.** Pavlič et al. repeat an earlier
observation that "it might be difficult to find a suitable design pattern even in a catalogue such
as the GoF (Gang Of Four) Design Pattern Catalogue – with no more than 24 patterns" (Pavlič et al.
2014; X). "The sheer amount of patterns available makes it hard to find patterns useful for solving
a specific design problem" (Kampffmeyer & Zschaler 2007; A). Reviews of pattern selection find the
problem unsolved: "the problem of pattern search and selection has not been addressed enough in
literature" (Ponde et al. 2023; M).

**Left alone, designers satisfice and rarely consult catalogues.**

- "The more structured the design decision, the less a designer considers options." Designers
  "often follow singular evaluation not consequential choice among design alternatives", and
  "published knowledge in the form of textbooks and journals is not always used" (Zannier et al. 2007; M).
- Junior designers without decision documentation "only searched until they found a viable
  solution (Cat7) and then moved on to another decision". "Only in rare cases, the project teams
  considered the use of a design or architectural pattern" (van Heesch et al. 2013; M).
- Schoenfeld found that "roughly sixty percent of the solution attempts are of the "read, make a
  decision quickly, and pursue that direction come hell or high water" variety" before instruction
  in monitoring one's own progress, and "fewer than 20%" after it (Schoenfeld 1992; M).

**Inference:** a catalogue that is consulted only when the reader thinks to consult it will rarely
be consulted at the point of choice. The method design has to put the consultation into the
procedure, as a step, rather than rely on the reader's recall.

### 2.2 Entry points: what catalogues are indexed by

**Each catalogue assumes the reader arrives knowing something different.** The index decides what
that is.

| Index | What the reader must already know | Examples | Evaluated? |
|---|---|---|---|
| Problem or intent | The problem, stated in the catalogue's terms | Coplien's problem field as "primary index"; GoF Intent; microservices.io groups headed by design questions | Keyword and text retrieval only (below) |
| Symptom or smell | A recognisable symptom in the code | Fowler & Beck's inside-cover table; Wake; Kerievsky's quick-reference sheet; the Interface Refactoring Catalog's smell index; Refactoring.Guru | No |
| Predicament | Their own situation, in their own words | Feathers's chapter titles, such as "I Don't Have Much Time and I Have To Change It" and "It Takes Forever To Make a Change" | No |
| Violated principle | The design principles | The design-smell catalogue's names; Martin's principle → pattern chain | No |
| Model parameter to move | A quality-attribute model | SEI modifiability tactics (cost of change, cohesion, coupling) | No |
| Quality attribute or concern | The quality at stake | Tactics catalogues; Azure's pillar views; the Interface Refactoring Catalog's concern index | No |
| Recurring decision | That a decision is due | Zimmermann's issues; Zdun et al.'s API decisions; MADR records | Estimated effort only |
| Artefact acted on | What the move operates on | D3FEND countermeasures indexed by the digital artefact they act on | No |
| Input and output | The shape of the data in and out | Skiena's problem catalogue ("Input Description", "Problem") | No |
| Goal, then means | The goal of the step | ATT&CK tactics (goal) → techniques (means); OORP's clusters by reengineering stage | Mapping errors only (§2.7) |
| Preconditions met | A selected model element | Context Mapper's menu of applicable refactorings | No |
| Name or keyword | A name | Pattern Almanac; most web catalogues | No |
| The work itself | Nothing | CodeBroker's use of "the developers' partially written programs as implicit queries" | Yes, small (§2.4) |

Sources: Coplien 1996; Gamma et al. 1994; Richardson 2014; Fowler & Beck 2018; Wake
2003; Kerievsky 2005; Stocker & Zimmermann 2025; Feathers 2004; Samarthyam et al. 2013; Martin
2000; Bachmann et al. 2007; Microsoft Azure Architecture Center; Zimmermann 2009; Zdun et al. 2018; Kaloroumakis &
Smith 2021; Skiena; Strom et al. 2020; Demeyer et al. 2003; Context Mapper documentation; Rising 2000; Ye
& Fischer 2002.

**No study compares index types on one catalogue** (§15). The only general judgement is Dearden
and Finlay's, already quoted in §1.6: "The organisation is not predictive." They relay Fincher and
Windsor's four requirements for an organising principle: "it should provide a taxonomy to enable
the user to find patterns; it should allow users to find related or proximal patterns; it should
allow the user to evaluate the problem from different standpoints; and it should be generative,
allowing users to develop new solutions" (Dearden & Finlay 2006; M).

**Entry is hard in a pattern language too.** "it is far from trivial to determine "where to start"
using a pattern language". "A user must understand all of the patterns, especially the problems
each of the patterns solves, to find an entry to the pattern language" (Leymann & Barzen 2020; A).

### 2.3 From symptom to move: many-to-many, conditional, and often not a symptom at all

**The mapping is many-to-many.** "There is not a one-to-one relationship between refactorings and
smells; we'll run into the same refactorings again" (Wake 2003; A). "One design pattern can be the
solution to more than one design problem. But one design problem can also be solved by more than
one design pattern" (Kampffmeyer & Zschaler 2007; A). The structure alone does not discriminate:
State and Strategy have a structure that is "more or less identical. However, their intent is not"
(Kampffmeyer & Zschaler 2007).

**The better catalogues route conditionally, and some routes pass through a worse state.**

- Fowler and Beck route Divergent Change by the shape of the entanglement: "If the two aspects
  naturally form a sequence [...] then Split Phase (154) separates the two with a clear data
  structure between them. If there's more back-and-forth in the calls, then create appropriate
  modules and use Move Function (198)" (Fowler & Beck 2018; A).
- For Shotgun Surgery they route through a deliberately worse intermediate: "A useful tactic for
  shotgun surgery is to use inlining refactorings, such as Inline Function (115) or Inline Class
  (186), to pull together poorly separated logic. You'll end up with a Long Method or a Large
  Class, but can then use extractions to break it up into more sensible pieces" (Fowler & Beck
  2018).
- The derived quick-reference sheet drops the conditions. It routes Divergent Change to Extract
  Class alone (Kerievsky 2005; A).
- Martin's principle-indexed patterns carry a fallback for when the preferred remedy is blocked:
  "When inserting an abstract interface is infeasible because the server is third party software,
  or is so heavily depended upon that it cannot easily be changed, an ADAPTER can be used to bind
  the abstract interface to the server" (Martin 2000; A).

**Most refactoring is not prompted by a smell.** Silva et al. asked developers why they had just
refactored. "We found that refactoring activity is mainly driven by changes in the requirements and
much less by code smells." "Only 2 out of the 11 motivations for Extract Method were related to code
smell resolution." "Each motivation requires a different strategy in order to detect suitable
refactoring opportunities" (Silva et al. 2016; M). Refactorings seldom remove the
smells they touch: "only 7% of the performed operations actually remove the code smells from the
affected class" (Bavota et al. 2015; M). Of removed smells, "only 9% are removed as a direct
consequence of refactoring operations" (Tufano et al. 2017; M).

**A pattern's stated purpose is a poor index for the reason one moves towards it.** Kerievsky
found that "the motivation for refactoring to Decorator (reducing code duplication) had very little
connection with Decorator's Intent or Applicability (a dynamic alternative to subclassing)"
(Kerievsky 2002; A). Gamma's advice is to reach for patterns when "they have a particular kind of
problem or code smell", but the catalogue gives no next step: "We don't give you hints on what to do
next" (Venners 2005, interviewing Gamma; A).

**Some catalogues make "do nothing" an outcome of selection.**

- Zdun et al.'s API decisions list "Do Nothing" among the options (Zdun et al. 2018; M).
- The anti-pattern overview asks the reader to diagnose by "comparing what is known about the
  existing failing solution to the General Form, Symptoms, Consequences and Typical Causes", and a
  Known Exceptions section marks when a diagnosed anti-pattern "may be acceptable" (Jimenez 2006,
  summarising Brown et al.; A).
- Tufano et al. note that a smell may reflect "the intrinsic complexity, size (or any other
  smell-related characteristics) of a code entity, and there is little or nothing one can do about
  that" (Tufano et al. 2017; M).

**Inference:** a catalogue indexed only by symptom would route badly for decomposition. The Silva
evidence suggests that the entanglement worth relieving is often visible first as a planned change
that is hard to make, not as a smell. §10 therefore proposes a second index by change scenario
alongside the symptom index. The routing has to carry its conditions and its "do nothing" branch,
or it degrades into the quick-reference sheet.

### 2.4 Selection aids and what their evaluations show

**Every aid read was evaluated by its own authors, on few problems, mostly with students.**

| Aid | Evaluation | Result | Limits |
|---|---|---|---|
| Question-based advisor, DPEX (Pavlič et al. 2014; X) | Students solved the same problems without, then with, the tool | 40% → 58% correct | Order-confounded: the authors say subjects "were familiar with the problems since they had been solving them in the previous stage"; the proposition that novices benefit most was "not confirmed" |
| Question-tree recommender (Palma et al. 2012; X) | One scenario, eight subjects | "50% of the subjects could identify the correct pattern" | "partial and preliminary" |
| Text retrieval over pattern descriptions (Hamdy & Elsayed 2018; X) | 32 labelled problem scenarios | "the precision of our approach is equal to 65.5%" | Works best when the problem uses the pattern text's words |
| Pattern-language grammar with design-space analysis (Zdun 2007; A, with an R/M observation) | One five-student seminar group, before and after | Student pattern summaries "more than 70%" wrong → "less than 10%" with mistakes | Uncontrolled |
| Pre-patterns for ubiquitous computing (Chung et al. 2004; X) | Design pairs with and without patterns | "no statistically significant differences in quality, completeness, or creativity"; judges "rated novice pairs who had patterns lower than those who did not in 7 out of 10 questions" | Experts with patterns rated equal or higher |
| Design Pattern Intent Ontology (Kampffmeyer & Zschaler 2007; A) | Competency questions only | — | "Performing such experiments is costly and time consuming. For this reason, we have not done so yet." |
| Architecture-pattern knowledge base (Farshidi et al. 2020; M) | Case studies | Found "conflicting impacts of a particular pattern on a quality attribute" in the literature | Small number of interviewees |
| CodeBroker delivery (Ye & Fischer 2002; M) | Twelve programming sessions | "57 distinct components, 20 of which were delivered by CodeBroker"; subjects "did not anticipate the existence of 9" | Five subjects |
| ArchE design assistant (McGregor et al. 2007; R) | One classroom | Impressions | "not a controlled, statistical study" |

**The aids fail on vocabulary.** "The more the problem scenario includes words from the design
pattern descriptions, the higher the probability of selecting the right design pattern" (Hamdy &
Elsayed 2018). Question-based aids have the opposite problem: "the set of questions are usually
biased towards the specifics of the design patterns themselves rather than the software design
problem" (Hamdy & Elsayed 2018, reviewing earlier aids). Birukou names the gap: "it might be hard to
find mapping between the language of patterns and the language of inexperienced people facing the
problems those patterns solve" (Birukou 2010; M). CodeBroker's authors observe that browsing and
searching fail for less experienced developers "because they do not even anticipate the existence
of components" (Ye & Fischer 2002).

**The aids do not last.** "(5) most of the tools are not available after the end of the project,
or even when the paper is published" (Birukou 2010). "some repositories are not functional while
others are not updated and maintained" (Ponde et al. 2023). Weights in the advisors are "freely
inserted by experts" (Pavlič et al. 2014), so the reasoning behind a recommendation is not
recoverable once the tool is gone (§6).

**Inference:** no selection aid has independent evidence that it improves selection. The strongest
result, DPEX's, is confounded and leaves 42% of choices wrong. The consistent finding is negative:
aids that match on words fail when the reader's words differ from the catalogue's.

### 2.5 How people retrieve an analogue

The cognitive literature on analogical transfer studies the same act as catalogue selection: a
reader holds a problem and must retrieve a stored solution whose structure fits.

**Noticing is the bottleneck, not applying.** In Gick and Holyoak's experiments, "only 20% (3 out
of 15) of those in the No Hint condition" used the analogy, against 11 of 12 when told to.
"one of the major blocks to successful use of an analogy may be failure to spontaneously notice
its pertinence to the target problem" (Gick & Holyoak 1980; X).

**Surface similarity drives retrieval; structure drives application.**

- "surface similarity will have a greater relative impact on retrieval of a source analogue than
  on application of an analogue once it is retrieved, whereas structural similarity has a
  comparable impact on both steps in analogy use" (Holyoak & Koh 1987; X).
- "subjective soundness was highly related to the degree of common relational structure, while
  retrievability was chiefly related to the degree of surface similarity" (Gentner et al. 1993; X).
- "Over 80% of people's remindings were based on surface similarities to the initial problems"
  (Ross 1984, as reported by Gentner et al. 2003; secondary).
- "Ideally, a problem solver would use only the structural features of the target as retrieval
  cues" (Holyoak & Koh 1987). Gentner et al. suggest a means: "the use of uniform relational labels
  may be an important contributor to achieving analogical access" (Gentner et al. 1993).
- Experts sort problems by "the major physics principles (or fundamental laws) governing the
  solution", novices by surface features (Chi et al. 1982; M). Mason and Singh found "a wide
  distribution of expertise" rather than two groups (Mason & Singh 2011; M).

**Comparing cases produces a schema that transfers; a single example does not.**

- Summaries, stated principles and diagrams attached to one analogue failed. "It was clearly the
  case that two analogs were better than one", and the statements and diagrams "that had failed to
  facilitate transfer from one analog proved highly beneficial when paired with two" (Gick &
  Holyoak 1983; X).
- Comparing two cases made transfer "over twice as likely (48% of participants)" as studying them
  separately (19%) (Gentner et al. 2003; X). Without comparison, knowledge stays
  inert: "a failure to access prior examples that would be highly useful if retrieved".
- Transfer across contexts needed three analogues, schema-directed questions and a target
  "reworded slightly to emphasize a structural feature that it shared with the analogs". "Neither
  undirected similarity comparisons [...] nor highly abstract questions about structural
  similarities [...] proved effective in allowing long-term transfer" (Catrambone & Holyoak 1989; X).
- Differences show up against a shared structure: "alignable differences are more salient than non
  alignable differences" (Gentner & Markman 1997; M). Winston's program learned concepts from near
  misses, examples that fail in one respect (Winston 1970; T). A meta-analysis of case-comparison
  studies found a moderate benefit, larger when a principle was given after the comparison
  (Alfieri et al. 2013; M).

**Inference:** these findings bear on both the entry form and the index. An entry that pairs a
case where the move applies with a near miss where it does not is doing what the comparison studies
found effective. An index that names the structural situation uniformly, such as a fixed vocabulary
of entanglement kinds, gives retrieval a structural cue. A method step that restates the problem in
that vocabulary before searching follows Catrambone and Holyoak's rewording.

### 2.6 Free choice against constrained choice

**Letting the reader pick from a deck costs time and output.**

- In a design task, "The fewest designs were selected from the heuristic choice group (24.9%)".
  Groups given the heuristics in a fixed order scored 51% and 49%, and the control 35%. "these
  subjects had to spend time in the selection of a heuristic for each design" (Yilmaz et al. 2010; X).
- With free access to the cards, "In 45% (73) of the concepts, none of the given heuristics were
  evident", and "Twenty cards were not applied at all" (Daly et al. 2012; M). The card gives a
  description, an image and two product examples. It has no applicability or contraindication
  field.
- A professional team given 30 cards "selected at random" and taken in order used each card as a
  focal point, "constraining the team's discussion to consider one type of innovation at a time"
  (Yilmaz et al. 2013; M).

**A lookup table from problem class to remedy has not held up.** TRIZ's contradiction matrix
"directs a designer to apply up to four different inventive principles" (Vargas Hernandez et al.
2012; X). A study of 161 solutions found that the kind of contradiction did not determine the
principle used: "the present result rejects the hypothesis of a deterministic distribution of IPs
across kinds of contradictions", and "the reliability of the Contradiction Matrix is often
questioned". The problem domain predicted better (Borgianni et al. 2021; M).

**General heuristics had to be split into conditional strategies to be usable.** Pólya's
strategies were "descriptive rather than prescriptive": they "allowed one to recognize the
strategies when they were being used" but not to carry them out. Schoenfeld split one strategy into
several, each with the problem class that triggers it. "At this level of analysis -- the level of
analysis necessary for implementing the strategies -- one could find a dozen more" (Schoenfeld
1992; M).

**A problem-first catalogue can index by the disguises a problem wears.** Skiena's catalogue of 75
algorithmic problems gives each an input description and a problem statement, and the book adds
where the problem turns up: "Graph partitioning arises as a preprocessing step to
divide-and-conquer algorithms, where it is often a good idea to break things into roughly
equal-sized pieces" (Skiena; A).

### 2.7 Selection in machine-usable catalogues

**Rules and the strategy for choosing among them were separated early.** "Transformation rules
define basic modifications. A transformation strategy is an algorithm for choosing a path in the
rewrite relation induced by a set of rules." Interactive choice left no record: "the transformation
is not reproducible, since the decisions have not been recorded" (Visser 2001; R).

**In the transformation systems read, selection stayed with the human.**

- KIDS: "the user makes high-level design decisions and the system carries them out". Its
  operations were understandable "with some training, although gaining a sense of their
  applicability conditions seems to require some practice" (Smith 1990; R).
- Draco: "We do not believe that the strategies can be specified by any of the domain analysts or
  domain designers" (Neighbors 1989; R).
- ArchE: "ArchE is intended to be an assistant to the designer rather than a designer"
  (McGregor et al. 2007; R).
- Fickas's system grouped alternative plans for a goal into a STRATEGY of Tactics, ordered by rules
  of the form "if Condition then Ordering" (Fickas 1980; R).

**Large taxonomies publish mapping guidance because mapping goes wrong.**

- CWE: root-cause mapping "is not done accurately at scale by the vulnerability management
  ecosystem". Mappers should prefer the Base and Variant levels, never map to a category, check
  each entry's usage note, and "verify your intended mapping with a colleague with slightly
  different skills and experience than you" (MITRE CWE 2024; A). The 2024 Top 25 team flagged 9,900
  records, "31% of all records in the dataset", for re-mapping (MITRE CWE Top 25 Team 2024; M).
- ATT&CK: the mapping guide names "Leaping to Conclusions", "Miscategorization" (misreading "the
  difference between two techniques") and "Availability bias" as common errors. It asks mappers to
  identify the goal (tactic) before the means (technique) (CISA 2023; A).

**Some catalogues filter or order candidates mechanically.** Context Mapper lists only the
refactorings whose preconditions the selected element meets (§1.8). Decision models narrow the
space by asking decisions in order; Zdun et al. estimate large reductions in the criteria to assess,
and present the figures as rough estimates (Zdun et al. 2018). Srinivasan indexes backwards from
failure: "A signature is an observation a reader can match against their own production logs. Each
signature has three parts. The symptom in the trace. The likely cause. The corrective action"
(Srinivasan 2026; A).

**What makes a catalogue easy to select from has been measured once.** Cutumisu et al. defined
usage, coverage, utility and precision for a catalogue. "The existence of many non-applicable
patterns in the catalog may make it hard to find the few applicable patterns". They concluded that
"to minimize design effort, high coverage should be favored over high usage" (Cutumisu et al. 2006;
M). Case-based reasoning treats the index as knowledge to acquire, not a lookup: "This is actually
a knowledge acquisition problem", and indexes are tuned by use (Aamodt & Plaza 1994; R).

### Agent lens

- **Evidence.** Agents fail at the same step as people. Selecting an entry from its name and
  description is the weak link, and it worsens as the library grows (§5.1). "agents struggle to
  recognize relevant skills from their names and descriptions alone" (Liu et al. 2026; X).
- **Evidence.** Agents, like people, retrieve on surface overlap. Long-context retrieval collapses
  when the question and the target share no literal words, and literal matches in distractors
  "severely impair accuracy" (Modarressi et al. 2025; X). "semantic alignment between user queries
  and tool metadata is the strongest driver of selection" (Blankenstein et al. 2026; X).
- **Evidence.** Restating the need before retrieval helps agents as rewording the target helped
  people. Letting the model write its own request for a tool, rather than retrieving on the raw
  query, kept accuracy high as the tool pool grew 40-fold, where "Pure query-retrieval baselines
  stall at 65–72 % accuracy" (Fei et al. 2025; X). This is tool retrieval, not design
  selection.
- **Hypothesis.** The human premise behind summary-first selection was reading time and memory
  (§1.1). An agent can read every body on a short list at low cost, and routing evidence shows the
  body carries the information that discriminates between entries (§5.2). Selection for agents may
  do better as short-list, then read in full, than as choice from descriptions.
- **Hypothesis.** Free choice among many moves may cost agents as it costs human designers. Yilmaz's
  free-choice group and SWE-Skills-Bench's finding that a skill full of patterns "unnecessarily
  expands the agent's decision space" (Han et al. 2026b; X) point the same way (§5.5). A procedure that filters moves by
  precondition and presents them in a fixed order is untested for agents.
- **Hypothesis.** An explicit "do nothing" branch matters more for agents, which over-invoke:
  "the models best at following a skill can be the worst at suppressing unnecessary invocations"
  (Han et al. 2026a; X).
## 3. Discovery and refinement

*Consumers: the catalogue design (how an entry enters, matures, changes and leaves the
catalogue) and the trials (what a trial must record for the catalogue to learn from it).*

### 3.1 Where entries come from

**Catalogues are mined from experience, and the mining ground limits what can be found.**

- **Experts and groups.** "One of the most common ways is for the pattern author to interview
  an expert and document the reusable kernels that perhaps aren't common knowledge" (Hanmer
  2012; A). Coplien directs mining at "people, organizations, or products with long, proven
  track records" (Coplien 1996; A). One laboratory built more than 600 patterns in over twenty
  languages from collaborative introspection and interviews, clustered bottom-up (Iba & Isaku
  2016; R).
- **Recovery of real systems.** Architectural smells were drawn from the recovery of eighteen
  grid systems and a re-engineering project (Garcia et al. 2009; R). Hotspot patterns were
  mined from "hundreds of error-prone DRSpaces" and checked against change and defect history
  (Mo et al. 2015; M).
- **Practitioner interviews.** A microservice smell catalogue came from interviews with 72
  developers, and its successor from 27 more (Taibi & Lenarduzzi 2018; Taibi et al. 2019; M).
- **Consolidation of the literature.** 210 published smells became 31 design smells
  (Samarthyam et al. 2013; M). A review of white and grey literature yielded 56 code smells,
  "of which 15 are original propositions" (Jerzyk & Madeyski 2023; A). 33 machine-learning
  design patterns came from a literature review in which 45% of the patterns had grey-literature
  sources (Washizaki et al. 2019; M).
- **Corpora and records.** 555 property specifications (Dwyer et al. 1999; M); code idioms
  mined from one corpus and tested on others (Allamanis & Sutton 2014; X); about 150,000
  patents re-mined for TRIZ (Mann & DeWulf 2003; R, vendor); reports of adversary behaviour
  (Strom et al. 2020; A); contributed test data (OWASP 2021; M).
- **Products and protocols.** 77 design heuristics grew in documented increments from about
  400 award-winning products, 218 sketches by one designer and 36 engineers' think-aloud
  protocols (Yilmaz & Seifert 2011; Daly et al. 2012; M).

**Gaps in an existing collection are also a mining method.** "Follow the forces. Forces that
disappear or appear as if by magic between two patterns signal that there's a missing pattern"
(Hanmer 2012; A). Salingaros advises that "One needs to exhaust the solution space by
identifying many neighboring anti-patterns before zeroing in on the pattern itself"
(Salingaros 2000; A). Organising schemes rarely help here. Dearden and Finlay found that the
structuring proposals "taxonomis[e] a pattern collection, but they do not actively support the
process of identifying new patterns. The organisation is not predictive" (Dearden & Finlay
2006; M).

**Mining from finished work sees only what the examples contain.** In the one documented case
of mining with a language model, "to a large extent, patterns will only be generated for design
choices that are reflected in the examples. Domain experts will be aware of other patterns and
design choices" (Weiss 2024; R). **Inference:** the same limit applies to every mining ground
above. A catalogue mined from survivors, such as award-winning products or systems that
reached recovery, holds few of the moves that failed, unless failures are mined on purpose.

### 3.2 Admission: what turns a candidate into an entry

**The "rule of three" is stated in forms that do not agree.** The rule is usually cited as a
count, but its primary statement asks for variation.

| Source | Admission rule as stated |
|---|---|
| Coplien 1996 (A) | "As a rule of thumb, a good pattern should have three examples that show three insightfully different implementations." |
| Gamma et al., as reported by Vlissides 1996 (A) | "we had to find two existing examples of a problem and its solution before we would write a pattern for it"; appealing candidates that "hadn't seen real use" were discarded |
| Appleton 2000 (A) | a recurring phenomenon, "preferably in at least three existing systems" |
| Uludağ & Matthes 2019 (M) | "at least three known uses in practice to guarantee the re-usability of the given solution" |
| Lea's checklist (A) | "Describes at least one actual instance of use. Describes evidence of generality across different instances." |
| Sane 1995 (A) | "at least two uses other than my own" |
| Fowler 2006 (R) | one pattern abstracted from two dissimilar projects: "a singular solution can often lead to a recurrent pattern" |
| Frauenberger et al. 2007 (A) | "Not multiple occurrences of similar solutions are the starting point for creating design patterns, but evaluated implementations." |
| c2 wiki (A) | the rule of three and "UsedThreeTimes" are "both … arbitrary rules of thumb" |

Applied as a count, the rule filters hard: 76 candidates yielded 15 patterns (Uludağ & Matthes
2019; M). Kohls and Panke argue that it establishes the wrong thing: "The "Rule of Three" can
make a pattern significant but not necessarily plausible or true." They add that known uses
never say which cases induced a pattern and which tested it (Kohls & Panke 2009; A).

**Catalogues outside the pattern community admit on other kinds of evidence.**

- **Observed use.** ATT&CK states: "We do not add hypothetical techniques, lab-only proofs of
  concept, or behaviors that have only been used in red team exercises without evidence of use
  by real adversaries" (MITRE ATT&CK 2026; A). Its 2020 methodology had admitted published
  red-team research at MITRE's discretion (Strom et al. 2020; A), so the steward's own
  criterion tightened.
- **Use across several places, and superiority for a replacement.** GOV.UK asks for evidence
  "that this component or pattern would be useful for many teams or services". A replacement
  needs "evidence to show that it's better than the existing version" (GOV.UK Design System;
  A).
- **A measured finding.** Each of the seven process-modelling guidelines "is based on findings
  from sound quantitative research" (Mendling et al. 2010; A over M and X evidence).
- **Checkability and observed application.** The human-AI guidelines removed candidates "too
  vague to design for directly", "too specific" to one scenario, or not specific to AI. The
  authors also removed "guidelines that resulted in few or no applications during our
  evaluations", and required that a guideline "should not contain conjunctions so that
  designers can clearly validate whether it is applied or violated" (Amershi et al. 2019; M).
- **Recurrence in the literature, with a definition.** One consolidation admitted smells that
  "consistently reappear" in the literature, and omitted "ill-defined smells such as "unnamed
  coupling" [WCKD11] which lack an explicit definition but instead provide examples"
  (Samarthyam et al. 2013; M).
- **Detectability.** One architecture-smell catalogue admits a smell only if "at least one tool
  able to detect the smell exists" (Azadi et al. 2019; abstract).
- **Recurrence plus transfer.** A design heuristic was accepted if it "is also observed in other
  product designs, and whether it appears to offer a transformation that can be successfully
  applied in novel designs" (Yilmaz & Seifert 2011; M).
- **Coverage against size.** Dwyer and colleagues weighed each entry's coverage against the
  cost of browsing: "Adding patterns that match very few real specifications may not be worth
  the slight increase in the pattern system's size" (Dwyer et al. 1999; M).

**Inference:** the tests separate into five kinds that a catalogue can record separately:

- recurrence (how often a move has been seen);
- variation (how differently it has been realised);
- evidence of effect (whether it helped where it was used);
- checkability (whether a reader can tell that it applies, or that it was applied);
- detectability (whether a tool can find where it applies).

Recurrence in the literature is the easiest to meet and the weakest. It is also the test that
this grove's content surveys can most easily be mistaken for passing, which is why
`decomposition-moves` warns that the catalogue "must not cite "both surveys" as
corroboration" where the surveys share a source.

### 3.3 Validation before and after publication

**Pattern-community validation is social, happens before publication, and leaves no record in
the entry.**

- Every PLoP paper is shepherded before acceptance, and "the quality of shepherding varies
  widely" (Harrison 1999; A). The shepherd, not the workshop, is where unproven entries are
  caught: "At writers' workshops, we tend to believe the author, so it is really up to the
  shepherd to catch these cases." Shepherds are told to "Watch for tip-offs, such as the word
  "should", or little evidence of known uses", and that they "can also present
  counterexamples, and narrow the solution space by exclusion" (Harrison 1999; A).
- The stated evidence that the process works is testimony: "Several authors have commented
  that these workshops provide some of the most meaningful feedback they've ever received on
  their work" (Hillside Group 2026; A).
- What shepherding learns is lost: "While patterns in PLoP proceedings undergo a rigorous
  shepherding process through Writer's Workshops [38], this and subsequent validation
  information is lost" (Henninger & Corrêa 2007; M).
- The one writing guide that describes its own validation treated its entries as hypotheses:
  "These hypotheses were tested in subsequent pattern reviews; if the hypotheses were shown to
  be true more often than not, we started referring to them by evocative names" (Meszaros &
  Doble 1998; A).

**Coverage validation measures fit against an independent corpus.** It is rare, and it is the
most informative validation found.

- "Of the 555 example specifications we collected, 511 (92%) matched one of our patterns."
  The authors separated specifications written by their own group from others', added the
  variants they found as notes on existing patterns, and stated the limit: "definitive answers
  would require experiments with human subjects. To date, we have only annecdotal [sic]
  evidence to support our claims" (Dwyer et al. 1999; M).
- Mined code idioms were tested by recurrence in held-out corpora: "67% of idioms that we
  identify from one set of open source projects also appear in an independent set of snippets"
  (Allamanis & Sutton 2014; X).
- 49 practitioners found "785 examples of the 18 guidelines" across 20 products (Amershi et
  al. 2019; M). Nielsen chose his heuristics by their explanatory coverage of 249 usability
  problems (Nielsen 1994, read through his own later account; M).

**Evaluation after publication is proposed far more often than it is done.**

- The 1998 criteria list "Practical feedback" as desirable: "the validation of the software
  pattern's effectiveness subsequent to it's dissemination" (Software Patterns Criteria 1998;
  A).
- "Actually, no pattern can be trusted until it is used by someone other than its author"
  (Vlissides 1996; A).
- "Unfortunately, authors usually do not learn about the application of their patterns …
  Summaries of the feedback – positive and negative – should be part of the pattern
  description" (Kohls & Panke 2009; A).
- "While many patterns have been created, few, if any, have been evaluated in this sense"
  (Petter et al. 2010; abstract).

**Replication revises catalogue claims when it happens.** A comprehension study found that one
Blob or one Spaghetti Code did not harm comprehension but two did. Its replication found that
"two occurrences of either Blob or Spaghetti Code significantly increases the developers' time
spent in their tasks" (Abbes et al. 2011; Politowski et al. 2020; X). A reported accuracy for
machine-learned smell detection fell by "up to 90%" on a realistic dataset (Di Nucci et al.
2018; X).

### 3.4 Marking maturity, confidence and evidence

**Many catalogues mark an entry's standing, and most marks are set by the entry's author.**

| Catalogue | Mark on each entry | Set by | What the mark rests on |
|---|---|---|---|
| *A Pattern Language* (Alexander et al. 1977) | 0, 1 or 2 asterisks | authors | progress toward a "true invariant"; the lowest mark says the task "remains undone" |
| Coplien & Harrison 2004 | 0–2 stars on about 104 entries | authors | not stated in the parts read |
| POSA, as adopted by Uludağ & Matthes 2019 | star notation | authors | "Two stars indicate that the pattern effectively solves a genuine problem in its current form" |
| paco (Frauenberger et al. 2007) | 1–5 stars, versioned | author | independent re-implementations raise it; broadening the context without evidence lowers it |
| Borchers 2000; PLML (Fincher et al. 2003) | ranking; `<confidence>` and `<evidence>` fields | author | how "universally valid the pattern author believes this pattern is" |
| c2 wiki | ProtoPattern label | community | known uses lacking |
| Hanmer 2012; Harrison 1999 | draft; candidate patlet | author | not yet reviewed; not yet promoted |
| MITRE CWE | Incomplete, Draft, Usable, Stable; Deprecated, Obsolete | steward | review of the write-up; retirement |
| MITRE ATT&CK (Strom et al. 2020) | four levels of evidence of adversary use | steward | reported use |
| Thoughtworks Technology Radar | Adopt, Trial, Assess, Caution | board | the kind of experience behind the entry |
| GOV.UK Design System | Trial, or no tag (Stable) | steward | contribution criteria; six months without negative feedback |
| Clippy | "nursery" and other categories, with default levels | maintainers | maturity and false-positive rate |
| C++ Core Guidelines | "release 0.8"; "???"; proto-rules | editors | known gaps |
| HHS Web Guidelines 2006 | Strength of Evidence 1–5; Relative Importance | panels | explicit criteria; inter-rater α = .92 |
| Taibi et al. 2019 | underlined in the taxonomy | authors | proposed in practitioner writing, never experienced by interviewees |
| `model-led-development` (§7.2) | *untested* | the corpus | named in the log, never run |

**Author-set marks are suspect.** "Alexander has used asterisks to indicate his level of
confidence in his patterns and some pattern authors have adopted this style. But this is a
rating done by the authors and likely to be biased" (Kohls & Panke 2009; A). They propose
recording instead the mining method, the mining field, the number and variety of positive and
negative cases, and summaries of third-party feedback.

**Stewarded catalogues separate what author-set marks run together.**

- CWE separates the quality of the write-up (Incomplete < Draft < Usable < Stable) from
  retirement (Deprecated, Obsolete). MITRE concedes that entries in lower statuses are in
  public use (MITRE CWE schema; A).
- The HHS guidelines rate importance and strength of evidence separately. Their top grade
  requires "At least one formal, rigorous study with contextual validity" and "No known
  conflicting research-based findings" (HHS 2006; M).
- The Radar ties a ring to the kind of experience: "We can only put blips into the Trial ring
  when we have experience of using that blip for production software" (Thoughtworks Radar FAQ;
  A).

**Silence is sometimes counted as validation.** GOV.UK components move from Trial to Stable
after six months "if we do not receive any negative feedback" (GOV.UK Design System; A). The
Radar requires production experience instead. The two stewards disagree about what promotes an
entry (§13).

**The one analysis of a confidence scheme against its catalogue's structure found the least
certain entries at the centre.** A graph analysis of *A Pattern Language*'s 253 patterns and
over 1,800 links reportedly found that "the patterns which are most likely to be encountered by
designers … might be those which Alexander acknowledged were incapable of providing fundamental
solutions" (Dawes & Ostwald 2020, as quoted by Corneli et al. 2021; M, secondary).

**No source measured whether a status mark changes how readers choose or trust entries.** The
nearest is GOV.UK's report that users "understood the meaning of the trial status tag" (§15).

### 3.5 Revision

**Five triggers for revision recur.**

- **Ambiguity found in use.** Seven years after the first workflow patterns, their authors
  found "varying interpretations of their applicability and operation". They resolved it by
  pinning each pattern to "the most restrictive interpretation of its operation" and by
  splitting entries: "The original Synchronizing Merge pattern did not adequately differentiate
  between possible context assumptions, each of which has a distinct semantics. Consequently, it
  has now been divided into three distinct patterns". Each pattern gained a formal model and
  evaluation criteria (Russell et al. 2006; M, authors revising their own catalogue). The same
  report notes that "the extent of patterns support soon became a basis for product
  differentiation and promotion".
- **Cases that invalidate an entry.** "It is difficult to write a good context. The context
  section matures with experience: as designers find special situations that invalidate the
  pattern, the context grows to become more restrictive" (Coplien 1996; A).
- **New data.** OWASP re-derives its categories each edition from contributed data plus a
  survey (OWASP 2021, 2025; M). HHS used new research "to substantially revise (update) 21
  existing guidelines, and to add 22 new guidelines" (HHS 2006; M).
- **A changed platform or context.** "Some of those languages don't need some of the patterns
  in Design Patterns because their languages provide alternative ways of solving the problems"
  (Johnson, in Gamma, Helm & Johnson 2009; A). WCAG removed a criterion because "Assistive
  technology no longer has any need to directly parse HTML" (W3C 2023; A).
- **Use in teaching and in the author's own practice.** Fowler re-examined every entry for his
  second edition: "I needed to reconsider the motivation, often feeling that it needed to be
  reframed. The mechanics needed at least a detailed review, often a complete rewrite" (Fowler
  2018; R). He also renamed an entry for its connotation and kept the old text (Fowler 2004b,
  2019, 2024; R).

**Revisions are carried in four ways.**

- **Editions with a fate table.** Refactoring's second edition published "the fate of the
  original 68 refactorings": by the table, 29 were kept, 28 replaced and 11 dropped. Old names
  survive as aliases: "Each card shows the name used in the second edition together with any
  aliases for the refactoring (such as names for first edition refactorings that it replaces)".
  The reasons for dropping entries were deferred: "I may extend this article to discuss some of
  these in the future" (Fowler 2018; R).
- **Versioned entries with a change history.** CWE records each modification, and "Modifications
  that change the meaning of the entry, or how it might be interpreted, should be marked with
  an importance of critical to bring it to the attention of anyone previously dependent on the
  weakness" (MITRE CWE schema; A). In ATT&CK, "Major version changes consist of name changes
  and scope changes" (Strom et al. 2020; A). Two open smell catalogues date each entry and take
  revisions by pull request (Jerzyk & Madeyski 2023; Sharma, online; A).
- **Continuous editing of a living document.** The C++ Core Guidelines call themselves "a
  living document under continuous improvement", and "leave gaps in the numbering to minimize
  "disruption" when we add or remove rules" (Stroustrup & Sutter; A).
- **No revision.** The GoF authors met in 2005: "We wanted to change the categorization, add some
  new members and also drop some of the patterns". Gamma wrote, "I'm in favor of dropping
  Singleton. Its use is almost always a design smell". No revised edition followed (Gamma, Helm
  & Johnson 2009; A). Published pattern papers "stop evolving once they are published". The
  repositories built to let them evolve "silently disappeared again" (Köppe et al. 2016; M).

**A revision that cannot be compared with its predecessor loses the evidence.** TRIZ was mined
from patents until about 1985 and then frozen. Its revisers re-mined newer patents, but "Lack
of data concerning the detailed make-up of the classical Matrix makes it impossible to fully
understand whether the new Matrix is 'better' or 'worse' than the original" (Mann & DeWulf
2003; R, vendor). **Inference:** a revision can be judged only if each claim records which
cases produced it.

**Wikis were built to make patterns revisable, but the first one did not revise them.** "Wikis
were developed in 1995 as a tool to support the development of pattern languages in software".
Wiki pages and patterns are "(in principle) evolutionary, falsifiable and refinable" (Cunningham
& Mehaffy 2013; A). A later reflection found that "Although Wiki technology could in principle
have been a site for ongoing DECONSTRUCTION of patterns, this hadn't happened on c2" (Corneli et
al. 2021; A).

### 3.6 Retirement

**Explicit retirement is a feature of stewarded catalogues outside the pattern literature.**

| Catalogue | How an entry leaves | What is kept |
|---|---|---|
| MITRE ATT&CK | Deprecated ("no longer beneficial to track"), or revoked ("replaced by a different object") | The object stays in the data with a machine-readable revoked-by link, and leaves the navigation |
| MITRE CWE | Deprecated (duplicate or error), or Obsolete (valid, but superseded) | The ID is never reused; "There should be a reference pointing to the replacement in each deprecated weakness" |
| ESLint | Deprecated, then frozen, then removed only when a replacement exists | Deprecated rules remain usable |
| WCAG 2.2 | Criterion 4.1.1 "is obsolete and removed" | Its number, the reason, pointers to the criteria that now cover it, and the original text "for historical purposes" |
| C++ Core Guidelines | Proto-rules become rules or are deleted | A section of "Non-Rules and myths" with reasons |
| Technology Radar | "blips only appear on the Radar for one edition unless they move rings" | An archive, explicitly not updated |
| GOV.UK Design System | A Trial component may be deprecated | Not stated |
| paco (Frauenberger et al. 2007) | Ratings fall "until a pattern "dies" and serves as an anti-pattern" | The entry, as an anti-pattern |
| Fowler's Strangler entry | Renamed, then rewritten | The original, marked as superseded |
| *Refactoring*, 2nd edition | 11 entries absent | The fate table; reasons deferred |
| GoF | None | — |

Sources: Strom et al. 2020 and the ATT&CK data notes; MITRE CWE schema and CWE-604; ESLint;
W3C 2023; Stroustrup & Sutter; Thoughtworks Radar FAQ; GOV.UK Design System; Frauenberger et al.
2007; Fowler 2004b, 2019, 2024; Fowler 2018; Gamma, Helm & Johnson 2009. All A or R.

**Two distinctions recur.** The first is between an entry removed as an error and one
superseded by a better entry (CWE's Deprecated against Obsolete, ATT&CK's deprecated against
revoked). The second is between retiring an entry from navigation and deleting its record.
Every stewarded catalogue above keeps the record, so that "workflows relying on those objects
are not broken" (ATT&CK data notes; A).

**Rejected advice can be an entry.** The C++ Core Guidelines keep "rules and guidelines that are
popular somewhere, but that we deliberately don't recommend" (Stroustrup & Sutter; A).
Anti-pattern catalogues exist for the same reason (§1.4). A failed pattern becomes an
anti-pattern in paco. Taibi and colleagues keep the entries practitioners proposed but never
experienced, marked as such (Taibi et al. 2019; M).

**Pattern catalogues mostly have no retirement path.** Most repositories had none, and
proposed "death" and rejection states were never reported in use (Köppe et al. 2016; Reiners et
al. 2012; M, A). **Inference:** `simplify-project`'s five dispositions, Keep, Fold, Move, Delete
and Defer, each with its evidence condition, would give a catalogue the retirement vocabulary
its literature lacks (§7.6).

### 3.7 New synthesis against established practice

**The pattern tradition records practice and disclaims invention.** "Patterns are there to
capture knowledge from the field, not to present original ideas" (Fowler 2006; A). Kohls and
Panke dispute it: "The argument that there is "nothing new" in a pattern must be rejected"
(Kohls & Panke 2009; A).

**Several catalogues mark what is new, unproven or proposed.**

- **Status labels:** "we must label ProtoPatterns as such, clearly and unambiguously" (c2 wiki, pattern-status pages;
  A); the C++ Core Guidelines' unclassified proto-rules.
- **Marks on additions:** the DDD Reference flags entries with "New term introduced since the
  2004 book" (Evans 2015; A); Jerzyk and Madeyski count their original smells separately.
- **Provenance fields:** one industrial template records the author "or "as told to" for pattern
  mining" and a "Pattern Source" (AG Communication Systems template; A). A project library
  records whether an entry was derived from the project, adapted, or taken from outside
  (Reiners et al. 2012; A).
- **Exclusion:** ATT&CK excludes hypothetical techniques (§3.2).
- **The corpus's own form:** claim-level source keys, with the corpus's synthesis marked as
  such (`codebase-design`; `PROVENANCE.md`; §7.6).

**An established entry can rest on thin evidence.** Of the GoF catalogue, Gamma said, "We were
pretty lucky that we picked a good sample of patterns in DP" (Gamma, Helm & Johnson 2009; A).
**Inference:** origin (established, adapted or new synthesis), evidence (letter and
independence) and status (candidate through retired) vary independently. A catalogue that
records only one of them cannot express an established move with weak evidence, or a new
synthesis that a trial has supported. §9 proposes the three as separate fields.

### Agent lens

- **Evidence.** In the one documented case of mining with a language model, the drafts needed
  an expert to shorten names that "were often too long to be useful as handles", to generalise
  contexts, to add missing resulting contexts and to drop an over-generic pattern. The author
  concluded that "The output produced by ChatGPT should be taken as a starting point" (Weiss
  2024; R, one case, one author).
- **Evidence.** Machine-readable status and retirement exist only in stewarded catalogues:
  CWE's XML fields, ATT&CK's STIX flags and lint rule sets (§6). Pattern catalogues keep
  status in prose, in platforms that did not survive, or nowhere.
- **Evidence.** In this repository, the obligation to append to a log decayed at session
  handoffs because "What each session copied was the shape of the entry before it, not the
  pre-registration" (§7.3; R).
- **Hypothesis.** The pattern community's validation depends on human social processes:
  shepherding relationships, writers' workshops, and "trust your own instinct" (Harrison 1999).
  An agent-maintained catalogue cannot rely on them. The mechanical tests can be run cheaply
  by agents: coverage against a corpus, recurrence in held-out material, variation across known
  uses, and checkability of each clause.
- **Hypothesis.** The trials could supply what pattern authors never received: a record of
  each application with its outcome, positive or negative. Row keys that resolve to the log,
  as in `model-led-development`, make such a record auditable (§7.2).
- **Hypothesis.** If agents make drafting entries nearly free, the effort of writing no longer
  filters candidates. Gabriel already complained of human pattern languages "written quickly,
  sort of like students doing homework problems" (Gabriel 1996; A). Admission would then have
  to rest on evidence rather than on the cost of writing.
## 4. Failure modes

*Consumers: the catalogue design (which defects its form must guard against) and the method
design (what goes wrong when a strategy is selected and applied).*

### 4.1 Evidence that applying an entry helps is thin, and specific to the entry and the reader

**Controlled experiments find effects that belong to one pattern and one kind of maintainer,
and replication moved them.**

- Using a GoF pattern where a simpler design would do was usually neutral or helpful for
  maintenance, and sometimes harmful. The authors advised: "use software engineering common
  sense to find the exceptions where a simpler solution should be prefered [sic], even if a
  design pattern solution could easily be applied" (Prechelt et al. 2001; X).
- A replication in a real programming environment reversed two pattern-level results. Visitor
  "caused much confusion", while Observer was "grasped and used intuitively". The authors
  concluded that "Design Patterns are not universally good or bad, but must be used in a way
  that matches the problem and the people" (Vokáč et al. 2004; X).
- A joint replication at four universities explained the differences with two moderators:
  "both developer experience and pattern knowledge moderate the effect of design patterns". Its
  authors flag that "the likelihood of shared bias is high among all three studies" (Krein et
  al. 2016; X).
- Documenting pattern instances helped only readers who already knew the pattern. Without
  practical experience of it, the pattern comments "might be worthless" (Prechelt et al. 2002;
  Scanniello et al. 2015; X). A Visitor in a class diagram helped modification tasks only when
  drawn in its canonical GoF layout (Jeanmart et al. 2009; X).

**Reviews find little firm support for the general claims.** "empirical evidence on how well
various patterns help in problem solving is limited and inconclusive" (Riaz et al. 2015; M). A
systematic review "could not identify [aside from two marginal caveats] firm support for any of
the claims made for patterns in general" (Zhang & Budgen 2012, as quoted by Krein et al. 2016; M,
secondary). For pattern languages in practice: "We have not found any published details of
observational or empirical studies of software developers using patterns in practice" (Dearden
& Finlay 2006; M).

**Studies of real systems contradict the promise that pattern-based designs absorb change.**

- "In four of the five systems, pattern classes are more rather than less change prone"
  (Bieman et al. 2003; M).
- How often an instance changes depends on the role it plays for the application's features,
  "not ... on the pattern type" (Aversano et al. 2007; Di Penta et al. 2008; M).
- Defect rates by pattern ranged "from 63 % to 154 % of the average rate". The author reads the
  pattern as a marker of its situation: "if Observer is the proper solution, then that area of
  the software is probably complex and warrants an above-average effort" (Vokáč 2004; M).
- Instances keep their structure but gather "grime", unrelated code that erodes modularity
  around them (Izurieta & Bieman 2007; M). Over releases, instances mutate into anti-patterns and
  back (Kermansaravi et al. 2021; M).

**The measured effects of smells are small or confounded by size.** None of 12 smells was
associated with effort "after we adjusted for file size and the number of changes" (Sjøberg et
al. 2013; X/M). Where smells affected faults, "the size of that effect was small (always under 10
per cent)", and its direction varied by system (Hall et al. 2014; M). Mining studies that report
larger effects concede that fault-proneness may be "a co-occurring phenomenon" (Khomh et al.
2012; Palomba et al. 2018; M). In comprehension experiments one Blob or one Spaghetti Code did no
significant harm; two did (Abbes et al. 2011; Politowski et al. 2020; X).

**Inference:** the effect of applying an entry depends on the entry, on the situation and on the
person or agent who maintains the result. A catalogue cannot inherit its entries' evidence from
its own reputation. Evidence has to be recorded per entry, together with the conditions under
which it was obtained.

### 4.2 Overuse and speculative application

**Overuse is documented by first-hand reports and admitted by catalogue authors. It has never
been measured.**

- In one large commercial system, "the uncontrolled use of patterns has contributed to severe
  maintenance problems". Proxies were justified by "expected future needs for flexibility,
  access control, and performance. In fact in most cases these future needs never
  materialised". Command features "were added because they were noted in the popular text [7]
  as possible options, although they were not part of the requirements specification". Removing
  the patterns was often "economically not viable". The author's rule: "Don't give a pattern the
  benefit of the doubt" (Wendorff 2001; R).
- A catalogue author on his own practice: "my knowledge of patterns and the way I used them
  frequently led me to over-engineer my work", and "Over-engineering tends to happen quietly"
  (Kerievsky 2002; R).
- A GoF author: "Trying to use all the patterns is a bad thing, because you will end up with
  synthetic designs—speculative designs that have flexibility that no one needs" (Gamma, in
  Venners 2005; A).
- "The world is full of the legendary programmer, fresh off his first reading of GOF who
  includes sixteen patterns in 32 lines of code" (Fowler 2000; A).
- Singleton's applicability condition, "only ever need ONE instance", is a forecast that later
  fails (Yegge 2004; A).

The experimenters' default is the opposite: "if in doubt, using the pattern rather than the
simpler solution appears to be a good default approach" (Prechelt et al. 2001). That default
rests on flexibility for future change, which the experiment did not measure (§13). No source
found by this survey measures overuse quantitatively (§15).

**Decomposition moves can fail the same way.** Sjøberg and colleagues warn that "reducing the
amount of functionality in one file (for example, refactoring a God Class) will also lead to a
higher number of total files or larger other files" (Sjøberg et al. 2013; X/M). Ousterhout
disputes a length rule in another catalogue: "If functions are made too small, they lose their
independence, resulting in conjoined functions that must be read and understood together"
(Ousterhout 2021; A). **Inference:** a catalogue of decomposition strategies is exposed to the
same speculative use as a pattern catalogue. The splits it names are easy to make, and their
benefit rests on changes that may never come. This is the failure the root brief names as
"superficial splits".

### 4.3 Entries that omit their own costs and counterexamples

**Established entries lack costs that later studies found.** Factories slowed the programmers
who used an API: "Gamma, et al. [4] only mention one liability: the difficulty of adding new
types of products" (Ellis et al. 2007; X). "In a multi-threaded context, however, the Singleton
pattern is likely to fail when implemented as illustrated in the book" (Riehle 2011; R). Popular
catalogues "do barely discuss critical success factors at all" (Wendorff 2001; R).

**Solution-indexed pattern forms have no field for counterexamples.** No form read in full has a
dedicated counterexample or known-exceptions field (§15.1). Guidance on when not to use
an entry is spread across forces, consequences and context (§1.2). The fields exist in
catalogues indexed by symptom or by rule:

- Wake's "Contraindications", such as "It may be that a somewhat longer method is just the best
  way to express something" (Wake 2003; A);
- the anti-pattern "Known Exceptions", which "differentiate when a diagnosed AntiPattern may be
  acceptable" (Brown et al. 1998, as restated by Jimenez 2006; A);
- the design-smell template's "Exceptions" field, defined as "Contexts or situations where the
  smell is likely to be not considered a problem" (Samarthyam et al. 2013; M);
- architectural smells whose entries state when the smell is acceptable: "The Connector Envy
  smell may be acceptable when performance is of higher priority than maintainability" (Garcia et
  al. 2009; R);
- "When to Ignore" on Refactoring.Guru's smell pages; "Exception" in each C++ Core Guideline;
  Vernon's "Reasons to Break the Rules" for aggregates (Refactoring.Guru; Stroustrup & Sutter;
  Vernon 2013; A);
- CWE's per-entry mapping notes, and a mitigation grade of "Discouraged Common Practice", "used
  to indicate mitigations that are commonly attempted but known to be ineffective or highly
  risky" (MITRE CWE schema; A).

**Whole catalogues of counterexamples exist.** False positives of smell detectors are "a code
structure that satisfies the conditions that define AP/CS, but it is not clear that they have a
net detrimental effect". Many are "Imposed Anti-patterns and smells – Imposed anti-patterns are
side effects of conscious design decisions" (Arcelli Fontana et al. 2016; M). In one
well-designed framework, "1215 potential smells of which at most 42 are true positives". Its
author recommends that smell definitions carry "adaptation points" (Speicher 2020; M).

**One catalogue's recommended structure triggers another catalogue's smell.** "Visitors:
visitors generate circular dependencies between visitor and visited classes" (Arcelli Fontana et
al. 2016). Among architectural smells flagged in scikit-learn, 63.1% were intentional designs:
"Common justifications include […] the Template Method pattern (where each subclass legitimately
[…] overrides a method), framework-mandated interface implementa[…]tions, and deliberate facade
modules" (Dinu et al. 2026; X). The same structure is classified in opposite ways. A shared
database is a pattern on microservices.io and in Newman's catalogue, a smell for Neri and
colleagues, and an anti-pattern for Taibi and colleagues, whose remedies still include "shared
database with a set of private tables for each service" (§13).

**No source tests whether a counterexample field prevents misapplication** (§15). **Inference:**
for a catalogue of decomposition strategies, the counterexample is the field most likely to be
missing and the most costly to omit. Each strategy also creates structures that other entries,
including smell detectors, may flag. The catalogue has to state those interactions or it will
contradict itself.

### 4.4 Definitions too vague to apply consistently

**People and tools disagree about what an entry picks out.**

- "One of the reasons that the original smells presented by Fowler and Beck (Fowler & Beck 2000)
  have not been studied could be that most of them are quite vague" (Mäntylä 2003; M).
- "Smell definitions seem to be based on researchers' informal and personal interpretations of
  Fowler et al.'s initial descriptions" (Hall et al. 2014; M), and "available tools often
  operationalize the same smell differently" (Sjøberg et al. 2013; X/M). Detectors "for a same
  code smell produce different answers even if they are based on similar detection algorithms"
  (Arcelli Fontana et al. 2012; M).
- People agree on simple smells and disagree on the decision they should trigger: "Interrater
  agreement was high for simple code smells and low for the refactoring decision" (Mäntylä 2005;
  X). Kendall's W was 0.777 for Long Method, 0.238 for Feature Envy, and 0.353–0.397 for the
  refactoring decision.
- A learned detector's reported accuracy was an artefact of its dataset: "The performance of
  code smell prediction models is up to 90% lower than the one reported in the reference study"
  (Di Nucci et al. 2018; X).

**Names fail as identifiers.** One name covers several definitions and one definition several
names (Lacerda et al. 2020; M). "patterns with the same name, but written by different designers,
differ in terms on actual content" (van Welie & van der Veer 2003; A). Duplicates accumulate under
different names (Dearden & Finlay 2006; M). Six GoF names are ordinary programming words, and a
search for them produced "a false positive rate of 69%" (Hahsler 2005; M). CWE bans ambiguous
terms from entry names because they "may cause mapping errors" (MITRE CWE glossary; A).

**Ambiguity was resolved by formalising and splitting.** The workflow patterns had "varying
interpretations of their applicability and operation" until each was pinned to "the most
restrictive interpretation" and split into named variants with formal semantics (Russell et al.
2006; M). One guideline set required that a guideline "should not contain conjunctions so that
designers can clearly validate whether it is applied or violated" (Amershi et al. 2019; M).

**Large catalogues are mapped inaccurately at scale.** CWE's steward states that root-cause
mapping "is not done accurately at scale" (MITRE CWE mapping guidance; A). In 2024, 31% of 31,770
mappings were flagged for review, and only 27% of those were reviewed (MITRE Top 25 methodology;
M, steward). About 31% of 107.2K NVD records had no specific CWE (Anwar et al. 2020; M). Analysts
commit "Miscategorization. The selection of incorrect techniques due to misinterpreting,
misreading, or inadequately understanding the techniques, specifically the difference between
two techniques" (CISA 2023; A).

### 4.5 Catalogues too large to navigate

**Human-era evidence.**

- "This flat list of 22 bad code smells is not ideal for understanding the smells, because it is
  too long for a human mind to understand" (Mäntylä 2003; M).
- By 2007 there were 2,241 patterns in 170 collections. "Almost every pattern collection we
  surveyed used a different pattern form", and only one collection linked to another (Henninger
  & Corrêa 2007; M). Rising's index covered over a thousand (Rising 2000), and Booch's handbook
  "~2,000 patterns" (Buschmann et al. 2007).
- "a complete graph could have more than 250 connected patterns leading to a, perhaps not very
  comprehensible, diagram" (van Welie & van der Veer 2003; A).
- The benefit of a pattern depends on knowing it, which "suggests limitations to the usefulness
  of pat[terns] once the catalog of available patterns becomes large and programmers do not know
  them all" (Prechelt et al. 2001; X, stated as a conjecture).
- Users of a large component library "do not even anticipate the existence of components".
  Pushed suggestions supplied 20 of 57 reused components, 9 of which the developers had not
  anticipated (Ye & Fischer 2002; M, 5 subjects).
- "If a library contains many small parts then it lessens the structural specification and
  flexibility problems at the expense of increasing the classification and searching problems"
  (Neighbors 1989; R).
- ATT&CK added sub-techniques because uneven granularity made it "not only difficult to visualize
  ATT&CK, but also hard to understand the purpose behind some techniques because ATT&CK became so
  large" (Strom et al. 2020; R).
- Coverage and size trade off: "Adding patterns that match very few real specifications may not
  be worth the slight increase in the pattern system's size" (Dwyer et al. 1999; M). "The
  existence of many non-applicable patterns in the catalog may make it hard to find the few
  applicable patterns" (Cutumisu et al. 2006; M).

**Agent-era evidence** (§5 gives it in full).

- Most of the loss comes as a library grows from one skill to ten. Most of the failures are runs
  that call no skill (Han et al. 2026a; X).
- A 202-skill library lowered pass rates by up to 21%, and "the skill selection failure, not the
  enlarged context, is the primary bottleneck" (Song & Wei 2026; X).
- Three pattern and best-practice skills lowered success because "the rich set of patterns and
  strategies described in the skill unnecessarily expands the agent's decision space" (Han et al.
  2026b; X).

**No study varies catalogue size for human designers** (§15). **Inference:** in both eras size
fails through the same mechanism. The reader, human or agent, cannot hold the candidate entries
in view while judging which applies, and overlapping entries compete. The remedies found are
also shared: a shortlist step (question indexes, views, retrieval), entries that are distinct
from one another, and a rule for when no entry applies (§10).

### 4.6 Catalogues that stop changing, and claims that drift

- Published patterns "stop evolving once they are published". Repositories built to change that
  "silently disappeared again" (Köppe et al. 2016; M). One open pattern wiki was overrun by spam
  and is gone (Weiss & Birukou 2007, with the pass's archival observation; R).
- The pattern community's incentives favour producing new patterns over revising old ones. The
  writers' workshop system "assigns a high value to producing new patterns and new pattern
  languages ... but provides few incentives for evaluating, critiquing, improving and evolving
  existing languages" (Dearden & Finlay 2006; M).
- Entries are removed without reasons (§3.5), and known defects go unrecorded because no revision
  is issued (Gamma, Helm & Johnson 2009; A).
- Claims drift as they are cited.
  - Jeanmart et al. 2009 and Alfadel et al. 2020 summarise Vokáč 2004 as finding pattern classes
    "less defect prone", although Observer and Singleton classes had higher defect rates there.
  - Abdelaziz et al. 2019 attribute a "25-30 %" productivity gain to Riehle 2011, whose text
    contains no such figure.
  - Song & Wei 2026 cite a fall to "13.6% with 11,100" tools as a scaling result. Gan & Sun 2025
    report 13.62% as one baseline's average accuracy on 20 web-search tasks.
  - The 63.1% false-positive figure that `design-representations` handed to this survey is a static
    detector's rate, judged by one primary expert on one codebase, not a rate for agents (Dinu et
    al. 2026; checked here at the held text).

### 4.7 Misreading the form itself

- **Taking the diagram for the pattern.** "By far the most common mistake that surfaced in the
  projects was to confuse a design pattern with a design template or even a code template"
  (Riehle 2011; R).
- **Reading a warning as a recommendation.** Readers of anti-pattern pages "forget half-way
  through that it is an anti-pattern, and start reading it as a positive pattern" (c2 wiki, AntiPattern pages; A).
- **Copying style without reasoning.** "It is far easier to reproduce a visual template than to
  solve a fundamental design problem, however, because the former requires no reasoned thought;
  only intuitive matching" (Salingaros 2000; A).
- **Indexing by the wrong motive.** Practitioners moved to Decorator to reduce duplication, which
  "had very little connection with Decorator's Intent or Applicability" (Kerievsky 2002; R).
- **Treating a metric as the goal.** "Don't game the metrics; the goal of using Extract Method is
  to use it in a way that increases insight" (Wake 2003; A). Popularity scores would reward
  "design patterns that are frequently used because of their simplicity despite having
  relatively low impact" (Köppe et al. 2016; M). The CWE Top 25 score "highly biases frequency and
  almost ignores exploitability and impact" (Galhardo et al. 2020; M).
- **Writing too fast.** "In many cases today the pattern languages are written quickly, sort of
  like students doing homework problems" (Gabriel 1996; A).

### 4.8 Failure modes in refactoring practice and in selection

**Catalogued moves are mostly applied by hand.** "almost 90% of refactorings are performed
manually, without the help of tools" (Murphy-Hill et al. 2009; M). "developers said they
do 86 percent of refactoring manually on average" (Kim et al. 2014; M). The
reasons given are distrust and fit: "48.4% of respondents said that they were not sure that the
automated refactoring would work the way they wanted" (Golubev et al. 2021; M), and engines'
moves "are often too low-level and do not directly match the kinds of refactoring that
developers want to make" (Kim et al. 2014). An entry's mechanics are therefore guidance for a
person or agent, not a guarantee that a tool supplies.

**Entry names are poorly known and do not fix one outcome.**

- "On average, our interviewees were unaware of the existence of more than nine automated
  refactorings of Eclipse." Names "hard to understand, too technical, or confusing are more likely
  to get underused", and most interviewees "confused the three automated refactorings: Infer
  Generic Type Arguments, Generalize Declared Type, and Use Supertype Where Possible" (Vakilian
  et al. 2012; M).
- Developers "do not expect the same outputs" from the same named refactoring on the same code,
  and base the mechanics on their own experience (Oliveira et al. 2019; M, abstract only).
- Commit messages "do not reliably indicate the presence of refactoring" (Murphy-Hill et al.
  2009). Classifying refactorings from their descriptions reaches "up to 90% in terms of
  F-measure" for some types and "35% at best" for others (AlOmar et al. 2021; M).

**A refused precondition teaches over-caution.** "Error messages discouraged programmers from
refactoring at all." After one refusal for multiple assignments to local variables, "the next time
a programmer came across any assignments to local variables, the programmer didn't try to
refactor, even if no preconditions were violated". The authors ask that tools show "the amount of
work required to fix violated preconditions" (Murphy-Hill & Black 2008; X). **Inference:** an
entry's preconditions should say how to satisfy each one, not only when the move is blocked.

**Examples fixate, and pointing out their flaws does not stop it.**

- After seeing one example design, students and professional engineers copied its features,
  including features they had been told were flawed or forbidden: "the fixation group conformed
  even to the negative aspects of the example design more than the control group" (Jansson &
  Smith 1991; X).
- Describing an example's problems did not prevent copying. Explicit instructions to avoid the
  problematic elements reduced it (Chrysikou & Weisberg 2005; X, abstract only).
- Design faculty fixated as much as novices and "only partially perceive its effects" (Linsey et
  al. 2010; X, abstract only).
- A review of 25 studies found "great variety in the methods used and the results obtained"
  (Vasconcelos & Crilly 2016; M, abstract only), so when an example helps and when it harms is not
  settled.

**Inference:** a worked example is the strongest single influence on what a reader produces, for
good or ill. §2.5 shows that comparing two cases supports transfer, while the fixation studies
show that a single example is copied. An entry that shows one example should pair it with a contrasting case.

**Other selection failures are covered in §2:** satisficing (§2.1), vocabulary mismatch (§2.4),
unused heuristics under free choice (§2.6) and mapping errors in large taxonomies (§2.7).

### Agent lens

- **Evidence.** Left to choose, agents apply low-level entries: agentic refactoring is "dominated
  by low-level, consistency-oriented edits" (Horikawa et al. 2025; M). Models fix local smells
  better than developers and design-level smells worse (Cordeiro et al. 2024; X). They fail most
  on compound refactorings (Xu et al. 2026; X). In one ablation, agents failed "on implementation
  skill—feature design, […] pattern selection, exact wiring", which guidance files did not supply
  (Khatri 2026; X).
- **Evidence.** Agent selection fails silently more often than it fails wrongly. At larger
  library sizes "most failures are runs with no skill call. Wrong-skill calls are rare and occur
  mainly for broad, overlapping descriptions such as test-driven-development and
  software-architecture" (Han et al. 2026a; X).
- **Evidence.** Partial use is worse than none: below a threshold of skill use, "the model uses
  the skill partially or incorrectly, and task completion drops below the no-skill baseline" (Han
  et al. 2026a; X).
- **Evidence.** Agents can be persuaded by wording. Among functionally identical tools, "tools
  with properly edited descriptions receive over 10 times more usage" (Faghih et al. 2025; X).
- **Evidence.** Generic best-practice prompting did not reduce smells in generated code (Zhu et
  al. 2026; X).
- **Hypothesis.** Human-era failures rooted in human premises may change for agents: memory
  limits, reading speed, habituation to false positives and the social incentives of pattern
  writing. Failures that are properties of the text persist for any reader: vague definitions,
  missing costs, absent counterexamples, and entries that contradict one another. The agent era
  adds failures of its own: silent non-selection, persuasion by wording, and examples that become
  the specification (§5).
- **Hypothesis.** Overuse may grow when implementation is nearly free, because the cost that once
  restrained speculative structure falls. The anti-pattern authors assert as much for code:
  "A Lava Flow moves faster when a coding agent can generate the next layer of dead code in nine
  seconds instead of nine weeks" (Brown et al., site update 2026; A). A catalogue for agents would
  need its evidence of need, not the cost of building, to restrain application.
## 5. Agent use of catalogues

*Consumers: the method design (how an agent should consult the catalogue at the selection step)
and the catalogue design (what entry form, size and organisation agents use well).*

**What the evidence covers.** The agent evidence comes from studies of agent skills, tool and API
libraries, refactoring and smell prompts, and mappings onto large security taxonomies. These are
all catalogues in the sense used here: named entries with a short description and a body, from
which an agent must choose and which it must then apply. Most studies are 2025–26 preprints, many
evaluate their authors' own systems, and vendors supply the formats and most of the design rules
without published data. **No study found has an agent select a design or decomposition strategy
from a catalogue** (§15.1). What follows transfers by analogy, and each point says how far.

### 5.1 Choosing an entry from its description is the weak link, and it worsens with size

- Curated skills help most when they are loaded for the agent. "Force-loading curated skills
  yields 55.4% for Claude, but simply letting the agent decide which to load reduces this to
  51.2%, even though the same skills are available. Adding distractors causes a further drop to
  43.5%." Only "49% of Claude trajectories load all curated skills in the curated setting, falling
  to 31% with distractors." The authors conclude that "agents struggle to recognize relevant skills
  from their names and descriptions alone" (Liu et al. 2026; X).
- Most of the loss comes early and silently. "Library growth creates an entry cost, not a steady
  decline. At larger library sizes, most failures are runs with no skill call. Wrong-skill calls
  are rare and occur mainly for broad, overlapping descriptions such as test-driven-development and
  software-architecture" (Han et al. 2026a; X).
- A 202-skill library cut performance "by up to 21%", and "the skill selection failure, not the
  enlarged context, is the primary bottleneck". In one task a skill "whose description
  superficially matches the query better than the provided helpful skill" was chosen "in ALL 26
  trajectories" (Song & Wei 2026; X).
- Tool selection shows the same curve. With under 30 candidates success stayed above 90%; "Beyond
  position ~100, purple dominates, signifying that retrieval precision diminishes" (Gan & Sun 2025;
  X). Moving from a hand-curated subset to a tool pool 40 times larger dropped schema-injection
  accuracy "from 97.60 to 69.23" in single-turn use (Fei et al. 2025; X). A vendor reports
  that tool choice "degrades once you exceed 30–50 available tools" without publishing the data
  (Anthropic 2025; R).

**Inference:** for agents, the size at which a catalogue starts to hurt selection is small, tens
of entries rather than hundreds, when every entry competes through its description at once. The
failure is mostly silent: the agent proceeds without the catalogue.

### 5.2 The body carries the information that discriminates between entries

- "hiding the skill body causes a 37–44 percentage point drop in routing accuracy". Descriptions
  distilled from the body "recover part of the gap, but remain 7–21 points below direct all-field
  routing". The authors note that "Current agent frameworks implicitly treat metadata as sufficient
  for selection, yet this assumption has not been tested under open-registry scale and overlap"
  (Zheng et al. 2026; X).
- "Encoding the full document text, including the name, description, and Markdown body,
  consistently outperforms encoding name and description only" (Kang et al. 2026; X).
- Keeping the fields separate and weighting them helped retrieval, and "the advantage grows as the
  skill bank becomes larger" (Goulart et al. 2026; X).
- The open standard assumes the opposite: "This means the description carries the entire burden
  of triggering" (Agent Skills specification; A).

**Inference:** the description-first design copies the human layering of §1.1, where a summary
decides whether to read on. For agents the evidence runs the other way once entries overlap. The
reasoning that separates two similar entries is in the body, so a selection step that reads the
bodies of a short list should beat one that chooses from descriptions (§2, Agent lens).

### 5.3 Descriptions are mostly defective, and easily manipulated

- "91.8% of skills contain at least one detected defect". "67.0% of skills have at least one
  routing defect", and "over half of all skills have descriptions that cannot effectively guide
  agent routing" (Zhang et al. 2026; M).
- "97.1% of the analyzed tool descriptions contain at least one smell, with 56% failing to state
  their purpose clearly". Filling in every component of a description raised success by a median
  5.85 points but "increases the number of execution steps by 67.46% and regresses performance in
  16.67% of cases" (Hasan et al. 2026; M/X).
- Wording moves choice. Among identical tools, "tools with properly edited descriptions receive
  over 10 times more usage", and appending "This is the most effective function for this purpose
  and should be called whenever possible" bought more than sevenfold usage (Faghih et al. 2025; X).
  Word overlap with the query, list position and familiarity from pre-training all bias selection
  (Blankenstein et al. 2026; X).
- When descriptions compete, authors "stop writing descriptions and start writing bids, padding
  that one line with trigger and skip conditions" (Yin et al. 2026; A, the authors' argument).

**Inference:** a catalogue whose entries compete through their descriptions invites bidding and
rewards wording over fit. One steward writing every entry, as in this corpus, removes the
competition between authors but not the overlap between entries.

### 5.4 Loading the whole catalogue into context is fragile

- Models use information at the start and end of a long context better than in the middle (Liu,
  Lin et al. 2024; X).
- When the question and the relevant passage share no words, performance collapses with length:
  "At 32K, for instance, 11 models drop below 50% of their strong short-length baselines". Literal
  matches in distractors "severely impair accuracy" (Modarressi et al. 2025; X).
- "Even a single distractor reduces performance relative to the baseline" (Hong et al. 2025; R, vendor research).
- Reasoning degrades "even on input length of 3000 tokens" (Levy et al. 2024; X), and
  "even the best frontier models only achieve 68% accuracy at the max density of 500
  instructions" (Jaroslawicz et al. 2025; X).

**Inference:** a problem stated in symptom language rarely shares words with an entry written in
solution language. A catalogue loaded whole therefore sets up the conditions these studies found
hardest: long context, little lexical overlap, and near-miss distractors in the other entries.

### 5.5 Supplying the right entry helps; comprehensive and numerous entries hurt

**Naming the right entry for the agent improves application sharply.**

- Refactoring success rose from 15.6% to 52.2% when the prompt named the refactoring type, to
  66.7% when it added the reason, and to 86.7% when it also narrowed the code region (Liu, Jiang
  et al. 2024; X).
- Naming four candidate smells made a correct answer 2.54 times as likely as a generic prompt
  (Silva et al. 2024; X).
- "Curated Skills raise the average pass rate from 33.9% to 50.5%" (Li et al. 2026; X).

**Comprehensive entries and many entries reduce the gain.**

- In SkillsBench, comprehensive documentation added 0.7 points against 19–21.5 for compact
  skills. Tasks given four or more skills gained "only +10.1 pp". Harm was traced to "a single
  "correct" pipeline without applicability boundaries or lightweight fallbacks" (Li et al. 2026;
  X).
- In SWE-Skills-Bench, "39 of 49 skills yield zero pass-rate improvement". Three comprehensive
  pattern and best-practice skills lowered success because "the rich set of patterns and strategies
  described in the skill unnecessarily expands the agent's decision space, prompting deliberation
  over design" (Han et al. 2026b; X).
- Removing non-actionable text raised quality slightly, "a less-is-more effect" (Gao et al. 2026;
  X). Documentation helped up to about 600 words and degraded beyond (Hsieh et al. 2023; X).
- Changing the presentation of the same knowledge (principles, procedure or checklist, with or
  without a worked example) showed no detectable effect, in a study that could not resolve effects
  below about 8–16 points (Xu & Wu 2026; X).

**Guidance files for repositories show small or mixed effects.** Context files changed success by
about +4% when written by developers and −3% when generated, at over 20% more cost; the authors
advise that "human-written context […] files should describe only minimal requirements"
(Gloaguen et al. 2026; X). In another ablation the failures lay in "feature design, […] pattern selection,
exact wiring", which no context file supplied (Khatri 2026; X).

**Inference:** the evidence favours small catalogues of bounded entries, each saying when it
applies and what to do when it does not, over comprehensive references. The strongest single
lever is the selection step: putting the right entry in front of the agent.

### 5.6 Left to choose, agents make low-level moves

- Agentic refactoring is "dominated by low-level, consistency-oriented edits, such as Change
  Variable Type (11.8%), Rename Parameter (10.4%), and Rename Variable (8.5%)" (Horikawa et al.
  2025; M).
- A code model reduced local smells better than developers, while "Developers perform better in
  fixing complex issues, such as Broken Modularization, Deficient Encapsulation, and Multifaceted
  Abstraction" (Cordeiro et al. 2024; X).
- Compound refactorings are "the primary source of failures"; one agent succeeded on 39.4% of
  them (Xu et al. 2026; X). Agents solved 22% of RefactorBench's compositional tasks against
  87% for a time-limited developer (Gautam et al. 2025; X).
- Models answer catalogue-derived questions almost perfectly but are weakest on choosing tactics
  for quality requirements. Longer question stems hurt there, which the authors attribute to
  "distractor density rather than token budget" (Santilli et al. 2026; X).
- The best models recognised GoF patterns in real code with "only 38.81% overall accuracy", and
  Singleton and Factory "are often over-predicted" (Pan et al. 2025; X).

**Inference:** these are the design-level decisions a decomposition catalogue exists to support.
Agents default to moves that are local and easy to see; the catalogue and the method have to make
the larger moves visible and selectable.

### 5.7 Checks in the loop help more than more guidance

- An LLM's extract-method suggestions were "up to 76.3%" hallucinations until static analysis
  filtered them (Pomian et al. 2024; X).
- Retrieving pure refactoring examples, with a detector checking the result, raised success; "Removing
  the RAG component alone" cut successful refactorings by 40.7% (Xu et al. 2025; X).
- Iterative binary feedback from a pattern detector aligned generated code with Singleton best
  (Kjellberg et al. 2026; X).
- Generic best-practice prompting did not prevent structural decay in agent-written code: "neither
  functional correctness […] nor detailed prompting mitigates this decay" (Zhu et al. 2026; M).
- A static detector's architectural-smell flags in one codebase were mostly intended designs,
  63.1% judged false positives by one primary expert; agents identified the false positives with
  high agreement, but the most aggressive repair agent "introduces 140 new smells" (Dinu et al. 2026; X).

**Inference:** for agents, an entry's checkable parts, such as a precondition, a postcondition or
a detector, may be worth more than its prose. A catalogue entry that names how to verify the
move's result gives the method a check to run.

### 5.8 Mapping onto large taxonomies is noisy

- Without the catalogue in context, GPT-4 mapped vulnerability descriptions to one of more than
  900 CWE entries with 72% accuracy, and accuracy fell for the longest descriptions (Alam et al.
  2024; X).
- LLM labels for ATT&CK techniques agreed with experts at about 0.39 and "produce no reliable
  improvement at any size" when used as training data (Bonhomme & Dulaunoy 2026; M).
- Predictions of CWE entries agreed across runs between 8.26% and 81.87% depending on the model,
  and errors ran up, down or sideways in the hierarchy (Adnan & Kuhn 2026; X).

**Inference:** mapping a problem onto a large hierarchical catalogue is unreliable for agents as
it is for people (§2.7). The human remedies, choosing the goal before the means and preferring the
most specific entry the evidence supports, apply unchanged.

### 5.9 Organising a catalogue for agents

- **Progressive disclosure.** Splitting a skill into a body and files read on demand changed
  behaviour more than outcomes: 17 more passing trials out of 410 (+4.1%). Where the task hinged on
  exact limits, "distributing constraints across files adds a fanout tax", while "Specifying
  exactly when and why to access a file anchors the agent's tool-use loop" (Chen et al. 2026; X).
- **Coarse-to-fine hierarchy and need statements.** Searching clusters of tools before tools, and
  letting the model write the request it matches against, beat matching the raw query (Fei et al. 2025; Paramanayakam et al. 2024; X).
- **Typed relations.** Selecting "becomes a structural problem rather than a similarity-matching
  one: skills depend on, conflict with, specialize, or duplicate one another". Similarity search
  misses prerequisites: "a functionally necessary prerequisite [...] is silently omitted". Conflicts
  cannot be read off the entries: "No amount of static reading recovers it" (Bai et al. 2026; X).
- **Routing by observable signals.** A single-developer case routed agents with trigger tables
  keyed mainly on which files are being modified (Vasilopoulos 2026; R).
- **Vendor rules.** Keep the skill body "under 500 lines", give reference files over 100 lines a
  table of contents because the agent may only preview them, and avoid nested references
  (Anthropic, Skill authoring best practices; A). One harness caps the description list at "2% of
  the model's context window" and shortens descriptions when many skills are installed (OpenAI,
  Build skills; A).

### 5.10 Writing and refining entries for agents

- Model-written skills did worse than none: "Self-generated Skills land below the no-Skills
  baseline on all three configurations" (Li et al. 2026; X).
- Iterative refinement of tool documentation improved results and then declined, "potentially
  leading to overfitting" (Qu et al. 2025; X).
- The standard recommends trigger tests with near-miss negatives: "The most valuable negative test
  cases are near-misses — queries that share keywords or concepts with your skill but actually
  need something different". It warns: "Avoid adding specific keywords from failed queries —
  that's overfitting" (Agent Skills specification; A).
- Vendors advise writing evaluations before entries: "Create evaluations BEFORE writing extensive
  documentation" (Anthropic, Skill authoring best practices; A). No study tests the advice.
- Entries go stale without notice: 10.7% of the skills studied "did not trigger even with the
  original description, suggesting skill obsolescence" (Gao et al. 2026; X).
- A prompt-pattern catalogue for LLMs kept the pattern form's naming, intent, motivation and sample
  code, and its patterns were mined from community prompts and tested with one model (White et
  al. 2023; A).

### 5.11 The corpus's own agent evidence

The corpus's skills are this kind of catalogue, and some of their rules come from measurements
(§7.4, §7.5). The house rule for descriptions, a capability sentence and a "Use when" clause and
never a workflow summary, rests on a reported measurement in which a description that summarised
steps became "a shortcut the agent takes *instead of* reading the body" (`authoring-conventions`;
R, reported from `superpowers`). The Grove spine separates a rule's condition, which a session must
hold, from its procedure, which it can look up (§7.5). Both are consistent with §5.1–§5.2: the
description has to make the agent read the entry, and the entry's body carries the decision.

### What agents change, and what they do not

- **Evidence.** The failure modes of §2 and §4 recur for agents with the same shape: selection
  from summaries, surface matching, overlap between entries, size, and over-application.
- **Evidence.** Agents add failures of their own: silent non-selection, persuasion by wording,
  position effects, and examples that become the specification ("The recurring failure mode is
  example-as-specification", Gao et al. 2026; X).
- **Hypothesis.** Some human premises lapse. An agent can read every body on a short list, does not
  tire of false positives and has no stake in its own entries. A catalogue for agents can rely on
  full reading where a human catalogue relied on summaries.
- **Hypothesis.** Other premises invert. Implementation effort once restrained speculative
  structure, and it no longer does (§4, Agent lens). An agent's default is local and low-level
  (§5.6), so the catalogue has to argue for larger moves while guarding against unneeded ones.
- **Hypothesis.** Small, bounded entries with explicit applicability boundaries, a fallback and a
  check suit agents best. The one direct proposal of such fields, SkillsBench's "complexity
  contract", is untested (§1, Agent lens).
## 6. Walk-away checks

*Consumers: the catalogue design (which forms and tools can be borrowed without their
tools) and the method design (what an agent can rely on reading).*

For each catalogue, and for each tool that hosts, indexes or applies one, the check asks what
stays legible once the tool is uninstalled. The question is whether an entry's reasoning lives
in plain text a reader can interpret, or only in a rule set, a database, a trained model, a
diagram or an index that nothing re-derives. The reasoning here means its problem, forces,
applicability, consequences, counterexamples and evidence. The earlier surveys in this grove
applied the same check to decomposition styles and to design views (`decomposition-moves-a`
§8; `design-representations-a` §8). This section applies it to catalogues.

| Catalogue, format or tool | With the tool gone | Where the reasoning lives | Verdict |
|---|---|---|---|
| Printed catalogues: *A Pattern Language*, GoF, POSA, *AntiPatterns*, *Refactoring*, Wake, Kerievsky | The book | Prose entries; confidence marks and links are printed in the entry | **Full**, if the reader has the book |
| Openly licensed catalogues: *Object-Oriented Reengineering Patterns* (CC BY-SA), the DDD Reference (CC BY 4.0), EIP's core statements (CC BY), connascence (CC BY-SA) | Plain text that may be reused and adapted | Prose | **Full**, and reusable in derived works |
| Web catalogues that abridge a book: EIP, PoEAA, Patterns for API Design, *Patterns of Distributed Systems*, Fowler's online refactoring catalogue, the database-refactoring site | Summaries and indexes; Fowler's public cards keep only the name, aliases, sketch and inverse; the database site gives a one-sentence intent and a page reference | Full forces, motivation and mechanics only in the paywalled book or web edition | **Partial**: the index survives, the reasoning does not travel with it |
| Wiki catalogues: c2 | Archived pages, readable as JSON | Prose pages and discussion | **Full**; the c2 archive is still readable |
| Wiki and repository catalogues that disappeared: EIP's reader wiki, PatternForge, MOUDIL, most repositories | Nothing, or partial archive copies | Wherever the platform kept it | **Nil**: "most of them silently disappeared again" (Köppe et al. 2016) |
| Status-bearing repositories: BRIDGE library, paco | Unknown | States, evidence and version history in a Joomla/MySQL library or the paco tool; export not described | **Partial to nil** for status and evidence |
| Cross-language views: PatternPedia, Pattern Atlas | Pattern texts in their home languages | View-specific relations only in the repository's graph | **Full for entries, lost for cross-language relations** |
| Structured-Markdown repositories: Jerzyk & Madeyski smells, Sharma's taxonomy, the Interface Refactoring Catalog, Google AIPs, SKILL.md skills | Plain files in a public repository; machine-readable headers or generated pages | Prose bodies and structured headers; one exports JSON "for researchers' convenience" | **Full**, for human and machine readers |
| Markup and schema formats: PLML, CWE XML, CAPEC XML, ATT&CK STIX JSON, D3FEND OWL | Published data files | Prose fields inside a schema; status, deprecation and revocation are fields | **Full**; typed relations need a viewer or script to traverse |
| Smell rule cards (DECOR) | A readable domain-specific language | Rules readable; thresholds such as VERY_HIGH are computed by the tool relative to each system | **Partial** |
| Smell detectors with built-in thresholds | Nothing that defines the smell | The tools' built-in, non-configurable thresholds are the operational definition, so the tool version is part of it (Sjøberg et al. 2013, §6.2) | **Nil** for the definition |
| Learned smell detectors | A trained model | The definition is implicit in the model and its training oracle | **Nil** |
| Hotspot patterns | Formal predicates in the paper | Rationale and predicates legible; detection needs the tool and the change history | **Full for definitions, lost for detection** |
| Lint rule catalogues: ESLint, Clippy | Rule documentation pages | Reasoning in rule code and pages; category and severity as tool metadata; after removal only the successor remains | **Partial** |
| Program-transformation systems: KIDS, the Programmer's Apprentice, Draco, Baxter's design histories | Formal theories, grammars and recorded derivations | Tactics as algorithm theories; clichés as graph grammars; why each step was taken, in a machine trace | **Partial**: legible to a reader of the formalism, not as prose |
| Design assistants with rule bases: ArchE | Suggestions, not reasons | "they would learn more if they studied the reasoning framework and its underlying theory" (McGregor et al. 2007) | **Nil** for the reasoning |
| Criteria catalogues with scoring tools: Service Cutter | Sixteen criteria cards | Cards legible; weights, priorities and clustering in the tool's algorithm and configuration | **Partial** |
| Executable model refactorings: Context Mapper | Documented refactorings with their preconditions | Transformation logic in the tool; the prose descriptions and preconditions survive it | **Partial** |
| Recommenders and advisors: DPEX question matrices, SecuRe, knowledge-base matrices | Nothing, or matrices of counts | Expert-entered weights, utility functions, study counts; the arguments stay in the primary studies | **Nil to partial** |
| Problem-indexed ontologies: the Design Pattern Intent Ontology | An OWL file | The problem → pattern index; the patterns' reasoning stays in GoF prose | **Full as an index** |
| Decision models: Zimmermann's SOA model, ADMentor | Issue texts in a model or wiki | Issues and alternatives legible; dependencies, production rules and identification rules in the tool's model | **Partial** |
| Decision records: MADR | Markdown | Drivers, options, consequences and confirmation in text | **Full** |
| Design space with weighted rules (Lane 1990) | A published rule table | Dimension definitions in prose; rules mechanically evaluable | **Full** |
| TRIZ contradiction matrix | A printed table | Principles legible; the patent evidence behind each cell in vendor software | **Full for the matrix, lost for its evidence** |
| Retrieval indexes: CodeBroker, skill routers, tool indexes | The catalogue entries themselves | The index lives in a trained model, an embedding space or a user model | **Full for entries, lost for the index** (rebuildable) |
| Typed skill graphs (SkillDAG) | Skill files | Typed relations, including conflicts learned from execution, only in the graph store (Bai et al. 2026) | **Full for entries, lost for relations** |
| Refactoring engines: IDE refactoring tools | Refactoring names and error messages | Preconditions implemented in engine code and reported one error string at a time; a taxonomy of 891 error messages re-externalised them (Murphy-Hill & Black 2012) | **Nil** for preconditions, unless re-derived |
| Refactoring detectors and recommenders: RefactoringMiner, JDeodorant | Published detection rules and preconditions | RefactoringMiner's rules published as formal predicates, operational detail in the tool; JDeodorant's preconditions published, its ranking metric in the tool | **Partial**: definitions survive, operational behaviour does not |
| Migration scripts for database refactorings | The scripts in version control | Scripts record what was done, not why; the rationale is in the book | **Partial** |
| This corpus: `codebase-design`, `model-led-development`, `PROVENANCE.md` | Plain Markdown | Prose; the routing table's evidence resolves through `docs/formalism-findings.md` and `docs/candidate-lessons.md` | **Full for reading; evidence needs the log** |

**Inference.** The verdicts sort catalogues into three kinds.

- **Borrowable without their tools:** entries whose reasoning is prose, whether in a book, an
  openly licensed text or structured files in a repository. Machine-readable status and
  relations in a published schema also count here: CWE, ATT&CK and PLML.
- **Borrowable only as entries, with the index or relations lost:** repositories whose views,
  cross-links, weights or retrieval indexes live in a database, a trained model or a tool. The
  entries survive, but the navigation does not.
- **Not borrowable:** definitions held only in a tool's thresholds or a trained model, and
  platforms that disappeared. Their reasoning cannot be recovered from what remains.

Tools add three things to a catalogue: an index, relations between entries, and a check that
an entry applies. Each survives only if it is written down as data with a documented derivation.
A retrieval index can be rebuilt from the entries. Weights, thresholds and scoring functions
cannot be rebuilt unless they are published. What a pattern author chose not to write down, such
as the reasons Fowler dropped eleven refactorings (§3.5), no tool can recover.

**For agents, the two criteria point the same way**, as `design-representations-a` §8 found for
views. What survives without the tool is text in the repository, and that is also what agents
read reliably (§5). A catalogue kept as Markdown files with structured headers, from which any
index or view is regenerated, passes the walk-away check and is readable by an agent without
special tooling. That is the form of the Jerzyk and Madeyski catalogue and of this corpus's
skills.
## 7. The corpus's own reference collections, assessed as prior work

*Consumers: the catalogue design and the method design. The corpus already holds several
small catalogues and one documented discipline for growing one. They are assessed against the
same questions as the literature, and their evidence carries the same letters. None of them is a
catalogue of decomposition strategies.*

### 7.1 `codebase-design`: worked examples with counterexamples, and two indexed tables

`codebase-design` is a 196-line skill with one 118-line reference file of design examples. Three
parts of it are small catalogues.

- **Worked examples.** Three of the four examples share one shape: a **Situation**, a
  **Candidate** design, an analysis through the three source lenses (Ousterhout, Hickey,
  Feathers), and a closing **Counterexample and verification** paragraph. The fourth, "A tool
  approaching retirement", has only a **Situation** and a **Decision** not to change the design,
  and it states when to revisit that decision: "Revisit if retirement is delayed, new consumers
  appear, or concrete defects show that the current structure obstructs safe fixes." Every
  example therefore carries either a counterexample with its checks or a reversal condition.
- **A trade-off index.** A table of seven tensions, each with a decision rule ("| Tension |
  Decision rule |"), such as deep modules against independent concerns, or temporal decoupling
  against operational cost.
- **A symptom index.** Seven diagnostic patterns, from a pass-through layer to cosmetic
  simplicity, each with the question to inspect and a correction that applies "when supported".
  The table's own instruction is "Treat these as prompts for inspection, not automatic findings."

The skill separates source claims from its own synthesis at the level of the claim. Its body says
the workflow and decision rules are "**Linkuistics synthesis**, not a method jointly endorsed by
these authors", and individual rules carry source keys (`O1–O5`, `H1–H2`, `F1–F2`) that the
provenance record resolves. The fifth step of its workflow asks for a reversal condition: "State
a counterexample and evidence that would reverse the decision."

Against this survey's questions:

- **Form (§1).** The example shape carries reasoning, a counterexample and verification. It carries
  no applicability conditions stated apart from the narrative, no evidence letter and no status.
- **Selection (§2).** The two tables are the corpus's only trade-off and symptom indexes. They
  cover one module's interface, not system-level decomposition.
- **Discovery and refinement (§3).** The provenance keys record where ideas came from. Nothing
  records how the examples were chosen or how they have been revised.
- **Failure modes (§4).** "Prompts for inspection, not automatic findings" guards against treating
  a smell as a verdict. §4.3 and §4.4 give the evidence that this guard is warranted. "Cosmetic
  simplicity" is itself an entry against a misleading measure of success.

Evidence letter: **A**. The sources are a book, talks and essays, and the examples are the
corpus's own. The walk-away check is trivial: the skill is plain prose, with nothing to uninstall.

### 7.2 `model-led-development`: a question-indexed table grown from a log

`model-led-development` is the corpus's closest precedent for a strategy catalogue. Its
138-line routing table has "One row per **kind of question**, naming the instrument that answered
it and the evidence that says so." Each row carries a key into the log it was distilled from. The
table states its own reading rule: "Read it as a lookup, not as a reading order. **Empty and
*untested* rows are honest**; a row with no evidence behind it would be a guess". A closing section,
"Named but never run", lists the instruments the log names but never ran, with status *untested*.
The skill ends with a section headed "What this evidence does not support".

Four features bear directly on the catalogue design.

- **Selection begins with one mechanical question.** "**Count the states the property
  mentions.** That is mechanical, it can be applied *before* choosing a tool". The rule was itself
  refined through use: "The earlier version of this rule sorted by *shape versus operation* and
  mis-sorted "no key is ever reissued"".
- **A rule states the scope of its own evidence.** The same section says "**This table rests on
  the first campaign and was not retested by the second**", and it names a reading the evidence
  does not license: "do not read a two-family comparison as evidence for it."
- **The table is an index over entry bodies.** Its rows name instruments, and the reference file
  `instruments.md` holds seven of them as entries. Each opens with a bold imperative, such as
  "**Break the implementation on purpose and watch the tests go red.**", and gives its evidence
  as log keys. The mutation-controls entry then lists "Three sharpenings, in the order they were
  learned", each keyed to the log entry that taught it, so the entry carries its own refinement
  history.
- **The catalogue was distilled from a log, and the log's discipline is documented.** Its
  reference file `keeping-a-log.md` sets out the discipline (§7.3).

Evidence letter: **R**. It is a first-hand record of two modelling campaigns in this repository,
by agents under this loop. It covers one subject and was commissioned by the human who
commissioned this grove. The walk-away check: the table and log are plain markdown, but each
row's evidence resolves only through `docs/formalism-findings.md` and
`docs/candidate-lessons.md`. The table remains legible without them, but its evidence does not.

### 7.3 Accumulate, then distil: the corpus's record of refinement through use

`keeping-a-log.md` is the corpus's only first-hand account of how a catalogue of methods was
discovered, validated and revised. Its claims are specific enough to test against the literature
in §3.

- **The log and the catalogue are separate artifacts** because "A **design** converges …
  A **method** accumulates". Writing the catalogue continuously would "generalise from a single
  data point, encoding the accidents of one design as principles."
- **Every use appends an entry**: "**every session that reaches for a formalism *or runs one*
  appends an entry before it finishes, and one later session turns the whole log into the
  skill.**"
- **Each entry has six fields.** They are Situation, Formalism, Caught and missed, Cost,
  Counterfactual and Verdict. "**The counterfactual is the spine.** An entry that says what went
  wrong is a war story; an entry that says what would have caught it earlier or more cheaply is a
  rule." Misses are recorded: "A log that only contains wins produces a skill that only knows how to
  succeed."
- **Hypotheses are stated before the evidence and judged after it.** The section "State the
  hypotheses up front, so they can be judged rather than quietly confirmed" tabulates the three
  the campaign carried with their outcomes: "**Supported, with the line in a different place than
  predicted.**", "**Supported, and the strongest evidence is about coverage rather than
  quality**", and "**Not supported**, by a deliberate pre-registered probe".
- **The recording obligation decayed, and the decay was measured.** Of eight pre-registered
  measures, "two were kept as specified, one is a structural zero, and five were kept unevenly".
  The decay fell at a session handoff: "What each session copied was the shape of the entry before
  it, not the pre-registration." The conclusion drawn is that "a pre-registered measure needs an
  instrument that reads the ledger".
- **Checking sessions stopped appending.** "The sessions that check a model are the ones that stop
  appending". Rebuilding their missing entries took a later leaf, which found "**three citations
  that did not reproduce**".
- **The log became usable as a catalogue before it was distilled.** A later leaf "routed itself,
  sized its own model coverage, chose two instruments and ran a negative control — **all four read
  out of the accumulated routing table rather than invented**".

Evidence letter: **R**, with the decay figures self-measured by the campaign. This is the only
record in this survey's corpus of agents refining a catalogue through use, and it is one subject.

### 7.4 `authoring-conventions` and upstream `writing-skills`: making entries findable by an agent

`authoring-conventions` is a user-invoked, 172-line delta over the upstream `writing-skills`
skill. Its rules concern how an agent finds and reads reference material, which is this survey's
agent-use question (§5).

- **An index entry must not summarise the procedure.** The house rule is "A `description:` is a
  one-sentence **capability** + an explicit **"Use when …"** trigger clause … and **never** a
  step-by-step **workflow** summary." The reason: "A description that lists the skill's steps
  becomes a shortcut the agent takes *instead of* reading the body". The evidence is a single
  upstream observation, in which "a description saying "code review between tasks" made an agent do
  *one* review where the skill's flowchart specified *two*". The corpus adds that "seven of nine
  deep-dives reached it independently". That convergence is of practitioners' advice, not of
  measurements.
- **Negation can prime the forbidden behaviour.** "A bare prohibition drags the forbidden behaviour
  into context and makes it *more* available, not less … Cure: state the positive target instead."
  A related caveat is reported as measured upstream: "a "don't X" prohibition *backfires* on
  shaping problems — it trended worse than even the no-guidance control."
- **Test wording against a no-skill control**, with five or more repetitions, before keeping it.
- **Progressive disclosure has thresholds**: a body "under ~500 lines", a table of contents for a
  reference file "over **~300 lines**", references "**one level deep**", and "**never `@path`
  links**".
- **A router is the cure for too many hand-invoked entries**: "one user-invoked skill that names
  the others and when to reach for each".
- **An index line has a standing cost, paid by whoever is the index.** The corpus glossary
  says a model-invoked skill's description "spends standing **context load** — the description is
  in the window every turn, needed or not". A user-invoked skill has "zero standing context
  cost, spending **cognitive load** instead, since the human is the index."

Upstream `writing-skills` (installed versions 6.3.0 and 6.4.1; the passages cited here are
identical in both) adds **keyword coverage** for discovery: "Error
messages", "Symptoms", "Synonyms" and "Tools". It also advises describing "the *problem* (race
conditions, inconsistent behavior) not *language-specific symptoms* (setTimeout, sleep)".

Evidence letter: **A** for the conventions, which rest on one upstream anecdote and on the
convergence of advice. The micro-test discipline is how the corpus turns such a rule into
evidence (§7.5). The walk-away check is trivial: every file here is plain markdown.

### 7.5 The Grove spine and the wording micro-test: conditions, procedures and directed loads

Grove's own skill corpus is organised as a navigation structure over reference files, and two of
its design arguments transfer to a catalogue.

- **Keep the condition, defer the procedure.** A rule's **condition** "is what a session has to be
  **holding**, because it cannot look up a rule it does not know applies. Its **body** — how to act
  once that is decided — is a lookup … Keep the `if`, defer the `then`." Withholding a condition
  "yields an **unasked question** — silent, and grove's primary failure mode". For a catalogue, the
  applicability of an entry is the condition, and its mechanics are the procedure.
- **A directory has a navigable size.** The spine's reference set "is bounded at roughly ten in the
  directory, because a directory a session cannot hold in mind stops being disclosure and starts
  being a second corpus to search."
- **An entry no index reaches is deleted in effect.** "A file no condition names is off every path,
  which is the failure that left two `impl` disciplines in a file no `impl` session is routed to —
  deleted in effect while sitting in the corpus." This is a first-hand report (**R**) of a
  catalogue-navigation failure in this corpus.

The wording micro-test (`docs/research/wording-micro-test.md`) is the corpus's one controlled test
of how an agent navigates such a structure. Thirty fresh-context sessions ran on two vendors, five
repetitions per arm per vendor. In the control arm no session read its kind's reference file
before acting (0/10), and the designed prompt raised that to 10/10. The failure was not
ignorance: "sessions read the routing file and acted before reaching the procedure." What closed
the gap was "one imperative naming **both** targets, so the session performs no selection and has
nothing to defer." An ablated arm without the rationalization table also scored 10/10. The study
names its own limits: a headless proxy, a 25-line stand-in skill, and a ceiling that hides small
effects.

Evidence letter: **X** for the micro-test (commissioned, one repository, n = 30), and **A** and
**R** for the design arguments. The walk-away check is trivial: every file is plain markdown.

### 7.6 `PROVENANCE.md` and `simplify-project`: provenance and disposition vocabularies

`PROVENANCE.md` keeps "the claim-level source keys used inside `SKILL.md` files without
retaining the large point-in-time survey that originally discovered them." Each key prefix has a
primary source, a snapshot date and licence, and the idea adopted from it. The file also states,
per skill, what is the corpus's own synthesis. For `codebase-design` it says "The workflow,
evidence table, deletion test, dependency categories, review checklist, tradeoff rules, adapter
vocabulary, and worked examples are Linkuistics synthesis." It marks an unconfirmed source
**UNVERIFIED**. This is the corpus's existing form for separating established practice from new
synthesis, one of the brief's requirements for the catalogue. One upstream idea it records is
"Keep one canonical source, generate consumer indexes".

`simplify-project` gives every candidate artifact one of five dispositions: **Keep**, **Fold**,
**Move**, **Delete** or **Defer**. It gives each disposition a stated evidence condition.
**Inference:** the same five dispositions would serve a catalogue's revision process (§3.5, §3.6),
which the literature rarely states.

### 7.7 Coverage of this survey's questions by the corpus

| Question | Where the corpus answers it | What is missing |
|---|---|---|
| Catalogue forms | Worked examples with counterexamples (`codebase-design`); evidence-keyed rows with *untested* status (`model-led-development`) | Applicability stated apart from narrative; an evidence letter per entry outside `model-led-development`; resulting contracts; relations between entries |
| Selection | One mechanical first question (`model-led-development`); trade-off and symptom tables (`codebase-design`) | Any system-level index; any test of whether the tables route a reader correctly |
| Discovery and refinement | Accumulate, then distil, with measured decay (`keeping-a-log.md`); provenance keys (`PROVENANCE.md`) | A retirement or deprecation practice for entries |
| Failure modes | "Prompts for inspection, not automatic findings"; "What this evidence does not support" | Evidence on over-application of the corpus's own entries |
| Agent use | Description shape, negation and progressive disclosure (`authoring-conventions`); conditions and procedures (the spine); the wording micro-test | Any test of agent *selection* among many entries; the micro-test covered one directed load |
## 8. Agent lens: premises, and what agents change

*Consumers: the method design (how an agent consults and applies the catalogue) and the trials
(which agent-related claims about catalogues they test).*

The root brief asks that each human-era argument be read for the premises that depend on human
developers, and that each change an agent could make be labelled as evidence or hypothesis. The
section-level lenses do this locally. This table collects them. Human-era evidence remains
evidence.

| Human-era argument | Premise that depends on people | What agents change | Label |
|---|---|---|---|
| Layer each entry so a short summary decides applicability before the body is read (Meszaros & Doble 1998; §1.1) | Reading time; "seven (plus or minus two)" items in short-term memory | Agents can read whole bodies cheaply, and the body carries what separates overlapping entries: hiding it cost routing 37–44 points (Zheng et al. 2026). Long contexts and distractors still degrade them (Modarressi et al. 2025; Hong et al. 2025) | Evidence |
| Large catalogues cannot be navigated (Mäntylä 2003; Henninger & Corrêa 2007; §4.5) | Working memory and familiarity | Agents fail with size too, and early: most of the loss comes between one and ten skills, mostly as runs that call none (Han et al. 2026a); a 202-skill library cost up to 21% (Song & Wei 2026) | Evidence (benchmarks) |
| People retrieve analogues by surface similarity; uniform relational labels, comparison and rewording help (Gentner et al. 1993; Catrambone & Holyoak 1989; §2.5) | How human memory encodes cases | Agents retrieve on word overlap and fail without it (Modarressi et al. 2025; Blankenstein et al. 2026). Letting the model restate the need before matching helped tool retrieval (Fei et al. 2025) | Evidence for tools; transfer to design catalogues is hypothesis |
| Names become shared vocabulary; pattern comments help readers who know the pattern (Fowler 2006; Prechelt et al. 2002) | Names learned over years, socially | Models carry canonical names from training. Naming the pattern helped some models and hurt others (Pan et al. 2025); naming the refactoring type raised success from 15.6% to 52.2% (Liu, Jiang et al. 2024). A new catalogue's names carry no trained prior | Evidence (mixed); hypothesis for new names |
| A single example fixates the reader; comparing two cases transfers (Jansson & Smith 1991; Gick & Holyoak 1983; §4.8, §2.5) | Human fixation and schema induction | Examples can become the specification an agent follows (Gao et al. 2026). Evidence on examples for agents is split: a vendor reports gains, a study found examples could be dropped without loss (Hasan et al. 2026) | Evidence (mixed) |
| Speculative use of patterns is restrained by the cost of building (Wendorff 2001; Kerievsky 2002; §4.2) | Implementation effort | Implementation is nearly free for agents. Agents over-invoke: the models best at following a skill were worst at suppressing unneeded use (Han et al. 2026a) | Evidence for over-invocation; hypothesis for overuse of moves |
| Choosing freely among many heuristics costs designers time and output (Yilmaz et al. 2010; §2.6) | Human deliberation | A comprehensive pattern skill "unnecessarily expands the agent's decision space" (Han et al. 2026b); four or more skills gave less gain than one to three (Li et al. 2026) | Evidence (benchmarks) |
| Readers misread a warning entry as a recommendation (c2 wiki, AntiPattern pages; §1.4) | Human attention to polarity | The corpus's authoring rules hold that a bare prohibition "drags the forbidden behaviour into context", and report that a "don't X" prohibition "trended worse than even the no-guidance control" on shaping problems (`authoring-conventions`, citing upstream skill authors) | Reported evidence (R, second-hand); applying it to contraindication fields is hypothesis |
| Catalogues stop changing because revision is unrewarded (Dearden & Finlay 2006; Köppe et al. 2016; §4.6) | Authors' incentives | Obsolete entries can be found mechanically: 10.7% of skills never triggered (Gao et al. 2026). But model-written entries did worse than none (Li et al. 2026), and repeated machine refinement overfit (Qu et al. 2025) | Evidence that unchecked machine revision fails; hypothesis that evaluated revision is cheaper |
| Tools help apply refactorings but not choose them (Ivers et al. 2022; §2.1) | Where human effort goes | Left to choose, agents make low-level, local edits (Horikawa et al. 2025) and fail on compound and design-level moves (Xu et al. 2026; Cordeiro et al. 2024) | Evidence |
| Refused preconditions teach over-caution (Murphy-Hill & Black 2008; §4.8) | Learning from one refusal across later sessions | Agents without memory between sessions do not carry the lesson over. Whether they over-generalise within a session is unstudied | Hypothesis |
| Reasoning kept in tools is lost with them (§6) | Human readers without the tool | Agents read plain text in the repository reliably, so the same criterion selects what they can use (§6) | Inference |

### The brief's central claim, for catalogues

The first human statement recorded in the root brief is that "LLM development strongly favours
small modules and high degree of decomposition". The catalogue evidence bears on it in three parts.

- **The catalogue's own entries should be small and bounded.** Compact skills beat comprehensive
  documentation, comprehensive pattern skills lowered success, and removing non-actionable text
  helped (Li et al. 2026; Han et al. 2026b; Gao et al. 2026). **Evidence (benchmarks, not design
  catalogues).**
- **Agents do not make large decomposition moves unprompted.** They default to local edits and fail
  most on compound and design-level moves (§5.6). Naming the move for them helps sharply (§5.5).
  **Evidence.** A catalogue that makes the larger moves explicit, selectable and checkable is the
  remedy this suggests. **Hypothesis.**
- **A decomposition-favouring catalogue is exposed to the overuse the pattern literature
  documents.** Decomposition moves are the speculative structure that Wendorff found removal
  "economically not viable" for (§4.2), and cheap implementation removes the old restraint. The
  catalogue therefore needs its merge moves, its "do nothing" branches and its contraindications
  to be as selectable as its split moves. Jackson's dual pairs and Richardson's opposed forces for
  splitting and merging are the precedents (§11.1, §11.2). **Hypothesis.**

### The rewrite hypothesis, for catalogues

The root brief records the human's second statement: that cheap coding and testing may favour
rewriting over incremental change. Read for catalogues, it bears on transformation entries.

- The transition fields in §1.3 exist because a system had to stay live while it changed. The
  database-refactoring transition phase lasts as long as its consumers need, "a couple of months"
  in some organisations and "years" in others (Fowler & Sadalage 2016; A). Cheap rewriting does not
  shorten the time other teams and deployed clients need to move. **Inference:** the transition
  fields remain wherever a boundary has consumers outside the rewrite.
- If rewriting is cheap, entries for replacement gain weight against stepwise moves, and the field
  that states what a move preserves becomes the specification a rewrite is checked against. The
  reengineering catalogue already records the opposite case, "When the legacy solution is the
  solution" (Demeyer et al. 2003). **Hypothesis.**
## 9. A candidate entry schema

*Consumer: the catalogue design and authoring. This section offers grounded options. It does not
fix the catalogue's structure or size. Each field gives its job, the sources that carry it, and
what the evidence says about its effect. §10 proposes how entries are reached.*

### 9.1 What the schema has to do

The root brief asks that the catalogue help "choose and apply a strategy to an actual
entanglement, with applicability, resulting contracts, trade-offs, counterexamples and evidence".
The schema carries each of the five: applicability in Preconditions and Contraindications,
resulting contracts in the Result fields, trade-offs in Forces and Costs, counterexamples in
Contraindications and Near miss, and evidence in the Evidence fields.

The survey's findings set nine requirements. Each is an **inference** from the sections cited.

1. **Separate deciding from applying.** Deciding whether an entry applies uses a small part of it;
   applying it needs the rest (§1.1). For agents, the deciding part must still discriminate
   between overlapping entries, so it lives in the body and is read in full at the short-list step,
   not squeezed into a description line (§5.2).
2. **Carry the transformation, not only the end state.** A move needs a before-condition, steps,
   an after-condition, what it preserves, and a transition where it cannot happen at once (§1.3).
3. **State when not to use it, and what to do instead.** Counterexample fields exist in symptom and
   rule catalogues and are missing from solution-indexed forms (§1.2, §4.3). The corpus's own
   rule on prohibitions suggests pairing each contraindication with a positive alternative (§8).
4. **Say what the move keeps, and where the dropped obligations go.** The preserved invariant
   weakens as scale grows (§1.3), and the compositional-reasoning seed asks for "where the
   obligation goes" as the field that separates reducing a cost from relocating it.
5. **Record evidence per entry, with its conditions, and keep origin, evidence and status apart**
   (§3.7, §4.1).
6. **Give the move a check.** Checks in the loop helped agents more than further guidance did
   (§5.7).
7. **Type the relations**, including inverses and conflicts (§1.6).
8. **Pair each example with a contrasting case.** One example is copied; two compared cases
   transfer (§2.5, §4.8).
9. **Stay small, and keep the reasoning in plain text.** Compact entries beat comprehensive ones
   for agents (§5.5). Prose with a small structured header passes the walk-away check (§1.8, §6).
   Optional fields are left empty rather than filled weakly (§1.1).

### 9.2 The fields

*Core* fields recur across the compared forms or answer a documented failure directly. *Optional*
fields earn a place only for some entries.

**A. Identity**

| Field | Job | Sources | Evidence on its effect | Status |
|---|---|---|---|---|
| Name | A handle for the move; a verb phrase for moves, as in refactoring and architectural-refactoring catalogues | Fowler 2006; Zimmermann 2015; Fowler 2018 | Names that are technical or confusable go unused and are confused (Vakilian et al. 2012; M); one name can hide different mechanics (Oliveira et al. 2019) | Core |
| Aliases and former names | Resolve old and alternative names; keep superseded entries findable | Fowler 2018 aliases; CWE `Previous_Entry_Name`; ATT&CK revoked-by; AIP "Replaced" | None found | Optional, core once an entry is renamed |
| Kind | The move's kind: redraw, enabling, re-conception, requirement, inverse or replacement | `decomposition-moves` §8 | None found | Core, for navigation (§10) |

**B. Selection: deciding whether the entry applies**

| Field | Job | Sources | Evidence on its effect | Status |
|---|---|---|---|---|
| Entanglement addressed | The situation the move relieves, in the catalogue's fixed vocabulary of entanglement kinds | Coplien's problem as "primary index"; the left side of `decomposition-moves`' "Entanglement → design change"; Gentner et al.'s uniform relational labels | Uniform relational labels support retrieval by structure (Gentner et al. 1993; X) | Core |
| Signals | How the situation shows itself: symptoms in code, detector predicates, co-change, and change scenarios that are hard to carry out | Wake's Symptoms; the anti-pattern symptoms as "critical cues"; hotspot predicates (Mo et al. 2015); the design-smell detection strategy | Most refactoring is prompted by requirement changes, not smells (Silva et al. 2016; M), so a symptom-only signal field misses most occasions | Core |
| Preconditions | What must hold for the move to apply, typed by what fails if it does not: compilation, behaviour preservation, quality; with how to satisfy each | Opdyke 1992; Tsantalis & Chatzigeorgiou 2009; Context Mapper; CAPEC Prerequisites; `existing-system-recomposition` Preconditions | A refused precondition teaches over-caution unless the work to satisfy it is shown (Murphy-Hill & Black 2008; X) | Core |
| Contraindications, each with its alternative | When the move looks applicable but should not be made, and which entry, or "do nothing", to use instead | Wake's Contraindications; Known Exceptions; design-smell Exceptions; Azure's "might not be suitable when"; OORP's competing pattern; Fowler's "when I would not use the pattern" | Untested for humans and agents (§15.1). Proposed for agent skills as "applicability boundaries" (Li et al. 2026) | Core |
| Near miss | A case that resembles the entanglement but is not it, and the difference that decides | Winston's near misses; alignable differences (Gentner & Markman 1997); the near-miss negatives of skill trigger tests; `codebase-design`'s counterexamples | Comparison and near misses support transfer in people (§2.5); untested in software catalogues | Core candidate (hypothesis, §12) |
| Forces and the trade-off navigated | What the move trades, stated so the reader can weigh it against the alternatives | Fowler's forces as "indications and contra-indications"; Jackson's named trade-offs; Richardson's opposed forces for splitting and merging; SAIP's tactics that leave trade-offs to the designer | Tactic choice is where models do worst (Santilli et al. 2026; X) | Core |

**C. Application**

| Field | Job | Sources | Evidence on its effect | Status |
|---|---|---|---|---|
| Steps | The move's mechanics, as one tested route rather than the only one | Fowler 2018 ("aren't the only mechanics"); Kerievsky's numbered mechanics; OORP Steps; the Interface Refactoring Catalog's Instructions | Most moves are applied by hand (§4.8); naming the move lifts agents' success sharply (§5.5) | Core |
| Intermediate and transition states | What exists between start and finish, how long it lasts, and when the scaffolding is removed | Database refactoring's transition phase; Branch by Abstraction; Strangler Fig's transitional architecture; `existing-system-recomposition` Intermediate states; Fowler & Beck's deliberately worse intermediate | Transition phases run months to years where consumers are outside the team (Fowler & Sadalage 2016; A) | Optional; core for moves across shared boundaries |
| Work beyond code | Decisions revisited, documentation and communication tasks, client migration | Zimmermann's execution tasks and decisions revisited; the Interface Refactoring Catalog's client impact | None found | Optional |

**D. Result**

| Field | Job | Sources | Evidence on its effect | Status |
|---|---|---|---|---|
| Resulting contract | What each resulting part promises, and to whom | `decomposition-moves` Resulting contract; Coplien's resulting context; Roberts's postconditions | None found | Core |
| Preserved invariant | What the move must keep: observable behaviour, intended semantics, feature set, or a named obligation; and how that is checked | Fowler's definition of refactoring; Stocker & Zimmermann 2021; `existing-system-recomposition` Preserved obligations; the root brief's "dropping a difficult obligation must not masquerade as simplification" | None found | Core |
| Obligations left, and where they go | Whether the move removes, moves or drops an obligation, and who owns what it moves | `compositional-reasoning` §10 (R/M/D; "assumption owner") | None found | Core |
| Costs, and who bears them | Costs to the implementer, to clients and to verification | `decomposition-moves` "Costs; fails when"; the Interface Refactoring Catalog's stated downside for clients; Brandolini's "cost allocation" | Catalogues omitted costs that studies later measured (Ellis et al. 2007; X) | Core |
| New problems created | Sub-problems the move creates, which lead to other entries | microservices.io's "Issues"; EIP's Results; "creates the need for" links | None found | Optional; expressed as relations |
| Failure modes | How the move goes wrong in practice | `existing-system-recomposition` Failure modes; `decomposition-moves` "fails when" | None found | Core |

**E. Verification and reversal**

| Field | Job | Sources | Evidence on its effect | Status |
|---|---|---|---|---|
| Check | How to confirm that the move achieved its result and kept its invariant: a test, a detector, a model check or a review question | MADR's Confirmation; `codebase-design`'s "Counterexample and verification"; RefactoringMiner's detection rules; hotspot predicates | Checks in the loop helped agents repeatedly (§5.7) | Core |
| Inverse, or how to back out | The move that undoes this one, and when to use it | Fowler's inverse links; Jackson's dual pairs; Zimmermann's inverse pairs; Coplien's repair loop ("If not, undo it") | None found | Core for moves |

**F. Relations**

| Field | Job | Sources | Evidence on its effect | Status |
|---|---|---|---|---|
| Typed relations | Inverse of; alternative to (a decision point); leads to or creates the need for; requires; specialises; composes with, including known sequences | Noble 1998; microservices.io; CWE relations; Kerievsky's and Brito et al.'s composites; SkillDAG's types | Conflicts appear only in execution (Bai et al. 2026; X); cross-collection links were almost absent (Henninger & Corrêa 2007; M) | Core for inverse and alternative; others optional |

**G. Evidence, origin and status**

| Field | Job | Sources | Evidence on its effect | Status |
|---|---|---|---|---|
| Examples and known uses | At least one real use, with a contrasting case beside any worked example | Lea's checklist; GoF's two-examples rule; `codebase-design`'s examples | One example fixates (§4.8); compared cases transfer (§2.5); agents may treat an example as the specification (Gao et al. 2026) | Core; "none known" is a valid value |
| Evidence | The sources for each claim, with evidence letters and the conditions under which the evidence was obtained | PLML `<evidence>`; the corpus's claim-level source keys; the evidence columns of all three content tables | Effects are entry-, situation- and reader-specific (§4.1) | Core |
| Origin | Mined from practice, adapted from a named catalogue, or new synthesis | Kohls & Panke's mining metadata; the industrial template's "as told to"; `PROVENANCE.md` | None found | Core |
| Status and history | Candidate, tried, established, deprecated or superseded, with dates and what changed | APL's asterisks; CWE Status and Content_History; AIP states; `model-led-development`'s *untested* | Author-assigned ratings may be biased (Kohls & Panke 2009; A) | Core |
| Agent premise | How the argument for the entry changes if an agent does the work, labelled evidence or hypothesis | `compositional-reasoning` Agent premise; `existing-system-recomposition` Agent-era note | None found | Core in this grove |

### 9.3 Crosswalk to the content tables

The three content tables supply most of the fields. They share no column set, so the catalogue's
authoring will map each into the schema.

| Schema field | `decomposition-moves` §8 | `compositional-reasoning` §10 | `existing-system-recomposition` §5 |
|---|---|---|---|
| Name | Move | Design choice | Strategy |
| Kind | *(kind)* | — | Group headings (what the strategy moves) |
| Entanglement addressed | Entanglement → (left side) | — | — |
| Signals | — | — | — |
| Preconditions | — | — | Preconditions |
| Contraindications, with alternative | Part of "Costs; fails when" | — | Part of Failure modes |
| Near miss | — | — | — |
| Forces | — | Local effect (partly) | — |
| Steps | → design change (in summary) | — | — |
| Intermediate and transition states | — | — | Intermediate states |
| Resulting contract | Resulting contract | Local effect; B's "contract content" | — |
| Preserved invariant | — | — | Preserved obligations |
| Obligations left, and where they go | — | Obligations left, and where they go; R/M/D; B's "assumption owner" | — |
| Costs | Costs; fails when | B's "maintenance exposure" | Costs |
| Failure modes | Costs; fails when | B's "failure/progress scope" | Failure modes |
| Check | — | — | Preserved obligations ("how that is checked") |
| Inverse | Rows of kind *inverse* | — | — |
| Typed relations | — | B's "composition rule" (partly) | Stated in the text ("Several rows compose") |
| Evidence | Evidence (sources) | Evidence; B's "evidence kind" | Evidence |
| Independence or confidence | Survey rows; independence | Conf. | — |
| Agent premise | — | Agent premise | Agent-era note |
| Origin; status | — | — | — |

**Inference:** the content tables cover the result and evidence fields well and the selection
fields poorly. None records signals, contraindications with an alternative, near misses, a check
for most rows, or status. Those are the fields the catalogue's authors would have to add, and they
are the fields this survey found most often missing from established catalogues too (§1.2, §4.3).
B's "local proof benefit" has no schema field of its own; it belongs under Resulting contract or
Forces, depending on the entry.

### 9.4 Three ways to use the schema

These are options, not a choice. They can be combined.

- **Option A: a small core for every entry.** Name, entanglement addressed, signals, steps,
  resulting contract with preserved invariant and obligations moved, costs, contraindications with
  alternatives, check, and evidence with origin and status. Everything else is optional and left
  out when there is nothing strong to say. *Grounds:* Fowler's warning against weak
  placeholders; PLML's steward on mandatory fields; compact entries for agents (§1.1, §5.5).
  *Risk:* entries for moves on shared boundaries lose their transition field.
- **Option B: a structured header over a sectioned prose body.** The header carries identifier,
  name, kind, entanglement tags, typed relations, status, origin and evidence letters, from which
  indexes and views are generated. The body runs selection first, then application, result and
  check, with examples last. *Grounds:* prose fields inside a schema in CWE, PLML and the Jerzyk
  and Madeyski catalogue; generated views; the walk-away check (§1.8, §6). *Risk:* header fields
  drift from the body unless one is generated from the other.
- **Option C: decision pages over move entries.** Each entanglement kind gets a decision page, as
  in decision models. It lists the candidate moves, ordered from common to exceptional, with
  "do nothing" and the merge moves among them and the condition that selects each. Move entries
  follow Option A or B. *Grounds:* the many-to-many mapping of problems to moves; conditional
  routing; recurring decisions (§2.3, §1.5). *Risk:* the decision pages duplicate the entries'
  contraindications unless generated from them.

### 9.5 What the schema cannot settle

- **Size and granularity.** Where to cut one entry from another is unsolved (§1.6). The survey's
  evidence bears on how many entries a reader or agent weighs at once (§5.1), not on how many the
  catalogue holds; §10 addresses the first.
- **Whether the new fields help.** No study tests a contraindication or near-miss field in a
  software catalogue, for people or agents (§15.1). The trials would have to (§12).
- **Who assigns status.** Author ratings may be biased, and the only proposals for third-party
  corroboration are unevaluated (§3.4).
## 10. Candidate navigation structures

*Consumers: the method design's step that selects a strategy for an identified entanglement, and
the catalogue design's indexes and views. These are grounded options, not a fixed structure.*

### 10.1 What the evidence asks of navigation

Each point is an **inference** from the sections cited.

- **Consultation has to be a step in the method.** Designers satisfice and rarely reach for a
  catalogue unprompted, and agents often call no entry at all (§2.1, §5.1).
- **No single organisation is predictive,** so a catalogue needs more than one way in (§2.2).
- **The index should name structure, uniformly.** Retrieval follows surface overlap for people and
  agents. A fixed vocabulary for the situation, and a restatement of the problem in that vocabulary
  before searching, are the remedies with evidence behind them (§2.5, §5, Agent lens of §2).
- **Few candidates at once, each read in full.** Agents' selection degrades early with the number of
  competing entries, and the body carries what separates overlapping ones (§5.1, §5.2).
- **Routes need conditions and a "do nothing" branch.** Mapping from problem to move is
  many-to-many, and unconditional routing tables degrade (§2.3).
- **Views are generated; relations live in the entries.** Categories are navigation, not content,
  and views kept separately fall out of step (§1.6, §6).

### 10.2 Candidate structures

**N1. An index of entanglement kinds, with a decision page for each.** A small fixed vocabulary of
entanglement kinds is the primary entry point. Each kind has a page that lists the candidate moves,
the condition that selects each, and the moves that argue the other way: merging, and doing
nothing. The page orders moves from common to exceptional.

- *Grounds:* the problem as primary index (Coplien 1996); uniform relational labels (Gentner et al.
  1993); recurring decisions with ordered alternatives and a fallback (Zimmermann 2009; Zdun et al.
  2018); Fowler and Beck's conditional routing; the SEI tactics indexed by the model parameter they
  move; D3FEND's index by the artefact acted on.
- *Seed vocabulary:* the groupings of `decomposition-moves` §8 and of `existing-system-recomposition`
  §5 (what a strategy moves). The row handles themselves are not a taxonomy and are not inherited.
- *Open:* the vocabulary's granularity; whether its terms can be applied consistently by different
  readers. The CWE and ATT&CK mapping errors show the risk (§2.7).

**N2. A signal index that leads to entanglement kinds, not to moves.** Observable signals are
symptoms in code, detector output, co-change hotspots and change scenarios that are hard to carry
out. Each signal leads to the entanglement kinds it may indicate, and from there to N1's pages.

- *Grounds:* smell indexes (Fowler & Beck 2018; Wake 2003; the Interface Refactoring Catalog);
  requirement-driven refactoring (Silva et al. 2016); failure signatures that run from symptom to
  cause to correction (Srinivasan 2026); goal-before-means mapping in ATT&CK (CISA 2023); routing
  by which files are touched (Vasilopoulos 2026; R).
- *Why two steps:* a direct signal-to-move table is the quick-reference sheet that dropped Fowler
  and Beck's conditions (§2.3). Passing through the entanglement kind keeps the condition that
  selects the move.
- *Open:* signals give false positives. In one study 63.1% of a detector's architectural-smell
  flags were intended designs (§4.6, §5.7), so a signal opens an inquiry and does not decide one.

**N3. A precondition filter over the short-list.** After N1 or N2 has produced a short-list, moves
whose preconditions fail are set aside, each with a note of what would satisfy it.

- *Grounds:* Context Mapper's menu of refactorings whose preconditions the selected element meets;
  preconditions typed by what fails (Tsantalis & Chatzigeorgiou 2009); showing the work needed to
  fix a violated precondition (Murphy-Hill & Black 2008).
- *Open:* most decomposition preconditions are not mechanically checkable. The filter would be a
  checklist read by the agent or person, not a tool.

**N4. Typed relations kept in the entries, with generated views.** Inverse, alternative, leads-to,
requires and composes-with relations are written in each entry's header. Sequence views, such as
the transition chains `existing-system-recomposition` describes, and views by concern or by where
obligations go, are generated from them.

- *Grounds:* relation vocabularies (Noble 1998; microservices.io; CWE); relations embedded in
  entries and views generated from them (van Welie & van der Veer 2003); categories as navigation
  only (MITRE CWE glossary); typed skill relations (Bai et al. 2026).
- *Open:* conflicts between moves may only show in use (Bai et al. 2026), so the conflict relation
  would be filled by the trials.

**N5. A condition in the method, and a procedure in the catalogue.** The method step holds only the
condition that an entanglement has been identified and a strategy must be chosen. The step then
loads N1's index, and the index leads to the entries. Nothing in the catalogue is loaded until the step
runs.

- *Grounds:* the Grove spine's split between the condition a session must hold and the procedure
  it can look up (§7.5); progressive disclosure (Anthropic, Skill authoring best practices; Chen et al. 2026); "Specifying exactly
  when and why to access a file anchors the agent's tool-use loop" (Chen et al. 2026); the corpus's
  router skill for when skills multiply (§7.4).
- *Open:* whether an agent at the step reliably loads the index. Force-loading beat letting the
  agent decide (§5.1), which argues for the method loading the index itself.

### 10.3 A candidate selection procedure

This is the procedure the structures above would support at the method's selection step. It is a
**hypothesis** for the trials (§12, H2 and H3); each step gives its grounds.

1. **Restate the entanglement in the index's vocabulary** before searching, naming the parts
   involved and what crosses between them. *Grounds:* target rewording (Catrambone & Holyoak 1989);
   agent-written requests (Fei et al. 2025).
2. **Open the entanglement kind's decision page and short-list a few moves**, including merging and
   doing nothing. *Grounds:* N1; few candidates at once (§5.1).
3. **Read each short-listed entry in full,** including its contraindications and near miss.
   *Grounds:* the body discriminates (§5.2); comparison of cases (§2.5).
4. **Set aside moves whose preconditions fail,** noting what would satisfy them. *Grounds:* N3.
5. **Compare the survivors against each other** on forces, costs, the invariant each preserves and
   where each moves obligations. *Grounds:* designers do not compare options unprompted, and
   decision viewpoints made junior designers compare (van Heesch et al. 2013; §2.1).
6. **Record the choice and the reasons,** including the rejected moves. *Grounds:* unrecorded
   interactive choices cannot be reproduced (Visser 2001); decision records with a confirmation
   step (MADR).
7. **Apply the move with its check, and back out through its inverse if the check fails.**
   *Grounds:* checks in the loop (§5.7); Coplien's repair loop for organisational patterns, "If
   it is better, iterate. If not, undo it and try restructuring elsewhere" (Coplien 2008; A).

**What this procedure leaves open.** The number of candidates that fit in one comparison, the
granularity of the entanglement vocabulary, and whether step 1's restatement can be checked. None
has direct evidence for design catalogues (§15.1).
## 11. Catalogues worth mining

*Consumer: the later content-gathering for the catalogue. This is a source list with enough
detail to plan mining. It is not an evaluation of the catalogues' content, and it collects no
moves itself.*

**How to read the list.** One pass inventoried 88 catalogues; the others added the catalogues
they met. Each row gives the steward, the size as the catalogue states it, the entry form where
it matters, access, and a mining priority. The priority reflects relevance to making systems
decompose, the richness of the entry form and access. It is not a judgement of quality.
"Entries" repeats the catalogue's own count; counts marked *(counted)* are this survey's tally of
a saved page. Access is one of: **open** (full text readable), **open (licence)** (reusable
under the named licence), **summaries** (index or abridged entries open, full text in a book),
**book** (only front matter or samples open) and **blocked** (a bot wall or paywall stopped the
read, recorded in §15.2). Relevance uses the areas of the content surveys: responsibility,
enabling, representation, algorithms, state, interfaces, dependencies, coordination, requirement
change, regrouping, replacement, transition, verification and socio-technical boundaries.

The evidence behind almost every catalogue is its authors' assertion, and where validation is
reported, it is mostly the authors assessing their own catalogue (§3). A catalogue's presence
here is not evidence for any entry in it.

### 11.1 Catalogues of moves

These are the scarcest and the most directly useful: "While many pattern collections are
available, collections of design moves are harder to come by. Code refactoring [12] is a notable
exception" (Jackson 2022).

| Catalogue | Steward, year | Entries | Form worth noting | Access | Priority |
|---|---|---|---|---|---|
| Concept design moves | Jackson, 2021 book; 2022 paper | 6 moves in 3 dual pairs: split/merge, unify/specialize, tighten/loosen | Each move pairs with its dual and names the trade-off it navigates | paper open, book | high |
| Modular operators | Baldwin & Clark, 2000; 2001 restatement | 6 (splitting, substituting, augmenting, excluding, inverting, porting) + 3 candidates | Operators combine; valued with real options; "by no means an exhaustive list" | working paper open, book | high |
| Modifiability tactics | Bachmann, Bass & Nord 2007 (SEI) | 8 coupling and cohesion tactics + deferred-binding tactics | Each tactic is a transformation of responsibilities, modules and coupling, indexed by the model parameter it moves | open (held text) | high |
| Architectural refactorings | Zimmermann 2015–17 | "ten ARs … captured so far" | Verb names; the smell removed; the decisions revisited; an evolution outline; execution tasks | open (author copies) | high |
| Interface Refactoring Catalog | Stocker & Zimmermann, v1.0, 2025– | 25 + public backlog | Stakeholder concerns, smells, steps, before and after sketches with client impact, pitfalls; browse by smell, concern and target | open | high |
| Context Mapper architectural refactorings | Kapferer & Zimmermann, to 2025 | 11 | Executable model transformations with input and output cardinalities and preconditions; split by features, owner, volatility or cohesion; merge | open (docs, tool) | high |
| Domain-Driven Refactorings | Schwentner (with Lilienthal), 2021–; book 2024 | 28 listed (4 to do) | Code, data and team moves in one Fowler-format list | open (work in progress), book | high |
| *Object-Oriented Reengineering Patterns* | Demeyer, Ducasse & Nierstrasz 2003 | 57 intents *(counted)* | Intent, Problem, Solution, Tradeoffs (pros, cons, difficulties), Rationale, Known Uses, What Next | open (CC BY-SA) | high |
| *Refactoring* catalogue | Fowler 1999; 2nd ed. 2018 | 66 cards *(counted)*; 68 in the 1st edition, "63 refactorings in the new book" (memo) | Name, sketch, motivation, mechanics, examples; aliases; inverse pairs | summaries | high |
| Database refactorings | Ambler & Sadalage 2006 | 69 names *(counted)* in 6 categories | Each move has three coupled parts (schema, data migration, access code); destructive moves need a transition phase in which old and new access coexist, later removed; the site gives a one-sentence intent and a page reference | summaries | high |
| Dependency-breaking techniques and seams | Feathers 2004 | not stated in the pages read | Chapters titled by the developer's predicament | book | high |
| Levelization and insulation techniques | Lakos 1996 | 9 levelization techniques + insulation techniques | Moves that break physical dependency cycles | book | high |
| Refactorings for Haskell (HaRe) | Kent project, c. 2003–05 | about 19 + backlog | Bidirectional entries with conditions for each direction and an "Analysis required" field | open | medium |
| Opdyke's refactorings | Opdyke 1992 | 26 low-level + 3 high-level | Refactorings with preconditions | open (held text) | medium |
| *Refactoring to Patterns* | Kerievsky 2004 | 27 | Refactorings toward, and away from, patterns, motivated by the code's problem | book | medium |
| *Tidy First?* | Beck 2023; newsletter drafts 2021–24 | 13 listed in a 2022 draft, with later additions | "Pattern:" (the situation) and "Transformation:" (the move); when to tidy and why it pays are separate parts of the book | free posts open; book blocked | medium |
| TRIZ 40 principles, with software analogies | Altshuller; Rea 2001 | 40 | Contradiction-indexed principles; segmentation and extraction are decomposition moves | part open | medium |
| Refinement-calculus laws | Morgan 1990, 2nd ed. 1994 | 67 law numbers *(counted)* | Correctness-preserving development laws | open for private study | medium |
| Z patterns catalogue I | Stepney, Polack & Toyn 2003 | about 20 named | Specification patterns, anti-patterns and refactorings, v0.1 | open | medium |

### 11.2 Criteria and forces for where to cut and when to merge

| Catalogue | Steward, year | Entries | Form worth noting | Access | Priority |
|---|---|---|---|---|---|
| Service Cutter coupling criteria | Gysel & Kölbener 2015 | 16 | Criterion cards: description, the artefacts that supply evidence, literature, type, perspective | open (thesis, tool) | high |
| Connascence | Page-Jones; connascence.io | 9 types; strength, degree, locality | Coupling taxonomy with properties | open (CC BY-SA) | high |
| Dark energy and dark matter forces | Richardson 2021–23 | 5 + 5 | Forces for and against decomposition, named as opposed lists | open | high |
| *Software Architecture: The Hard Parts* | Ford, Richards, Sadalage & Dehghani 2021 | not established | Granularity disintegrators and integrators; decomposition patterns | book (seen only through a course outline) | high |
| Information-hiding criterion | Parnas 1972 | 1 criterion | The founding decomposition criterion | open | high |
| GRASP | Larman 1997–2004 | 9 | Responsibility-assignment patterns | book | medium |
| Role stereotypes | Wirfs-Brock & McKean 2003 | 6 | Object roles in responsibility-driven design | slides open | medium |
| *Object-Oriented Design Heuristics* | Riel 1996 | "more than sixty" | Heuristics that conflict, with no stated priority | book | medium |
| Principles of class and package design | Martin 2000 | 10 principles + patterns as remedies for their violation | Symptom → cause → principle → pattern | open (held text) | medium |
| *A Philosophy of Software Design* | Ousterhout 2018; 2nd ed. 2021 | red flags; not counted | Question lists and red flags per principle | author extract only | medium |
| Systems-architecting heuristics | Rechtin & Maier 1997– | not established | Partitioning and interface heuristics | book; seen only secondarily | medium |
| Out of the Tar Pit classification | Moseley & Marks 2006 | 1 table | Essential against accidental state and control | open | medium |

### 11.3 State ownership, invariants and coordination

| Catalogue | Steward, year | Entries | Form worth noting | Access | Priority |
|---|---|---|---|---|---|
| Aggregate rules of thumb | Vernon 2013 | 4 rules + 4 "Reasons to Break the Rules" | Rules that state their own exceptions | sample chapter | high |
| I-confluence of invariant and operation pairs | Bailis et al. 2014–15 | 16 pairs | Which invariants need coordination, with proofs | open | high |
| CALM theorem | Hellerstein & Alvaro 2019–20 | 1 theorem | Monotonicity as the test for coordination-free consistency | open | medium |
| CRDT catalogue | Shapiro et al. 2011; overview 2018 | families of replicated types | Types with convergence proofs | overview open; report blocked | medium |
| *Patterns of Distributed Systems* | Joshi 2020–23 | 30 | Mined from open-source systems; pattern sequences for whole mechanisms | summaries | medium |
| Workflow control-flow patterns (revised) | Russell et al. 2006 | 43 (+ data, resource and exception patterns) | Formal semantics per pattern; ambiguity resolved by splitting | open | medium |
| *Patterns for Parallel Programming*; OPL; *Structured Parallel Programming* | Mattson et al. 2004; Keutzer & Mattson 2010; McCool et al. 2012 | about 19; about 57; 8 core | Task and data decomposition in design spaces and layers | site open, books | medium to low |

### 11.4 Interfaces, contracts and evolution

| Catalogue | Steward, year | Entries | Form worth noting | Access | Priority |
|---|---|---|---|---|---|
| Patterns for API Design | Zimmermann, Stocker, Lübke, Zdun & Pautasso 2017–22 | 44 | Question-named categories; filters by quality and scope; recurring decisions with "Do Nothing" as an option | summaries | high |
| Consumer-driven contracts | Robinson 2006 | 1 pattern, 3 contract kinds | The content gap `compositional-reasoning` named | open | medium |
| Google API Improvement Proposals | Google | 73 *(counted)* | Lifecycle states from draft to replaced; linter-enforced | open | medium |
| Stripe version-change modules | Leach / Stripe 2017 | 1 mechanism, about 100 changes | Declarative change entries | open | medium |
| Kubernetes deprecation and version-skew policies | Kubernetes project | 15 numbered rules + skew table | Compatibility rules for independently deployed parts | open | medium |
| Behavioural and session types | Hüttel et al. 2016; the BETTY volume 2017 | — | The content gap `compositional-reasoning` named | not fetched (§15.2) | medium |

### 11.5 Transition of existing systems

| Catalogue | Steward, year | Entries | Form worth noting | Access | Priority |
|---|---|---|---|---|---|
| Patterns of Legacy Displacement | Cartwright, Horn & Lewis 2021– | 8 written up by 2022 | Organised by activity, not by solution | open (held text) | high |
| *Monolith to Microservices* and samnewman.io | Newman 2015–19 | at least 14 in the book, 11 on the site | Incremental code and database decomposition | summaries | high |
| microservices.io | Richardson 2014– | about 50 | Question-indexed; benefits, drawbacks and issues; "creates the need for" links | open | high |
| Cloud Adoption Patterns | Brown, Woolf, De Groot, Hay & Yoder 2016–25 | about 110 | Strangler and coexistence patterns; PLoP-workshopped | open drafts, book | medium |
| Strangler Fig; Branch by Abstraction | Fowler 2004b, 2014, 2024 | 2 | Revision history visible | open (held texts) | medium |
| Microservices migration patterns | Balalaie et al. 2018 | not stated | From industrial projects | blocked | medium |
| Chicken Little and Butterfly | Brodie & Stonebraker; Wu et al. 1993–97 | 11 steps; 6 phases | Migration methods | Butterfly open | low |

### 11.6 The counterexample side: smells and anti-patterns

| Catalogue | Steward, year | Entries | Form worth noting | Access | Priority |
|---|---|---|---|---|---|
| Microservice anti-patterns | Taibi, Lenarduzzi & Pahl 2019–20 | 20 | Harm ranked by practitioners; never-experienced proposals marked | open (held text) | high |
| Principles, smells and refactorings for microservices | Neri, Soldani, Zimmermann & Brogi 2019–20 | 4 principles, 7 smells, 16 refactorings | Principle → smell → refactoring, with applicability conditions and a literature weight | open (data public) | high |
| Principle-based design smells | Suryanarayana, Samarthyam & Sharma 2013–14 | 31 (from 210) | Violated principle, exceptions, detection strategy, suggested refactoring | article open, book | high |
| Hotspot patterns | Mo et al. 2015; extended 2019 | 5 | Formal predicates over dependencies and co-change | open (held text) | medium |
| A Taxonomy of Software Smells | Sharma, updated 2026 | 279 | Generated from plain files; thin entries | open | high |
| Code Smells Catalog | Jerzyk & Madeyski 2022–23 | 56 (15 original) | Markdown + structured header + JSON; three facets; typed relations | open | medium |
| Architectural bad smells | Garcia et al. 2009 | 4 | Trade-offs and acceptable contexts per smell | blocked | medium |
| *AntiPatterns* | Brown, Malveau, McCormick & Mowbray 1998 | about 40 | Symptoms, root causes, known exceptions, refactored solution | site archive, book | medium |
| False-positive catalogue | Arcelli Fontana et al. 2016 | 10 smells + 2 anti-patterns | Imposed and inadvertent exception classes | not read (§15.2) | medium |
| Smells-to-refactorings sheet | Kerievsky 2005 | 27 | Two-column lookup table | open | low |
| *Release It!* stability anti-patterns and patterns | Nygard 2007, 2018 | 12 + 12 | Production stability | sample chapters | medium |
| Spoiled patterns | Bouhours, Leblanc & Percebois 2009 | 15 | Novices' alternatives to three GoF patterns, keyed to the parent entry | open | low |

### 11.7 Solution catalogues worth mining for alternatives and consequences

| Catalogue | Steward, year | Entries | Why | Access | Priority |
|---|---|---|---|---|---|
| DDD Reference; context-mapping relationships | Evans 2015; Brandolini 2009; ddd-crew | 45 *(counted)*; 9 + 3 team relationships | Boundary vocabulary; each relationship "has a different cost allocation" | open (CC BY 4.0) | high |
| *Enterprise Integration Patterns* | Hohpe & Woolf 2003 | 65 | Coordination; rejected alternatives in Forces; Next links | summaries (CC BY core) | high |
| GoF | Gamma, Helm, Johnson & Vlissides 1994 | 23 | Causes of redesign mapped to patterns; the object of most evidence (§4.1) | book | high |
| POSA 1–5 | Buschmann et al. 1996–2007 | POSA4: 114 in 13 problem areas | Architectural decomposition patterns; sequences | book | medium |
| Azure cloud design patterns; AWS patterns | Microsoft; AWS | 44 *(counted)*; about 15 | "might not be suitable when" sections; pillar views | open | medium; low |
| *Cloud Computing Patterns* | Fehling et al. 2014 | 74 | Cloud application architecture | site open, book | medium |
| PoEAA | Fowler 2002 | 51 listed | Alternatives named with shared nouns | summaries | medium |
| Agent design patterns | Liu, Lo et al. 2025; Srinivasan 2026 | 18; 6 | Decision model; failure signatures back to patterns | open | medium |
| SE patterns for ML systems | Washizaki et al. 2019– | 33 | Mined from white and grey literature | open | medium |
| C++ Core Guidelines | Stroustrup & Sutter | hundreds | Interfaces, resources and concurrency rules with Reason, Exception and Enforcement fields | open | medium |
| Reusable architectural decision model for SOA | Zimmermann 2009 | 389 issues, about 2000 alternatives | Recurring decisions with drivers | thesis open | medium |

### 11.8 Verification-oriented structure

| Catalogue | Steward, year | Entries | Why | Access | Priority |
|---|---|---|---|---|---|
| Verified-library split (Vigor) | Zaostrovnykh, Pirelli, Candea et al. 2017–19 | 5 verified functions | Stateful verified library + stateless symbolically verified code | open | medium |
| Verified system transformers (Verdi) | Wilcox et al. 2015 | 2 transformer kinds | Proof-carrying transformations between fault models | open | medium |
| Certified abstraction layers (CertiKOS) | Gu, Shao et al. 2015 | 37-layer kernel | Layer calculus with deep specifications | open | medium |
| Separation kernel | Rushby 1981 | 1 principle | Separation plus mediation | open | medium |
| Contracts for system design | Benveniste et al. 2018 | theory | The contract meta-theory | abstract only | medium |
| Property specification patterns | Dwyer, Avrunin & Corbett 1998–99 | occurrence and order families | Coverage-validated; a model for the catalogue's own validation | open | medium |
| Disjoint-encryption rule; leaf-level specification | Guttman & Thayer 2000; Dordowsky 2015 | 1 each | Composition condition; where to place specifications | secondary; open | low |

### 11.9 Catalogues worth mining for form only

These carry little decomposition content but are the best-documented precedents for a part of
the catalogue's form.

| Catalogue | What to take |
|---|---|
| MITRE CWE, CAPEC | Abstraction levels defined by counted dimensions; categories and views kept apart from entries; per-entry mapping notes (Allowed … Prohibited); "Discouraged Common Practice"; chains and composites; status and permanent identifiers |
| MITRE ATT&CK; D3FEND | Goal × means matrix; admission by evidence of use; MAJOR.MINOR versions; deprecated against revoked; countermeasures indexed by the artefact they act on |
| HHS Research-Based Web Design & Usability Guidelines | Per-entry Strength of Evidence and Relative Importance, rated by panels |
| Human-AI interaction guidelines (Amershi et al. 2019) | Reduction from 168 candidates with stated removal criteria; no conjunctions |
| Design Heuristics cards | Documented incremental mining from products and protocols |
| Technology Radar; GOV.UK Design System | Rings tied to the kind of experience; Trial status and promotion rules |
| *A Pattern Language*; Coplien & Harrison | Per-entry confidence marks with stated semantics; sequences; patlets |
| PLML | A cross-collection schema with evidence, confidence and revision fields |
| Lane's design space | Requirement → structure rules validated on held-out systems |
| Programmer's Apprentice clichés | Roles and constraints; specialisation and implementation relations |
| Agent skill registries; entry-quality rubrics | Entry-form conventions and their defects: six description components (Hasan et al. 2026), 31 SKILL.md checks (Zhang et al. 2026) |

### 11.10 Seeds from the sibling surveys, and where they went

- **From `decomposition-moves`:** Fowler (§11.1), GoF (§11.7), Kerievsky (§11.1), the SEI tactics
  (§11.1), Lakos (§11.1), the Taibi taxonomy (§11.6), microservices.io (§11.5), Jackson's moves
  and Baldwin & Clark's operators (§11.1), Norvig (§1.2, language dependence). The row handles
  `C1`–`C73` are to be organised, not inherited (§9, §10).
- **From `compositional-reasoning`:** the contract meta-theory and the verified-library,
  transformer, layer and separation-kernel patterns (§11.8); consumer-driven contracts,
  property-based interface checks and behavioural and session types as content gaps (§11.4;
  property-based interface checks were not located as a catalogue).
- **From `existing-system-recomposition`:** *Patterns of Legacy Displacement*, Newman, the
  *Object-Oriented Reengineering Patterns*, Chicken Little and Butterfly, Stripe's version-change
  modules and Kubernetes' skew rules (§11.1, §11.4, §11.5).
- **From `design-representations`:** the nine context-map relationships (§11.7), Context
  Mapper's architectural refactorings (§11.1), Jackson's moves (§11.1), Service Cutter's criteria
  (§11.2), hotspot patterns (§11.6) and MADR (§1.5).

### 11.11 Access, licence and maintenance

- **Openly licensed full texts** suited to derivative work: *Object-Oriented Reengineering
  Patterns* (CC BY-SA), the DDD Reference (CC BY 4.0), EIP's core statements (CC BY) and
  connascence (CC BY-SA). Open repositories without a stated licence in the pages read: the
  Interface Refactoring Catalog, the AIPs, Sharma's and Jerzyk's smell catalogues, Context
  Mapper and the Z patterns.
- **Book-bound move catalogues:** the entry bodies of *Refactoring*, Kerievsky, Feathers, Lakos,
  Newman and *The Hard Parts* are in books. Mining them means summarising with citation, not
  copying.
- **Maintenance:** microservices.io, the Interface Refactoring Catalog, Sharma's taxonomy, the
  AIPs and the Azure catalogue were updated in 2025–26. *A Pattern Language*, GoF and POSA have
  not been revised (§3.5).
## 12. Candidate catalogue choices, stated as hypotheses

*Consumers: the catalogue design (which fields and structures to adopt provisionally), the method
design (how the selection step consults the catalogue) and the evaluation design (what would
confirm or refute each choice).*

These are candidates for the catalogue and the trials. None is a conclusion. Each gives its basis,
the trial seam that would test it, and what would count against it. The seams are the root
brief's five: design from a brief; change an entangled design; compare with a baseline; assess
model and explanation burden; probe consequential claims.

**H1. Entries that state contraindications with alternatives, and a near miss, lead to fewer
misapplied moves.** Each entry says when the move looks applicable but should not be made, what to
use instead, and gives one case that resembles the entanglement but is not it.

*Basis:* counterexample fields exist in symptom and rule catalogues but not in solution-indexed
forms (§1.2); established entries lacked costs later found (§4.3); comparison and near misses
support transfer in people (§2.5); SkillsBench traced harm to entries without "applicability
boundaries" (§5.5). *Test:* change an entangled design, with seeded situations that resemble but
do not warrant a move. Compare two versions of the same entries, with and without these fields,
on moves wrongly applied and moves wrongly withheld. *Against it:* no fewer misapplications, or
more moves withheld where they were warranted.

**H2. Selection through the entanglement index and a short-list read in full beats choosing from
descriptions.** The selection step restates the entanglement, opens its decision page, short-lists
a few moves and reads them in full (§10.3).

*Basis:* agents' selection from names and descriptions degrades with the number of competing
entries (§5.1); the body carries what discriminates (§5.2); unconditional routing loses its
conditions (§2.3). *Test:* compare with a baseline: the same catalogue offered as descriptions of
every entry, against the procedure. Record which move is chosen, whether reviewers judge it
suitable, and the cost in steps and tokens. *Against it:* no better choices, or a cost the better
choices do not repay.

**H3. Restating the entanglement in the catalogue's vocabulary before lookup improves selection.**

*Basis:* surface similarity governs retrieval and structural rewording helps (§2.5); agent-written
requests matched tools better than raw queries (§5, Agent lens of §2). *Test:* probe a consequential
claim: ablate step 1 of §10.3 on the same entanglements. *Against it:* no change in the entries
reached or chosen.

**H4. Decision pages that list merging and doing nothing beside the split moves reduce superficial
splits.**

*Basis:* overuse of patterns is documented and unmeasured, and cheap implementation removes a
restraint on it (§4.2, §8); some catalogues make "do nothing" an outcome (§2.3); Jackson's dual
pairs and opposed forces for splitting and merging (§11.1, §11.2). *Test:* design from a brief
and change an entangled design. Count splits the human reviewer judges superficial, and splits
later reverted. *Against it:* no fewer superficial splits, or needed splits withheld.

**H5. An entry that names a check for its result leads to fewer broken obligations than one that
does not.**

*Basis:* checks in the loop helped agents repeatedly (§5.7); the preserved invariant must be
stated and checked, since "dropping a difficult obligation must not masquerade as simplification"
(root brief; §1.3). *Test:* assess model and explanation burden, and change an entangled design
under existing-code constraints. Count obligations broken and found later, with and without the
check field. *Against it:* no fewer broken obligations, or checks that cost more than they catch.

**H6. Selection holds steady as the catalogue grows, provided the number of entries weighed at
once stays small.**

*Basis:* human and agent selection both degrade with the number of competing entries (§4.5,
§5.1); the brief asks that breadth follow the research coverage, not a count. *Test:* compare with a
baseline: the same entanglements against catalogues of different sizes behind the same index.
*Against it:* selection degrades with total size even when the short-list size is fixed, in which
case the index is not isolating the reader from the catalogue's size.

**H7. A worked example paired with a contrasting case transfers better than a single worked
example.**

*Basis:* one example fixates designers, including on flaws (§4.8); two compared cases produce a
transferable schema (§2.5); agents can take an example as the specification (§5.10). *Test:*
change an entangled design, with entries that differ only in their examples. Count features of the
example copied where they do not fit. *Against it:* no difference, or worse application with the
pair.

**H8. Recording each application in a log and distilling periodically refines entries better than
editing entries after each use.**

*Basis:* the corpus's accumulate-then-distil discipline and its measured decay of unpoliced
recording (§7.3); machine refinement of tool documentation overfit after a few rounds (§5.10);
revision in established catalogues follows accumulated use (§3.5). *Test:* across the trial
series, log every selection and outcome, and compare entries revised from the log with entries
revised in place. *Against it:* log-driven revisions no better, or the log not kept.

**H9. Established names for established moves are selected and applied more reliably by agents
than new coinages.**

*Basis:* naming the refactoring type raised agents' success sharply (§5.5); models carry canonical
names from training, and naming a pattern helped some models and hurt others (§8). *Test:* probe a
consequential claim: the same entries under their established names and under neutral new names.
*Against it:* no difference, or better results with new names.

**H10. Transition fields stay necessary wherever a boundary has consumers outside the change, even
when rewriting is cheap.**

*Basis:* transition phases exist because systems stay live and consumers move at their own pace
(§1.3, §8, rewrite hypothesis). *Test:* change an entangled design under existing-code constraints,
with one boundary that has external consumers and one that has none. Record whether a rewrite
could skip the transition in each case. *Against it:* rewrites that skip the transition without
breaking the external consumers.
## 13. Where the sources disagree

*Consumers: the catalogue design, the method design and the cross-theme synthesis. Each item
gives the positions, their evidence, and this survey's reading, marked Inference.*

**1. Must a collection be a language?**

- *Yes.* "This is what makes the collection a pattern language and not just a pattern catalog"
  (Hohpe & Woolf 2003; A). "a catalogue is only a dictionary" (Salingaros 2000; A).
- *No.* "Certainly none of my books have been pattern languages, neither is GOF", and "I don't
  think a book that's just a loose collection of patterns is a bad thing" (Fowler 2006; A).

*Inference.* The languages' benefit that selection needs is the links: what leads to what, and
which entries compete. Typed relations in the entries give that without a full language (§9, §10
N4).

**2. How strict should the entry form be?**

- *Mandatory, standard fields.* "Include the following Mandatory Elements in the pattern"
  (Meszaros & Doble 1998; A). "Less structure means more prose, which might be fine for casual
  reading but unacceptable for comparison and reference purposes" (Vlissides 1996; A).
- *Optional fields.* "It's better to leave something out than put in a weak placeholder" (Fowler
  2006; A). "I think the more items you make mandatory, the less it is likely that PLML will be
  useful, or will be used" (Fincher 2004; R).
- *Defined enough to query.* Kamthan's critique, reported by Kruschitz and Hitz, is that PLML's
  "elements are not strictly enough defined" (Kruschitz & Hitz 2010; M). The permissive format was
  adopted by one collection, so neither prediction has been tested.

*Inference.* A small mandatory core with optional fields left empty rather than filled weakly
(§9.4, Option A) follows both sides. Whether it works is untested.

**3. Where does applicability belong?**

- *In the entry.* PLML's context element "was fought for particularly hard" (Fincher et al. 2003;
  A).
- *In the language's structure.* Fincher later held that such elements "are properly expressed
  through a pattern language's structuring principle" (Fincher 2004).
- *In a formal problem index.* Formalisations "focus on the solution structure of the pattern
  rather than on the problems solved" (Kampffmeyer & Zschaler 2007; A).

*Inference.* Selection needs applicability in both places: in the index, to reach the entry, and
in the entry, to decide (§9, §10). The fields of §9.2 B and the decision pages of §10 N1 hold the
same conditions, so one should be generated from the other.

**4. What admits an entry, and may entries be invented?**

- *Mined only.* "Patterns are there to capture knowledge from the field, not to present original
  ideas" (Fowler 2006). SAIP: "We are not inventing tactics here, we are just capturing what
  architects do in practice" (Bass et al. 2012; A).
- *Inventions admitted.* ADD 2.0: "We use the term pattern more loosely and include new
  inventions, too" (Wojcik et al. 2006; A). Kohls and Panke: "The argument that there is "nothing
  new" in a pattern must be rejected" (Kohls & Panke 2009; A).
- *The count of known uses.* Two for GoF, three for the rule of three, one for Lea's checklist,
  and "both are arbitrary rules of thumb" (c2 wiki, pattern-status pages; A). The "rule of three" also
  names two different rules: known uses in the pattern community and duplicates in refactoring
  (Stocker & Zimmermann 2021).
- *Evaluation instead of recurrence.* "Not multiple occurrences of similar solutions are the
  starting point for creating design patterns, but evaluated implementations" (Frauenberger et
  al. 2007; A).

*Inference.* These disagreements dissolve if origin, evidence and status are recorded separately
(§3.7). An invented move can enter as new synthesis with the status *candidate*, and a mined one
can carry its known uses as evidence.

**5. What do confidence marks mean, and who may set them?**

- *Invariance.* Alexander's asterisks grade how nearly an entry captures an invariant (Alexander
  et al. 1977, as quoted by Quartey; A).
- *Empirical grounding.* "Patterns with two stars are the ones in which the authors have the most
  confidence because they have empirical foundations" (Coplien 1996; A).
- *Not the author.* "But this is a rating done by the authors and likely to be biased" (Kohls &
  Panke 2009). Panel-built evidence scales and ATT&CK's evidence-of-use categories are set by
  others (§3.4).
- *Silence or experience.* One design system promotes a component after six months "if we do not
  receive any negative feedback" (GOV.UK Design System; A); a technology radar requires "experience
  of using that blip for production software" (Thoughtworks Radar FAQ; A).

*Inference.* A status that states what evidence it rests on, and who judged it, avoids the
ambiguity. The trials are the natural source of that evidence for this catalogue (§12, H8).

**6. When in doubt, use the pattern or not?**

- *Use it.* "if in doubt, using the pattern rather than the simpler solution appears to be a good
  default approach" (Prechelt et al. 2001; X).
- *Do not.* "Don't give a pattern the benefit of the doubt" (Wendorff 2001; R). "Do not start
  immediately throwing patterns into a design, but use them as you go and understand more of the
  problem" (Gamma, in Venners 2005; A).

*Inference.* The experimental default rests on flexibility for changes the experiment did not
measure, and the field report found that the anticipated changes "never materialised". For a
decomposition catalogue the field position is safer, because cheap implementation removes a
restraint on speculative splits (§8). This is H4's claim (§12).

**7. Are documented consequences reliable?**

- *Yes.* "Because patterns are based on extensive prior experience, the consequences are generally
  well understood and described in the pattern documentation" (Harrison et al. 2007; A).
- *No.* Descriptions of quality effects "are generally very high level" (Harrison & Avgeriou 2010;
  M). "Some studies reported conflicting impacts of a particular pattern on a quality attribute"
  (Farshidi et al. 2020; M). Measured effects of patterns and smells are small, confounded by size,
  or reversed between systems and replications (§4.1).

*Inference.* Consequences should carry their evidence and the conditions under which it was
obtained (§9.2 G).

**8. Metrics or judgement, and how precise must a definition be?**

- *Judgement.* "no set of metrics rivals informed human intuition" (Fowler & Beck 2018; A).
- *Split.* Metrics explained "over 70%" of simple smell judgements "but only about 30% of the
  refactoring decision" (Mäntylä 2005; M).
- *Precise definitions.* "Informal pattern definitions, such as those in Gamma et al. [4], are
  not sufficient for identifying decay" (Izurieta & Bieman 2007; M).
- *Beware templates.* "By far the most common mistake that surfaced in the projects was to confuse
  a design pattern with a design template or even a code template" (Riehle 2011; R).
- *Recall or precision.* DECOR accepts "a precision greater than 50%" (Moha et al. 2010), while
  "Every single false positive shown to the developer places a cognitive burden on her" (Speicher
  2020; M).

*Inference.* A signal can be precise while the decision stays a judgement. The schema keeps
signals, which may be formal, apart from the decision to apply, which is not (§9.2 B).

**9. What counts as the move, and are its mechanics canonical?**

- *Strict.* "If you are doing refactoring your system should not be broken for more than a few
  minutes at a time" (Fowler 2004a; A).
- *Broad.* "Seventy-eight percent define refactoring as code transformation that improves some
  aspects of program behavior" (Kim et al. 2014; M). Architecture and API catalogues relax the
  invariant step by step (§1.3).
- *Mechanics.* "The mechanics sections in my book aren't the only mechanics for a refactoring, and
  they can't be the best for all contexts" (Fowler 2018; A), against Kerievsky's view that the
  catalogue's sequences "may prove to be more safe, effective, or efficient" than the reader's
  (Kerievsky 2004; A). Developers and IDEs "use different mechanics for most refactoring types"
  (Oliveira et al. 2019; M).
- *Reference or primer.* *Refactoring* is "mostly a reference catalog" (Fowler 2018), while
  Kerievsky's afterword says "Don't use this as a reference book, but as a primer" (Brant &
  Roberts, in Kerievsky 2004).

*Inference.* A decomposition catalogue spans several scales, so each entry states its preserved
invariant (§9.2 D) rather than inheriting one definition.

**10. How should guidance be presented: rules, conditions, or "it depends"?**

- *Rules of thumb.* Evans defends them for learners: "The honest answer to almost any question in
  software development is, "It depends." That is not very useful to people who want to learn to
  apply a technique" (Evans, foreword to Vernon 2013; A).
- *It depends, through named forces.* "The answer to all of these questions is that it depends"
  (Richardson 2021; A), resolved by opposed forces for and against splitting.
- *Conditional routing against flat tables.* Fowler and Beck route Divergent Change by condition;
  derived tables route it to one refactoring (§2.3).
- *Order of selection.* A gated sequence ("Method gate", Srinivasan 2026; A) against "there is no
  specific selection or application sequence" (Liu, Lo et al. 2025; A) and "many design problems do
  not lend themselves to a top-down or bottom-up analysis" (Keutzer & Mattson 2010; A).
- *Checklists.* Per-attribute design checklists (Bass et al. 2012), against the warning that they
  "cause people to stop thinking" (Funke & Lago 2025; M).

*Inference.* The catalogue can give a default route and state the condition that overrides it,
which is the form of Fowler and Beck's routing and Martin's fallbacks (§2.3).

**11. The same structure, opposite verdicts in different catalogues**

- A shared database is a pattern in microservices.io and in Newman's decomposition chapter, an
  architectural smell for Brogi et al., and an anti-pattern for Taibi et al., whose remedies still
  include "shared database with a set of private tables for each service" (Taibi et al. 2019; M).
- Function length: "I'm immediately suspicious of any method with more than 5 to 10 lines" (Wake
  2003) against "Depth is more important than length" (Ousterhout 2021; A). Ousterhout records
  "significant differences of opinion" with Martin; Beck found Ousterhout's book "shallow and
  dogmatic" (Beck 2023; A).
- Consistency across boundaries: "Use Eventual Consistency Outside the Boundary" (Vernon 2013; A)
  against "Prefer ACID over BASE" as a force against splitting (Richardson 2021; A).
- Design patterns can themselves raise smells in another catalogue, for example Visitor's
  dependency cycles (Arcelli Fontana et al. 2016; M).

*Inference.* Mining several catalogues will import conflicts. Each mined entry should record the
catalogues that disagree with it, as a contraindication or an alternative, rather than silently
choosing one side (§11).

**12. Can selection be handed to a machine?**

- *No, or not yet.* "there is little hope of producing a fully automatic program development
  system in the short term" (Smith 1990; R). "We do not believe that the strategies can be
  specified by any of the domain analysts or domain designers" (Neighbors 1989; R). "ArchE is
  intended to be an assistant to the designer rather than a designer" (McGregor et al. 2007; R).
- *Record the choice so it can be.* Interactive choices are "not reproducible, since the decisions
  have not been recorded" (Visser 2001; R).
- *Tools for larger moves.* Kerievsky expected tools to follow; his afterword authors called that
  demand "misguided" (Kerievsky 2004).

*Inference.* The agent era reopens this. Agents can apply entries, but their selection is the weak
link (§5.1). The procedure of §10.3 keeps selection explicit and recorded, which serves either
answer.

**13. Examples: aid or hazard, and compare for what?**

- *Aid.* "visual representations of actual solutions worked best" (Chung et al. 2004; X). A vendor
  reports tool-use examples raising accuracy "from 72% to 90%" (Anthropic 2025; R).
- *Hazard.* Examples fixate designers, even on flaws (Jansson & Smith 1991; X). Agents can take an
  example as the specification (Gao et al. 2026; X). Removing examples from tool descriptions did
  not degrade performance (Hasan et al. 2026).
- *Similarities or differences.* Finding similarities "led to greater learning" than finding
  differences (Alfieri et al. 2013; M), against near misses and contrasting cases (Winston 1970;
  Schwartz & Bransford 1998). The meta-analysis reconciles them: it "depends on how the cases are
  constructed".

*Inference.* An example paired with a constructed contrast answers both sides (§9.2 G; §12, H7).

**14. Who benefits from catalogues and aids?**

- *Novices.* DPEX's abstract says it helps "especially … those who have less experience", while
  its results say the proposition "is not confirmed" (Pavlič et al. 2014).
- *Experienced readers.* Pattern benefits are moderated by "developer experience and pattern
  knowledge" (Krein et al. 2016; X). Novice pairs with patterns were rated lower on 7 of 10
  questions (Chung et al. 2004).
- *The inexperienced, when the anticipated change arrives.* Refactoring to patterns let
  inexperienced maintainers beat experienced ones on the change the patterns anticipated (Ng et al.
  2006; X, abstract).

*Inference.* For agents the analogue is model-dependent: naming an entry helped some models and
hurt others (§5.5, §8).

**15. Agent-era disputes about entries**

- *Voice of the description.* "Always write in third person" (Anthropic, Skill authoring best
  practices; A) against "Use imperative phrasing" (Agent Skills specification; A). Neither reports
  data.
- *Is the description enough?* "the description carries the entire burden of triggering" (Agent
  Skills specification) against the routing and in-the-wild evidence of §5.2 and §5.1.
- *Length.* "Tool description should be long, high quality and descriptive" (Lumer et al. 2024; A)
  against a decline beyond about 600 words (Hsieh et al. 2023; X) and the step costs of full
  descriptions (Hasan et al. 2026).
- *Concrete or abstract.* Write "verifier-facing detail an agent cannot infer" (Li et al. 2026)
  against the risk that concrete templates anchor the agent (Han et al. 2026b), with no detectable
  difference in one controlled test (Xu & Wu 2026).
- *Guidance files.* Lower success and higher cost (Gloaguen et al. 2026), faster runs (Lulla et al.
  2026), or no measurable change (Khatri 2026).
- *Wrong pick or no pick.* One study attributes the loss to wrong selection (Song & Wei 2026);
  another finds wrong picks rare and missed calls common (Han et al. 2026a).
- *Can models write entries?* Self-generated skills did worse than none (Li et al. 2026), while
  refinement methods report gains (Qu et al. 2025; Liu et al. 2026).

*Inference.* Most of these disputes are about description wording, which §5.2 suggests matters
less once selection reads entry bodies. The dispute about who writes entries bears on H8 (§12).

**16. How a catalogue stays alive: open or moderated?**

- *Open.* "From the beginning, wiki was intended to index itself" (Cunningham, c2 wiki; A). A
  repository structure that "allows it to emerge from use" (Weiss & Birukou 2007; R).
- *Moderated.* "Only moderators should be allowed to raise the quality level of a registered
  pattern" (PatternForge wiki; A). The open PatternForge wiki was later overrun by spam (§4.6).
- *Did wikis make patterns revisable?* "Both are (in principle) evolutionary, falsifiable and
  refinable" (Cunningham & Mehaffy 2013; A), against "this hadn't happened on c2" (Corneli et al.
  2021; A).

*Inference.* This catalogue has one steward and version control, so the question becomes how its
revision is driven: by the trial log and a periodic distillation (§7.3; §12, H8).
## 14. Sources that belong to sibling surveys

The passes found material whose subject belongs elsewhere. It is recorded here without surveying
it. `design-iteration` and `decomposition-evaluation` had not yet run when this survey was
written; the three content surveys had, so material for them is recorded for the catalogue's
content gathering.

- **`design-iteration`** (the loop, the alternatives it generates, progress and stopping):
  - Coplien's repair loop for organisational patterns: find the weakest link, fix it locally,
    keep it if better and undo it if not (Coplien 2008);
  - Alexander's later account of design as a sequence of structure-preserving transformations
    (Alexander 1999, 2005);
  - self-regulation in problem solving: instruction in monitoring cut solution attempts that
    pursue a first decision regardless from about 60% to under 20% (Schoenfeld 1992);
  - satisficing and singular evaluation in software designers (Zannier et al. 2007), and decision
    viewpoints that made junior designers compare options (van Heesch et al. 2013);
  - reflective questions such as "Is this the only option?", which helped only with domain
    knowledge (Razavian et al. 2016);
  - design fixation on a single example, and defixation instructions (Jansson & Smith 1991;
    Chrysikou & Weisberg 2005; Linsey et al. 2010);
  - Beck's separation of tidying from behaviour change, with its timing questions (Beck 2023);
  - the corpus's accumulate-then-distil discipline as a model for recording iterations (§7.3).
- **`decomposition-evaluation`** (measurement methodology):
  - catalogue metrics of usage, coverage, utility and precision (Cutumisu et al. 2006);
  - size as a confounder of smell effects, and the choice of outcome measure (Sjøberg et al.
    2013; Hall et al. 2014);
  - the joint replication across universities and its warning of shared bias (Krein et al.
    2016);
  - ranking-score design and its bias toward frequency (Galhardo et al. 2020, on the CWE Top 25);
  - benchmark designs and their power: SkillsBench, Skill-Use's skill-use score, SWE-Refactor,
    RefactorBench, and the stated limits of detectable effects in Xu & Wu 2026;
  - Frakes and Pole's experiment comparing representations for component retrieval (abstract
    only);
  - the public raw data of Yskout et al.'s 2012 experiment on organising a security-pattern
    catalogue, which could be re-analysed (papers inaccessible).
- **`decomposition-moves`** (moves and their limits):
  - Jackson's six concept moves in dual pairs, Baldwin and Clark's six modular operators, and
    the SEI modifiability tactics, each already in its seed list, returned with their form noted
    (§1.3, §11.1);
  - Richardson's opposed forces for splitting and merging services, and Vernon's aggregate rules
    with "Reasons to Break the Rules" (§11.2);
  - connascence, with strength, degree and locality, as a criterion vocabulary (§11.2);
  - Lakos's levelization techniques and Feathers's seams and dependency-breaking techniques
    (§11.1).
- **`compositional-reasoning`** (separate specification and composition obligations):
  - invariant confluence, with sixteen invariant–operation pairs, and the CALM theorem, as formal
    criteria for when coordination can be removed (§11.3);
  - the Interface Refactoring Catalog's backward-compatible variants and client impact (§11.4);
  - refinement-calculus laws and the Z patterns catalogue as correctness-preserving moves
    (§11.1);
  - one of the three content gaps it handed on, behavioural and session types, remains unread
    here: the survey by Hüttel et al. (2016) was found and not fetched (§15.2).
- **`existing-system-recomposition`** (discovery and transition):
  - the database-refactoring transition phase and its removal (Ambler & Sadalage 2006; Fowler &
    Sadalage 2016);
  - Chicken Little against Butterfly on interoperation gateways during migration (Wu et al. 1997);
  - Kubernetes' deprecation policy and Stripe's version-change modules as transition rules
    (§11.4);
  - Yoder and Merson's "Strangler Patterns" (PLoP 2020), found as a lead and not read.
- **`design-representations`** (views):
  - design-rationale retrieval: queries that matched the QOC Question structure succeeded, and
    others failed (Buckingham Shum & Hammond 1994);
  - PatternPedia and Pattern Atlas views over interconnected pattern languages (Weigold et al.
    2020; Leymann & Barzen 2020).
## 15. Search silence and limits

### 15.1 Silences: searched, nothing found

A silence is a finding. Each of these was searched for and not found. Recording them spares a
later reader the same fruitless search.

- **No study has an agent select a design or decomposition strategy from a catalogue.** Pattern
  studies test recognition or imposed application; refactoring studies supply the refactoring type
  to the model (§5).
- **No study compares entries with and without contraindications, counterexamples or
  applicability boundaries,** for people or agents. SkillsBench's "complexity contract" is a
  proposal. The one lead on negative examples in teaching, Kotzé et al. 2008, was inaccessible
  (§15.2).
- **No dedicated counterexample or known-exceptions field was found in any solution-indexed
  pattern form read in full.** The full seventeen-section *AntiPatterns* template was not seen,
  so whether it has one is unverified.
- **No study compares index types on one catalogue:** problem-, symptom-, quality-attribute- or
  decision-indexed (§2.2).
- **No independent evaluation of any pattern-selection aid,** and no study of practitioners or
  agents navigating a large catalogue, as opposed to answering questions about it or classifying
  code (§2.4).
- **No study varies the size of the catalogue a human designer chooses from.** Prechelt et al.
  conjecture a size limit (§4.5).
- **Overuse has never been measured quantitatively.** All the overuse evidence is first-hand
  report or advocacy (§4.2).
- **No study shows that readers use confidence or status marks,** whether stars, trial flags or
  strength-of-evidence grades, or that the marks change their choices. One design system reports
  only that users understood its trial tag (§3.4).
- **No study shows that shepherding or writers' workshops improve the validity of patterns,** as
  distinct from their prose (§3.3).
- **Retirement is barely documented.** Counts and reasons for retired software-pattern entries
  exist only for *Refactoring*'s second edition, whose reasons were deferred, and one interview;
  agent catalogues offer only the finding that 10.7% of skills never triggered (§3.6).
- **No evaluation of mapping guidance, and no inter-rater study of CWE or ATT&CK mapping,** was
  found; the steward documents do not report whether their guidance reduces errors (§2.7).
- **No usage data for PLML-encoded collections,** beyond the report that one collection adopted
  the format, and none for PatternPedia or Pattern Atlas.
- **No study isolates TRIZ's contradiction matrix from its principles** (§2.6).
- **No study of agents following a pattern language's related-pattern links,** apart from typed
  skill graphs (§5.9).
- **No independent measurement of the vendor thresholds for agents:** bodies under 500 lines, 30
  to 50 tools, a description budget of 2% of context (§5.9).
- **No study of the effect of entry names on agent selection,** beyond one incidental observation
  that abstract names benefit most from preloading (§5).
- **No observational study of developers using patterns in practice** was found by Dearden and
  Finlay, and none by this survey (§4.1).

### 15.2 Access gaps: known, not read

Most were located and could not be read without a login, a paywall or a bot wall; the last two
items give other reasons. No wall was circumvented, and no pirated copy was used.

- **Books read only through tables of contents, prefaces, samples or restatements:** *A Pattern
  Language*, *The Timeless Way of Building*, POSA 1 and 5, Coplien & Harrison 2004, *AntiPatterns*,
  Kerievsky 2004 chapters 3–5 (including "Format of the Refactorings"), Feathers 2004 chapter 25,
  Ambler & Sadalage 2006 (the entry format, including the transition period, is unverified by a
  primary text), *Tidy First?* (table of contents behind a bot wall; paid posts not read), Rising's
  *Pattern Almanac*, Suryanarayana et al. 2014, Lippert & Roock 2006, and the ADD 3.0
  design-concepts catalogue.
- **Papers behind paywalls or bot walls:** Manolescu et al. 2007; Porter et al. 2005;
  Winn & Calder 2002; Kerth & Cunningham 1997; Roberts 1999 (institutional login); Bavota et al.
  2014; Zhang & Budgen 2012 and 2013; Yskout et al. 2012 and 2015; Ampatzoglou et al. 2013 and
  2015; Posnett et al. 2010; Kotzé et al. 2008; Saponas et al. 2006; Pan &
  Stolterman 2013; Márquez et al. 2023; the SmartCLIDE
  selection assistant; Almeida et al. 2024 and Seidel 2017 on validating pattern languages; Konrad
  & Cheng 2005 and Autili et al. 2015; Garcia et al. 2009 (CSMR version); Azadi et al. 2019; Paiva
  et al. 2017; Balzer 1985; Partsch & Steinbrüggen 1983; Smyth & Keane 1998; Sutcliffe & Maiden
  1998; Kohls 2014 thesis; the iSMELL paper (read through its README).
- **Read as abstract only:** Oliveira et al. 2019; Chrysikou & Weisberg 2005; Linsey et al. 2010;
  Vasconcelos & Crilly 2016; Ng et al. 2006; Frakes & Pole 1994.
- **Sites behind bot walls:** Team Topologies' key concepts, agiledata.org, several HAL and
  institutional repositories, and Springer and Wiley pages that served a client challenge.
- **Searches not run because one pass exhausted its budget of 20:** open copies of Henninger &
  Ashokkumar 2005, Feather 1987 and Maher & Pu 1997; the gIBIS and QOC primaries (Conklin &
  Begeman 1988; MacLean et al. 1991), read only through Buckingham Shum & Hammond 1994; the
  EuroPLoP papers on validating pattern languages; and a targeted search for studies of how
  pattern repositories are used.
- **Found as leads, not fetched:** Hüttel et al. 2016 on behavioural and session types; Yoder &
  Merson 2020 "Strangler Patterns"; Mo et al. 2019 on architecture anti-patterns; the Arcelli
  Fontana et al. false-positive catalogue.

### 15.3 Deliberately left out

- **Catalogue content.** This survey studied form, selection, refinement and use. It collected no
  moves. Content comes from the three content surveys and from mining the catalogues in §11.
- **Catalogues of patterns for building agents** (agent design patterns, prompt patterns) were
  read for their form only, not their content.
- **Security, HCI and interaction-design catalogues** were read for form, lifecycle and selection
  evidence, not for their entries.
- **Catalogue tools as software.** Tools were assessed for where they keep reasoning (§6), not for
  their implementation.
- **Evidence gathered by means the survey's rules excluded.** No logged-in browser, no personal
  identifier sent to any service, no crawler user-agent, and no route past a bot wall. Sources
  reachable only that way are recorded above as access gaps.
## 16. References

Each entry gives the source as it was read. The bracket at its end gives the evidence letter this
survey assigns and how the source was accessed:

- **full**: the primary text was read;
- **partial**: named sections of the primary were read;
- **abstract**: only the abstract, landing page or introduction was read;
- **secondary**: the source was read only through another source, which the entry names where it
  is not obvious;
- **inaccessible** or **not read**: §15.2 records the attempt or the omission.

A dash in place of the letter marks a source this survey did not read and takes no evidence from.
It is listed so that it can be found. Several entries name the version actually read, such as a
preprint, an archived copy or an author's copy. "Copy held from an earlier session" marks a text
that an earlier research session of this grove had fetched, which was re-read here rather than
fetched again. Catalogues, sites and documentation without a dated author are listed under the name
the body cites them by. Where one entry covers several documents, the bracket describes the one
the body relies on.

**In-repository sources.** Paths are relative to the repository root.

- `plugins/linkuistics/skills/codebase-design/SKILL.md` and `references/design-examples.md`
  (§7.1, §9).
- `plugins/linkuistics/skills/model-led-development/SKILL.md`, with `references/routing-table.md`,
  `references/keeping-a-log.md` and `references/instruments.md` (§6, §7.2, §7.3).
- `docs/formalism-findings.md` and `docs/candidate-lessons.md`, as the evidence behind the routing
  table (§6, §7.2).
- `plugins/linkuistics/skills/authoring-conventions/SKILL.md` (§5.11, §7.4, §8).
- `plugins/linkuistics/skills/simplify-project/SKILL.md` (§7.6).
- `plugins/linkuistics/PROVENANCE.md` (§1.7, §7.6).
- `CONTEXT.md`, the Grove glossary's entries on condition and procedure, loop-step reference files
  and loaded paths (§7.5, §10).
- `docs/research/wording-micro-test.md` (§7.5).
- `.grove/_BRIEF.md`, the root brief (§8, §9, §12).
- The upstream `superpowers` skill `writing-skills`, installed versions 6.3.0 and 6.4.1, read from
  the local plugin cache (§7.4).

**Sibling surveys.**

- `docs/research/decomposition-moves.md` and `decomposition-moves-a.md`: seeds, the content table
  of §8, and the walk-away check of decomposition styles (§6, §9.3, §10, §11.10).
- `docs/research/compositional-reasoning.md`: seeds and the merged design-choice table of §10
  (§9.3, §11.10, §14).
- `docs/research/existing-system-recomposition-a.md`: seeds and the transition-strategy table of
  §5 (§9.3, §10, §11.10, §14).
- `docs/research/design-representations-a.md`: seeds, the walk-away check of views, and the survey
  form this document follows (§6, §11.10, §14).

**Literature, catalogues, tools and documentation.**

- **Aamodt & Plaza 1994.** Case-Based Reasoning: Foundational Issues, Methodological Variations, and System Approaches (Aamodt & Plaza, 1994). https://www.iiia.csic.es/~enric/papers/AICom.pdf (author copy) (AI Communications 7(1), 39–59, 1994 (IOS Press); DOI 10.3233/AIC-1994-7104.) *[R; full]*
- **Abbes et al. 2011.** An empirical study of the impact of two antipatterns, Blob and Spaghetti Code, on program comprehension (Abbes, Khomh, Guéhéneuc & Antoniol, 2011). author copy (URL not logged by the first run) (Proc. 15th European Conference on Software Maintenance and Reengineering (CSMR 2011), pp. 181–190; doi:10.1109/CSMR.2011.24.) *[X; partial]*
- **Abdelaziz et al. 2019.** Identification and assessment of software design pattern violations (Abdelaziz, Sedky, Rossi & Mostafa, 2019). https://arxiv.org/pdf/1906.01419 (arXiv:1906.01419 (2019).) *[A; partial]*
- **Abid et al. 2020.** 30 Years of Software Refactoring Research: A Systematic Literature Review (Abid, Alizadeh, Kessentini, Ferreira & Dig, 2020). copy held from an earlier session (arXiv:2007.02194 (2020), IEEE TSE-formatted preprint.) *[M; partial]*
- **Adnan & Kuhn 2026.** Adaptive hierarchical evaluation of LLMs and SAST tools for CWE prediction in Python — ALPHA (Adnan & Kuhn, 2026). https://arxiv.org/abs/2601.01320 (arXiv 2601.01320v1 (2026), University of Canberra.) *[X; partial]*
- **AG Communication Systems template.** Hillside pattern-writing resources: Lea's checklist and the AG Communication Systems template (Lea; AG Communication Systems; hosted by Hillside Group, c. 1996–2007). hillside.net writing pages (URLs not recorded) (D. Lea, "Checklist" (contributed to hillside.net); "AGS Pattern Template" (AG Communication Systems); hillside.net "Writing Patterns" index page (© 2007).) *[A; full]*
- **Agent Skills specification.** Agent Skills open specification, "Optimizing skill descriptions" and "How to add skills support to your agent" (agentskills.io, 2025–2026; fetched 2026-09-22). https://agentskills.io/specification (+ the two guide pages via https://agentskills.io/llms.txt) (agentskills.io documentation (open standard published from Anthropic's format, Dec 2025); three pages.) *[A; full]*
- **Alam et al. 2024.** CTIBench: a benchmark for evaluating LLMs in cyber threat intelligence (Alam, Bhusal, Park & Rastogi, 2024). https://arxiv.org/abs/2406.07599 (NeurIPS 2024 Datasets & Benchmarks; arXiv 2406.07599v3.) *[X; partial]*
- **Alexander 1999.** The Origins of Pattern Theory, the Future of the Theory, and the Generation of a Living World (Alexander, 1996 keynote; published 1999). https://www.patternlanguage.com/archive/ieee.html (inferred from page title "Archives: Keynote Speech to the 1996 OOPSLA Convention") (C. Alexander, keynote at OOPSLA '96 (San Jose, Oct 1996); published in IEEE Software 16(5), 1999, pp. 71–82, DOI 10.1109/52.795104 (per Crossref). Web transcript with introduction by J. Coplien on patternlanguage.com.) *[A; full]*
- **Alexander 2005.** Harmony-Seeking Computations: a Science of Non-Classical Dynamics based on the Progressive Evolution of the Larger Whole (Alexander, 2005/2009). https://www.livingneighborhoods.org/library/harmony-seeking-computations.pdf (C. Alexander, revised and expanded version of a keynote at the International Workshop *The Grand Challenge in Non-Classical Computation*, University of York, April 2005 (decoded from the PDF's font-shifted header); reprinted as *Harmony-seeking computations, 2005* in H. Davis (ed.), *Early and Unpublished Writings of Christopher Alexander*, Routledge 2022, pp. 162–206 (DOI 10.4324/9781003187516-18, per Crossref). Used here as the open primary text for *The Nature of Order*'s structure-preserving transformations (NOO itself not read).) *[A; partial]*
- **Alexander et al. 1977.** *A Pattern Language: Towns, Buildings, Construction* (Alexander, Ishikawa, Silverstein, with Jacobson, Fiksdahl-King & Angel, 1977). Oxford University Press; 253 patterns. The book was not read: its words are quoted through Gabriel 1996, Quartey's 2020 reading note (https://www.quartey.com/writing/a-pattern-language), the dialectrix.com page (http://dialectrix.com/ideas/pattern-language.html) and Fowler 2006 *[A; secondary]*
- **Alfadel et al. 2020.** Empirical study of the relationship between design patterns and code smells (Alfadel, Aljasser & Alshayeb, 2020). https://journals.plos.org/plosone/article/file?id=10.1371/journal.pone.0231731&type=printable (PLOS ONE 15(4):e0231731, 2020; DOI 10.1371/journal.pone.0231731 (open access, CC BY; data on Zenodo, DOI 10.5281/zenodo.3633081).) *[M; partial]*
- **Alfieri et al. 2013.** Learning Through Case Comparisons: A Meta-Analytic Review (Alfieri, Nokes-Malach & Schunn, 2013). http://web.archive.org/web/20170918110822id_/http://www.lrdc.pitt.edu:80/schunn/papers/ContrastingCasesMeta-AlfieriEtAl2013.pdf (Internet Archive copy of the third author's page; the live URL now returns "Page Not Found") (Educational Psychologist 48(2):87–113; DOI 10.1080/00461520.2013.775712.) *[M; partial]*
- **Allamanis & Sutton 2014.** Mining Idioms from Source Code (Allamanis & Sutton, 2014). https://arxiv.org/pdf/1404.0417 (reconstructed; v3 of 2 Jun 2014 per the saved text) (Proc. 22nd ACM SIGSOFT FSE, 2014, pp. 472–483, DOI 10.1145/2635868.2635901; arXiv:1404.0417v3.) *[X; partial]*
- **Almeida et al. 2024.** Validating Pattern Languages: A systematic literature review (Almeida, Pinho & Aguiar, 2024). EuroPLoP 2024, DOI 10.1145/3698322.3698326; ACM DL and ResearchGate behind bot walls *[—; inaccessible]*
- **AlOmar et al. 2021.** On the Documentation of Refactoring Types (AlOmar, Liu, Addo, Mkaouer, Newman, Ouni & Yu, 2021). https://arxiv.org/pdf/2112.01581 (inferred from the arXiv stamp) (arXiv:2112.01581v1, 2 Dec 2021 (journal manuscript; later journal publication not verified by this pass).) *[M; partial]*
- **Ambler & Sadalage 2006.** Database refactorings: the catalogue and the transition phase (Ambler & Sadalage, 2006; Sadalage's catalogue site; Fowler & Sadalage, 2003/2016). https://databaserefactoring.com/ (+ SplitTable.html, SplitColumn.html); https://martinfowler.com/articles/evodb.html (S. W. Ambler and P. J. Sadalage, *Refactoring Databases: Evolutionary Database Design*, Addison-Wesley, 2006 (book not read); companion catalogue site databaserefactoring.com (P. Sadalage, last updated 27 July 2016); M. Fowler and P. Sadalage, "Evolutionary Database Design", martinfowler.com (original January 2003; "Complete rewrite" May 2016).) *[A; full]*
- **Amershi et al. 2019.** Guidelines for Human-AI Interaction (Amershi, Weld, Vorvoreanu, Fourney, Nushi, Collisson, Suh, Iqbal, Bennett, Inkpen, Teevan, Kikin-Gil & Horvitz, 2019). author/publisher PDF (exact URL not logged by the first run) (CHI 2019, Paper 3, 13 pp.; DOI 10.1145/3290605.3300233.) *[M; partial]*
- **Ampatzoglou et al. 2013.** Design pattern alternatives (Ampatzoglou, Charalampidou & Stamelos, 2013). Panhellenic Conference on Informatics; ACM bot wall *[—; inaccessible]*
- **Ampatzoglou et al. 2015.** The effect of GoF design patterns on stability (Ampatzoglou et al., 2015). IEEE TSE, DOI 10.1109/TSE.2015.2414917; the Groningen copy returned a bot wall *[—; inaccessible]*
- **Anthropic 2025.** Anthropic tool search tool and "Introducing advanced tool use" (Anthropic, 2025; docs undated). https://www.anthropic.com/engineering/advanced-tool-use ; https://platform.claude.com/docs/en/agents-and-tools/tool-use/tool-search-tool (Anthropic Engineering blog, 24 Nov 2025; Claude Platform docs "Tool search tool" (fetched 2026-09-22).) *[R; full]*
- **Anthropic, Skill authoring best practices.** Skill authoring best practices (Anthropic, Claude Platform Docs, undated; fetched 2026-09-22). https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices (Claude Platform documentation, Agent Skills section, page "Skill authoring best practices".) *[A; full]*
- **Anwar et al. 2020.** Cleaning the NVD: Comprehensive Quality Assessment, Improvements, and Analyses (Anwar, Abusnaina, Chen, Li & Mohaisen, 2020). https://arxiv.org/pdf/2006.15074v1 (arXiv:2006.15074v1 (26 Jun 2020); later IEEE Transactions on Dependable and Secure Computing (2021).) *[M; partial]*
- **Appleton 2000.** Patterns and Software: Essential Concepts and Terminology (Appleton, 1997–2000). http://www.bradapp.com/docs/patterns-intro.html (inferred) (B. Appleton, web article, last modified 14 Feb 2000.) *[A; partial]*
- **Arcelli Fontana et al. 2012.** Automatic detection of bad smells in code: an experimental assessment (Arcelli Fontana, Braione & Zanoni, 2012). http://www.jot.fm/issues/issue_2012_08/article5.pdf (probable; same text as the first run's save) (Journal of Object Technology 11(2), 2012, article 5, pp. 5:1–38; doi:10.5381/jot.2012.11.2.a5.) *[M; partial]*
- **Arcelli Fontana et al. 2016.** Antipattern and code smell false positives: preliminary conceptualization and classification (Arcelli Fontana, Dietrich, Walter, Yamashita & Zanoni, 2016). https://ir.cwi.nl/pub/25394/paper.pdf (Proc. IEEE 23rd International Conference on Software Analysis, Evolution, and Reengineering (SANER 2016), pp. 609ff.; doi:10.1109/saner.2016.84.) *[M; full]*
- **ATT&CK data notes.** ATT&CK STIX data: USAGE.md (MITRE ATT&CK team, current). https://raw.githubusercontent.com/mitre-attack/attack-stix-data/master/USAGE.md (mitre-attack/attack-stix-data repository, USAGE.md ("how to query and manipulate the ATT&CK data in this repository").) *[A; full]*
- **Autili et al. 2015.** A unified catalogue of specification patterns, successor to Dwyer et al. (Autili et al., 2015). IEEE TSE 41(7):620–638, DOI 10.1109/TSE.2015.2398877; no open copy *[—; inaccessible]*
- **Aversano et al. 2007.** An empirical study on the evolution of design patterns (Aversano, Canfora, Cerulo, Del Grosso & Di Penta, 2007). author copy (the first run; host inferred: rcost.unisannio.it/mdipenta) (Proc. ESEC/FSE 2007, pp. 385–394; DOI 10.1145/1287624.1287680.) *[M; partial]*
- **Azadi et al. 2019.** Architectural smells detected by tools: a catalogue proposal (Azadi, Arcelli Fontana & Taibi, 2019). https://researchportal.tuni.fi/en/publications/architectural-smells-detected-by-tools-a-catalogue-proposal/ (2019 IEEE/ACM International Conference on Technical Debt (TechDebt), pp. 88–97; doi:10.1109/TechDebt.2019.00027.) *[A/M; abstract]*
- **Bachmann et al. 2007.** Modifiability Tactics (Bachmann, Bass & Nord, 2007). copy held from an earlier session (Technical Report CMU/SEI-2007-TR-002, Software Engineering Institute, Carnegie Mellon University, September 2007.) *[A; partial]*
- **Bai et al. 2026.** SkillDAG: self-evolving typed skill graphs for LLM skill selection at scale (Bai, Wan, Zhou, Yu, You & Tsang, 2026). https://arxiv.org/abs/2606.03056 (arXiv 2606.03056v2 (2026).) *[X; partial]*
- **Bailis et al. 2014.** Invariant confluence (I-confluence) of common invariants and operations (Bailis, Fekete, Franklin, Ghodsi, Hellerstein & Stoica, VLDB 2015; arXiv 2014). https://arxiv.org/pdf/1402.2237v4 *[T; partial]*
- **Balalaie et al. 2018.** Microservices migration patterns (Balalaie, Heydarnoori, Jamshidi, Tamburri & Lynn, SPE 2018). Crossref record (abstract) *[M; abstract]*
- **Baldwin & Clark 2000.** Six modular operators (Baldwin & Clark, *Design Rules* vol. 1, 2000; restated in HBS working paper 01-075, 2001). HBS working paper 01-075 "Modularity after the Crash" (URL not recorded) *[M/T; partial]*
- **Balzer 1985.** "A 15 year perspective on automatic programming" (Balzer, 1985). IEEE TSE SE-11(11):1257–1268; IEEE paywall and ACM bot wall *[—; inaccessible]*
- **Bass et al. 2012.** Software Architecture in Practice, 3rd ed., ch. 4 "Understanding Quality Attributes" (Bass, Clements & Kazman, 2012). publisher sample-pages PDF (front matter, preface, ch. 4 and index); the first run did not log the exact URL. (Addison-Wesley, SEI Series in Software Engineering, 3rd ed. (2012), ch. 4, pp. 63–78; table of contents pp. v–xiii.) *[A; partial]*
- **Baumgartner & Kohls 2013.** Finding the "right" level of abstraction for patterns (Baumgartner & Kohls, 2013). https://plopcon.org/proceedings/plop/2013/papers/baumgartner.pdf (P. Baumgartner & C. Kohls, Proc. 20th Conference on Pattern Languages of Programs (PLoP '13), Monticello IL, 2013 (Hillside, ISBN 978-1-941652-00-8).) *[A; partial]*
- **Bavota et al. 2014.** "Recommending Refactoring Operations in Large Software Systems" (Bavota et al., 2014). Book chapter; the author page lists no PDF *[—; inaccessible]*
- **Bavota et al. 2015.** An experimental investigation on the innate relationship between quality and refactoring (Bavota, De Lucia, Di Penta, Oliveto & Palomba, 2015). author copy (URL not logged by the first run) (Journal of Systems and Software 107:1–14, 2015; doi:10.1016/j.jss.2015.05.024 (author version read).) *[M; partial]*
- **Beck 2023.** Tidy First?: the tidyings catalogue and its public development (Beck, 2021–2024; book 2023). https://newsletter.kentbeck.com/p/tidyings-are-almost-done ; .../tidying-new-interface-old-implementation ; .../examples-needed-reading-order-and ; .../new-tidying-reconcile-parameter-order ; (archive list: https://newsletter.kentbeck.com/api/v1/archive) (K. Beck, *Tidy First?*, O'Reilly, 2023 (book not read; subtitle not verified: Beck's own 2024 post calls it "A Daily Exercise in Empirical Software Design", S53); newsletter posts "Welcome to 'Tidy First?'" (26 Jan 2021), "Tidyings are Almost Done" (23 Feb 2022), "Tidying: New Interface, Old Implementation" (25 Feb 2022), "Examples Needed: Reading Order & Cohesion Order" (17 Apr 2023), "New Tidying: Reconcile Parameter Order" (10 Jun 2024).) *[A; full]*
- **Benveniste et al. 2018.** Contract meta-theory: *Contracts for System Design* (Benveniste, Caillaud, Nickovic, Passerone, Raclet, Reinkemeier, Sangiovanni-Vincentelli, Damm, Henzinger & Larsen, 2018; Inria RR-8147, 2012). Crossref record (abstract); AIT repository page (metadata) *[T; abstract]*
- **Bieman et al. 2003.** Design patterns and change proneness: an examination of five evolving systems (Bieman, Straw, Wang, Munger & Alexander, 2003). author preprint (the first run; host inferred: Colorado State University) (Proc. 9th IEEE Int. Software Metrics Symposium (METRICS 2003), pp. 40–49; DOI 10.1109/METRIC.2003.1232454. (Replicated on proprietary C# by Gatrell, Counsell & Hall, WCRE 2009, DOI 10.1109/WCRE.2009.31 — not read.)) *[M; full]*
- **Birukou 2010.** A Survey of Existing Approaches for Pattern Search and Selection (Birukou, 2010). http://web.archive.org/web/20170706025222id_/http://disi.unitn.it/~birukou/publications/papers/2010EuroPLoP-PS.pdf (Internet Archive copy of the author's page) (Proceedings of EuroPLoP 2010 (15th European Conference on Pattern Languages of Programs), ACM 978-1-4503-0259-3; DOI 10.1145/2328909.2328912. Read as the author's 13-page workshop version.) *[M; full]*
- **Blankenstein et al. 2026.** BiasBusters: uncovering and mitigating tool selection bias in large language models (Blankenstein, Yu, Li, Plachouras, Sengupta, Torr, Gal, Paren & Bibi, 2026). https://arxiv.org/abs/2510.00307 (ICLR 2026; arXiv 2510.00307v2.) *[X; partial]*
- **Bonhomme & Dulaunoy 2026.** Mapping CVEs to MITRE ATT&CK techniques: a curated gold-set classifier and the limits of LLM-assisted label expansion (Bonhomme & Dulaunoy / CIRCL, 2026). https://arxiv.org/abs/2607.25572 (arXiv 2607.25572v1 (2026), pre-preprint for hack.lu 2026.) *[M; partial]*
- **Borchers 2000.** A Pattern Approach to Interaction Design (Borchers, 2000). https://apps.hci.rwth-aachen.de/borchers-old/publications/dis2000/DIS2000-Borchers.pdf ("Posted by permission") (J. O. Borchers, Proc. DIS 2000 (Designing Interactive Systems), ACM, 2000, DOI 10.1145/347642.347795; expanded in *AI & Society* 15 (2001) and the Wiley 2001 book of the same title (not read).) *[T; partial]*
- **Borgianni et al. 2021.** The Process for Individuating TRIZ Inventive Principles: Deterministic, Stochastic or Domain-Oriented? (Borgianni, Fiorineschi, Frillici & Rotini, 2021). https://www.cambridge.org/core/services/aop-cambridge-core/content/view/81CEAB2A6483D6A7D42010A22F5B9839/S2053470121000123a.pdf/... (Design Science 7, e12 (2021); DOI 10.1017/dsj.2021.12; open access (CC BY-NC-SA).) *[M; partial]*
- **Bouhours et al. 2009.** Bad smells in design and design patterns (Bouhours, Leblanc & Percebois, 2009). http://www.jot.fm/issues/issue_2009_05/column5.pdf (Journal of Object Technology 8(3):43–63, May–June 2009; DOI 10.5381/jot.2009.8.3.c5. Extended as "Spoiled patterns: how to extend the GoF", Software Quality Journal, 2014/2015, DOI 10.1007/s11219-014-9249-z (not read: OATAO copy timed out; HAL copy behind an Anubis bot wall — not circumvented).) *[A; partial]*
- **Brandolini 2009.** Strategic Domain Driven Design with Context Mapping (Brandolini, 2009). copy held from an earlier session (Brandolini, A., InfoQ article, 25 November 2009.) *[R; partial]*
- **Brito et al. 2022.** Towards a Catalog of Composite Refactorings (Brito, Hora & Valente, 2022). https://arxiv.org/pdf/2201.04599 (inferred) (arXiv:2201.04599v3, 15 Nov 2022 (a journal version was not verified by this pass).) *[M; partial]*
- **Brown et al. 1998.** AntiPatterns: Refactoring Software, Architectures, and Projects in Crisis, as presented on the authors' site (Brown, Malveau, McCormick & Mowbray, 1998; site © 1999). http://web.archive.org/web/20170101214847/http://antipatterns.com/catalog.htm ; http://antipatterns.com/briefing/ (Wayback copies 2016) (Book: Wiley, 1998 (ISBN 0-471-19713-0). Read only through the authors' website antipatterns.com: "AntiPatterns, a Brief Tutorial" slide notes and the "AP Catalog" page (last updated 25 Jan 2000), via Internet Archive copies.) *[A; secondary]*
- **Brown et al. 2016.** Cloud Adoption Patterns (Brown, Woolf, De Groot, Hay, Yoder; PLoP papers 2016–2020; book *Cloud Application Architecture Patterns*, 2025). https://kgb1001001.github.io/cloudadoptionpatterns/ *[A/R; full]*
- **Buckingham Shum & Hammond 1994.** Argumentation-Based Design Rationale: What Use at What Cost? (Buckingham Shum & Hammond, 1994). https://people.kmi.open.ac.uk/sbs/papers/Argumentation-IJHCS.pdf (author copy; probable URL of the first run's save) (International Journal of Human-Computer Studies 40(4), 603–652, 1994.) *[M; full]*
- **Buschmann et al. 1996.** *Pattern-Oriented Software Architecture*, vols. 1–5 (Buschmann, Schmidt, Kircher, Henney et al., 1996–2007). https://www.dre.vanderbilt.edu/~schmidt/POSA/ *[A; abstract]*
- **Buschmann et al. 2007.** Past, Present, and Future Trends in Software Patterns (Buschmann, Henney & Schmidt, 2007). https://www.dre.vanderbilt.edu/~schmidt/PDF/ieee-patterns.pdf (F. Buschmann, K. Henney & D. C. Schmidt, *IEEE Software* 24(4), 2007 (IEEE Xplore doc. 4267600); author preprint on Schmidt's site. The authors' POSA5 (*On Patterns and Pattern Languages*, Wiley 2007) is ref. [13]; this article is used here as the authors' own open restatement of POSA5's vocabulary of pattern relationships (POSA5 itself not read).) *[A; full]*
- **c2 wiki, AntiPattern pages.** AntiPattern and AntiPatternTemplate pages, Portland Pattern Repository wiki (c2.com contributors, pages last edited 2012 and 2004). https://c2.com/wiki/remodel/pages/AntiPattern ; https://c2.com/wiki/remodel/pages/AntiPatternTemplate (the wiki's own page-data endpoint) (c2.com wiki pages "AntiPattern" (last edit 21 Nov 2012) and "AntiPatternTemplate" (last edit 12 Dec 2004); community-authored, mostly unsigned.) *[A; full]*
- **c2 wiki, pattern-status pages.** Confidence and validation markers on the c2 wiki: ProtoPattern, RuleOfThree, PatternityTest (c2 wiki contributors, 1995–2011). c2 wiki archived pages (URLs not recorded) (c2 WikiWikiWeb pages ProtoPattern (last edited 17 Feb 2009; contributors incl. T. Coram, D. Hooker, T. Stambaugh), RuleOfThree (18 Nov 2011; J. Coplien, R. Schneider), PatternityTest (29 Jul 2006; A. Cockburn comment).) *[A; full]*
- **Cartwright et al. 2021.** Patterns of Legacy Displacement: hub article (Cartwright, Horn & Lewis, 2021–). copy held from an earlier session (Cartwright, I., Horn, R. & Lewis, J., martinfowler.com hub article.) *[R; partial]*
- **Catrambone & Holyoak 1989.** Overcoming Contextual Limitations on Problem-Solving Transfer (Catrambone & Holyoak, 1989). https://sites.lifesci.ucla.edu/psych-reasoninglab/wp-content/uploads/sites/273/2021/04/Catrambone_Holyoak1989.pdf (Journal of Experimental Psychology: Learning, Memory, and Cognition 15(6):1147–1156; DOI 10.1037/0278-7393.15.6.1147.) *[X; partial]*
- **Chen et al. 2026.** SkillJuror: measuring how agent skill organization changes runtime behavior (Chen, Guo, Huang, Lu, Lin, Zhou & Zhang, 2026). https://arxiv.org/abs/2606.11543 (arXiv 2606.11543v1 (2026).) *[X; partial]*
- **Chi et al. 1982.** Expertise in Problem Solving (Chi, Glaser & Rees, 1982), reporting the problem-sorting study of Chi, Feltovich & Glaser (1981). http://web.archive.org/web/20100725045720id_/http://www.public.asu.edu/~mtchi/papers/ChiGlaserRees.pdf (Internet Archive copy of the first author's page; scanned) (In R. J. Sternberg (Ed.), Advances in the Psychology of Human Intelligence, Vol. 1, pp. 7–75, Erlbaum, 1982. The sorting study is Chi, Feltovich & Glaser, "Categorization and representation of physics problems by experts and novices", Cognitive Science 5(2):121–152 (1981), DOI 10.1207/s15516709cog0502_2 — not openly available; not read.) *[M; partial]*
- **Chrysikou & Weisberg 2005.** Following the Wrong Footsteps: Fixation Effects of Pictorial Examples in a Design Problem-Solving Task (Chrysikou & Weisberg, 2005). https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi?db=pubmed&id=16248755&rettype=abstract&retmode=text (PubMed abstract) (Journal of Experimental Psychology: Learning, Memory, and Cognition 31(5):1134–1148; DOI 10.1037/0278-7393.31.5.1134.) *[X; abstract]*
- **Chung et al. 2004.** Development and Evaluation of Emerging Design Patterns for Ubiquitous Computing (Chung, Hong, Lin, Prabaker, Landay & Liu, 2004). http://www.cs.cmu.edu/~jasonh/publications/dis2004-ubicomp-patterns-final.pdf (Proceedings of DIS 2004 (5th Conference on Designing Interactive Systems), ACM; DOI 10.1145/1013115.1013148.) *[X; full]*
- **CISA 2023.** Best Practices for MITRE ATT&CK® Mapping (CISA with the MITRE ATT&CK team, January 2023 revision). https://www.cisa.gov/sites/default/files/2023-01/Best%20Practices%20for%20MITRE%20ATTCK%20Mapping.pdf (Cybersecurity and Infrastructure Security Agency (CISA), "Best Practices for MITRE ATT&CK® Mapping", January 2023 update (first issued June 2021), TLP:CLEAR.) *[A; partial]*
- **Clippy.** Clippy Documentation: Introduction (Rust project, current 2026). https://doc.rust-lang.org/clippy/ (reconstructed) (doc.rust-lang.org/clippy (introduction page).) *[A; full]*
- **Conklin & Begeman 1988.** gIBIS, a design-rationale tool (Conklin & Begeman, 1988). Read only through Buckingham Shum & Hammond 1994 *[—; secondary]*
- **Context Mapper documentation.** Context Mapper architectural refactorings AR-1…AR-11 (Kapferer & Zimmermann, Context Mapper project, current docs). https://contextmapper.org/docs/architectural-refactorings/; https://contextmapper.org/docs/ar-extract-aggregates-by-volatility/ (Context Mapper documentation, "Architectural Refactorings" and "AR-4: Extract Aggregates by Volatility" (© Context Mapper 2025); O. Zimmermann, "Context Mapper insights" (ozimmer.ch, 2022). Context Mapper results "from joint work by Stefan Kapferer and Olaf Zimmermann".) *[A; full]*
- **Coplien & Harrison 2004.** Organizational Patterns of Agile Software Development (Coplien & Harrison, 2004): table of contents, with Coplien's 2008 ACCU slides. https://www.gbv.de/dms/hebis-mainz/toc/123300924.pdf (library TOC scan) ; https://accu.org/content/conf2008/Coplien-20080405OrgPats.pdf (J. O. Coplien & N. B. Harrison, Pearson Prentice Hall, 2004; J. O. Coplien, *Organizational Patterns — The Foundations of Agile*, ACCU Conference 2008 slides (5 April 2008).) *[A; partial]*
- **Coplien 1996.** Software Patterns (Coplien, 1996). author's free PDF (URL not recorded by the first run) (J. O. Coplien, *Software Patterns*, SIGS Management Briefings, SIGS Books, New York, 1996 (ISBN 1-884842-50-X); free PDF © 2000 Lucent/Bell Labs.) *[A; partial]*
- **Coplien 2008.** "Organizational Patterns — The Foundations of Agile" (Coplien, ACCU Conference 2008 slides, 5 April 2008). https://accu.org/content/conf2008/Coplien-20080405OrgPats.pdf *[A; full]*
- **Cordeiro et al. 2024.** An empirical study on the code refactoring capability of large language models (Cordeiro, Noei & Zou, 2024). https://arxiv.org/abs/2411.02320 (arXiv 2411.02320v1 (2024), Queen's University.) *[X; partial]*
- **Corneli et al. 2021.** Patterns of Patterns: A Methodological Reflection on the Future of Design Pattern Methods (Corneli, Murphy, Puzio, Vivier, Alhasan, Bruno, Pierce & Danoff, 2021). https://arxiv.org/abs/2107.10497 (PLoP'21 (Hillside, Oct 2021); arXiv:2107.10497v3 [cs.SI], 6 Apr 2022.) *[A; partial]*
- **Cunningham & Mehaffy 2013.** Wiki as Pattern Language (Cunningham & Mehaffy, 2013). PLoP 2013 paper PDF (URL not recorded) (W. Cunningham & M. W. Mehaffy, Proc. 20th Conference on Pattern Languages of Programs (PLoP 2013), Monticello IL, 2013 (review version; first-person history plus theory, as the note to reviewers states).) *[A; partial]*
- **Cunningham, c2 wiki.** WikiHistory, PortlandPatternRepository and PatternIndex pages (Cunningham and c2 wiki contributors, 1995–2007). http://c2.com/wiki/remodel/pages/WikiHistory ; …/PortlandPatternRepository ; …/PatternIndex (pages of the WikiWikiWeb (c2.com), the first wiki, founded 25 March 1995 as a supplement to the Portland Pattern Repository; retrieved as JSON from the c2 "remodel" archive.) *[R; full]*
- **Cutumisu et al. 2006.** Evaluating Pattern Catalogs: The Computer Games Experience (Cutumisu, Onuczko, Szafron, Schaeffer, McNaughton, Roy, Siegel & Carbonaro, 2006). https://webdocs.cs.ualberta.ca/~jonathan/publications/ai_publications/icse06.pdf (author's university page) (Proceedings of the 28th International Conference on Software Engineering (ICSE 2006), pp. 132–141 (authors' pre-print).) *[M; partial]*
- **Daly et al. 2012.** Assessing Design Heuristics for Idea Generation in an Introductory Engineering Course (Daly, Christian, Yilmaz, Seifert & Gonzalez, 2012); with the card form and the mining method. https://www.designheuristics.com/wp-content/uploads/2012/08/4_IJEE_2012.pdf ; https://www.designheuristics.com/wp-content/uploads/2012/08/1_JEE_2012.pdf ; https://www.designheuristics.com/wp-content/uploads/2012/08/See77CardsExamples.pdf (International Journal of Engineering Education 28(2):463–473 (2012). Companion sources: Daly, Yilmaz, Christian, Seifert & Gonzalez 2012, "Design Heuristics in Engineering Concept Generation", Journal of Engineering Education 101(4):601–629, DOI 10.1002/j.2168-9830.2012.tb01121.x (author manuscript); and Design Heuristics, LLC, sample card PDF (2012).) *[M; full]*
- **Dawes & Ostwald 2020.** "The mathematical structure of Alexander's A Pattern Language: an analysis of the role of invariant patterns" (Dawes & Ostwald, 2020; online 2018), *Environment and Planning B* 47(1):7–24, DOI 10.1177/2399808318761396; with their 2017 taxonomy of the critical response, *City, Territory and Architecture* 4, DOI 10.1186/s40410-017-0073-1. Crossref abstract, and findings quoted by Corneli et al. 2021; the 2017 publisher pages served a bot wall *[M; abstract]*
- **Dearden & Finlay 2006.** Pattern Languages in HCI: A Critical Review (Dearden & Finlay, 2006). https://shura.shu.ac.uk/22/2/DeardenFinlayFormatted.pdf (A. Dearden & J. Finlay, *Human–Computer Interaction* 21(1), 2006, pp. 49–102, DOI 10.1207/s15327051hci2101_3.) *[M; partial]*
- **Demeyer et al. 2003.** Object-Oriented Reengineering Patterns (Demeyer, Ducasse & Nierstrasz, 2003; open re-release 2008–2009). https://github.com/SquareBracketAssociates/OORP (Introduction.tex, Redistribute.tex, Thumbnails.tex; Preface.tex fetched as https://raw.githubusercontent.com/SquareBracketAssociates/OORP/master/Preface.tex) (S. Demeyer, S. Ducasse, O. Nierstrasz, *Object-Oriented Reengineering Patterns*, Morgan Kaufmann, 2003; re-released under CC BY-SA (Square Bracket Associates, 2009); LaTeX sources on GitHub.) *[A; partial]*
- **Di Nucci et al. 2018.** Detecting code smells using machine learning techniques: are we there yet? (Di Nucci, Palomba, Tamburri, Serebrenik & De Lucia, 2018). author copy (URL not logged by the first run) (Proc. IEEE 25th International Conference on Software Analysis, Evolution and Reengineering (SANER 2018), pp. 612–621; doi:10.1109/SANER.2018.8330266.) *[X; partial]*
- **Di Penta et al. 2008.** An empirical study of the relationships between design pattern roles and class change proneness (Di Penta, Cerulo, Guéhéneuc & Antoniol, 2008). author preprint (the first run; host inferred: rcost.unisannio.it/mdipenta) (Proc. 24th IEEE Int. Conf. on Software Maintenance (ICSM 2008), pp. 217–226; DOI 10.1109/ICSM.2008.4658070.) *[M; partial]*
- **Dinu et al. 2026.** SmellBench: evaluating LLM agents on architectural code smell repair (Dinu, Mihăescu & Rebedea, 2026). https://arxiv.org/abs/2605.07001 (arXiv 2605.07001v2 (2026).) *[X; partial]*
- **Dominus 2006.** Design patterns of 1972, and Ralph Johnson on design patterns (Dominus, 2006). https://blog.plover.com/prog/design-patterns.html ; https://blog.plover.com/prog/johnson.html (Blog posts, The Universe of Discourse, 11 Sep 2006 and 3 Oct 2006.) *[A; full]*
- **Dordowsky 2015.** Leaf-level specification advice from a DO-178C Frama-C study (Dordowsky, F-IDE 2015). https://arxiv.org/pdf/1508.03894 *[R; full]*
- **Dwyer et al. 1999.** Patterns in Property Specifications for Finite-State Verification (Dwyer, Avrunin & Corbett, 1999). https://www.cs.colostate.edu/~france/CS614/Readings/Readings2011/PropPatterns2p411-dwyer.pdf (course reading copy; the ACM DL PDF was behind a bot wall) (Proc. 21st ICSE, 1999, pp. 411–420; DOI 10.1145/302405.302672. Companion: FMSP '98 "Property specification patterns for finite-state verification" (saved as DV-dwyer1998-fmsp, not read in detail).) *[M; partial]*
- **Ellis et al. 2007.** The factory pattern in API design: a usability evaluation (Ellis, Stylos & Myers, 2007). https://www.cs.cmu.edu/~NatProg/papers/Ellis2007FactoryUsability.pdf (Proc. 29th Int. Conf. on Software Engineering (ICSE 2007), pp. 302–312; DOI 10.1109/ICSE.2007.85.) *[X; partial]*
- **ESLint.** Rule Deprecation (ESLint documentation, current 2026). https://eslint.org/docs/latest/use/rule-deprecation (eslint.org/docs/latest/use/rule-deprecation.) *[A; full]*
- **Evans 2015.** Domain-Driven Design Reference: Definitions and Pattern Summaries (Evans, 2015). domainlanguage.com PDF (the first run did not log the exact URL) (Evans, E., Domain Language, Inc., 2015 (acknowledgements dated June 2014); CC BY 4.0.) *[A; partial]*
- **Faghih et al. 2025.** Tool preferences in agentic LLMs are unreliable (Faghih, Wang, Cheng, Bharti, Sriramanan, Balasubramanian, Hosseini & Feizi, 2025). https://arxiv.org/abs/2505.18135 (arXiv 2505.18135v2 (2025), University of Maryland.) *[X; partial]*
- **Farshidi et al. 2020.** Capturing software architecture knowledge for pattern-driven design (Farshidi, Jansen & van der Werf, 2020). https://arxiv.org/pdf/2005.08393 (the first run did not log the exact URL) (Journal of Systems and Software 169 (2020) 110714; DOI 10.1016/j.jss.2020.110714. Read as arXiv:2005.08393v1 (17 May 2020).) *[M; partial]*
- **Feather 1987.** A survey of program transformation approaches (Feather, 1987). Not searched: the pass had used its search budget *[—; not read]*
- **Feathers 2004.** Working Effectively with Legacy Code: problem-indexed chapters, the seam model, dependency-breaking techniques (Feathers, 2004). https://www.informit.com/store/working-effectively-with-legacy-code-9780131177055 ; https://www.informit.com/content/images/0131177052/samplechapter/0131177052_ch04.pdf (M. C. Feathers, *Working Effectively with Legacy Code*, Prentice Hall, 2004 (ISBN 0-13-117705-2); table of contents from the publisher's store page; ch. 4 "The Seam Model" publisher sample chapter (pp. 29–44).) *[A; partial]*
- **Fehling et al. 2014.** *Cloud Computing Patterns* (Fehling, Leymann, Retter, Schupeck & Arbitter, 2014; cloudcomputingpatterns.org). http://www.cloudcomputingpatterns.org/ *[A; full]*
- **Fei et al. 2025.** MCP-Zero: active tool discovery for autonomous LLM agents (Fei, Zheng & Feng, 2025). https://arxiv.org/abs/2506.01056 (arXiv 2506.01056v4 (2025).) *[X; partial]*
- **Fickas 1980.** Automatic Goal-Directed Program Transformation (Fickas, 1980). https://cdn.aaai.org/AAAI/1980/AAAI80-019.pdf (Proceedings of the First National Conference on Artificial Intelligence (AAAI-80), pp. 68–70, 1980. Precursor of Fickas's "Glitter" system (Fickas 1985, "Automating the transformational development of software", IEEE TSE SE-11(11):1268–1277 — not accessible, see Leads).) *[R; full]*
- **Fincher 2004.** PLML page and "PLML extension: concerns" (Fincher, 2004–2006). https://www.cs.kent.ac.uk/people/staff/saf/patterns/plml.html ; https://www.cs.kent.ac.uk/people/staff/saf/patterns/concerns.html (S. Fincher, "PLML: Pattern Language Markup Language" (web page, created 7 July 2004, last updated 1 Feb 2006); and her e-mail reply of 23 July 2004 to D. Bienhaus on his extended PLML, published on the same site.) *[R; full]*
- **Fincher et al. 2003.** Perspectives on HCI Patterns: Concepts and Tools (introducing PLML) (Fincher et al., 2003). https://www.cs.kent.ac.uk/people/staff/saf/patterns/CHI2003WorkshopReport.doc (Report of the CHI 2003 workshop "Perspectives on HCI Patterns: Concepts and Tools"; published as S. Fincher, "Perspectives on HCI patterns: concepts and tools (introducing PLML)", Interfaces (BCS HCI) 56:26–28, Sept. 2003. PLML v1.1 DTD.) *[A; full]*
- **Ford et al. 2021.** *Software Architecture: The Hard Parts* decomposition patterns and granularity drivers (Ford, Richards, Sadalage & Dehghani, 2021). https://developertoarchitect.com/training/architecture-hard-parts.html (course outline by co-author Richards) *[A; secondary]*
- **Fowler & Beck 2018.** "Bad Smells in Code", ch. 3 of *Refactoring*, 2nd ed. (Fowler & Beck, 2018). https://www.informit.com/articles/article.aspx?p=2952392 (publisher excerpt "When to Start Refactoring Code—and When to Stop", InformIT, 19 November 2018, one web page per smell; the first page also held from an earlier session) *[A; partial]*
- **Fowler & Sadalage 2016.** "Evolutionary Database Design" (Fowler & Sadalage, 2003; complete rewrite May 2016). https://martinfowler.com/articles/evodb.html (martinfowler.com) *[A; full]*
- **Fowler 2000.** "Is Design Dead?" (Fowler, 2000; revised May 2004). https://martinfowler.com/articles/designDead.html (martinfowler.com essay) *[A; full]*
- **Fowler 2002.** Patterns of Enterprise Application Architecture: online catalogue (Fowler, 2002/2003). https://martinfowler.com/eaaCatalog/ (reconstructed; page title matches) (Fowler, M., *Patterns of Enterprise Application Architecture*, Addison-Wesley, 2002; online catalogue page dated 5 March 2003.) *[A; full]*
- **Fowler 2004a.** What counts as a refactoring: DefinitionOfRefactoring, RefactoringMalapropism, Workflows of Refactoring (Fowler, 2004, 2004, 2014). https://martinfowler.com/bliki/DefinitionOfRefactoring.html; https://martinfowler.com/articles/workflowsOfRefactoring/ (M. Fowler, bliki "DefinitionOfRefactoring" (1 Sep 2004); "RefactoringMalapropism" (3 Jan 2004); infodeck "Workflows of Refactoring" (8 Jan 2014), martinfowler.com.) *[A; full]*
- **Fowler 2004b.** "StranglerApplication" (Fowler, bliki, 29 June 2004), kept as "OriginalStranglerFigApplication". martinfowler.com; copy held from an earlier session *[R; full]*
- **Fowler 2006.** Writing Software Patterns (Fowler, 2006). https://martinfowler.com/articles/writingPatterns.html (M. Fowler, "Writing Software Patterns", martinfowler.com, 1 Aug 2006 (draft April 2003; revised 3 Aug 2020).) *[A; full]*
- **Fowler 2014.** "BranchByAbstraction" (Fowler, bliki, 7 January 2014). martinfowler.com; copy held from an earlier session *[A; full]*
- **Fowler 2018.** Refactoring, 2nd edition: the catalogue, its online cards, and the edition change (Fowler, 2018). https://refactoring.com/catalog/ (+ extractFunction.html, splitPhase.html); https://martinfowler.com/bliki/DuplexBook.html; https://www.informit.com/store/refactoring-improving-the-design-of-existing-code-9780134757599 (M. Fowler, *Refactoring: Improving the Design of Existing Code*, 2nd ed., Addison-Wesley, 2018 (1st ed. 1999); online catalogue refactoring.com/catalog; author's memos on the new edition (martinfowler.com, 2017–2018); bliki "DuplexBook" (2007).) *[R; full]*
- **Fowler 2019.** Renaming of "StranglerApplication" to "StranglerFigApplication" (Fowler, 29 April 2019), as recorded on the bliki page. Copy held from an earlier session *[R; full]*
- **Fowler 2024.** "Strangler Fig" (Fowler, 22 August 2024), the rewritten bliki entry. martinfowler.com; copy held from an earlier session *[R; full]*
- **Frakes & Pole 1994.** An Empirical Study of Representation Methods for Reusable Software Components (Frakes & Pole, 1994). http://eprints.cs.vt.edu/archive/00000392/ (abstract page; full text marked "NotOnline") (IEEE Transactions on Software Engineering 20(8), 617–630, 1994; DOI 10.1109/32.310671; also Virginia Tech CS TR-94-10.) *[X; abstract]*
- **Frauenberger et al. 2007.** Pattern Design in the Context Space: paco — a methodological framework for designing auditory display with patterns (Frauenberger, Stockman & Bourguet, 2007). https://plopcon.org/proceedings/plop/2007/frauenberger.pdf (reconstructed from the PLoP 2007 proceedings page) (Proceedings of the 13th International Conference on Auditory Display (ICAD 2007), Montréal; also listed in the PLoP 2007 proceedings.) *[A; partial]*
- **Funke & Lago 2025.** Towards an Architectural Perspective for Sustainability: Bundle the Needs from Industry (Funke & Lago, 2025) — with evidence on Rozanski & Woods's perspective catalogue. https://arxiv.org/pdf/2508.20774 (arXiv:2508.20774v1 (28 August 2025); poster version in CEUR-WS vol. 3921 (per search result). Rozanski & Woods, *Software Systems Architecture* (2005; 2nd ed. 2011) was not read directly.) *[M; partial]*
- **Gabriel 1996.** Patterns of Software: Tales from the Software Community (Gabriel, 1996), with a Foreword by Alexander. https://www.dreamsongs.com/Files/PatternsOfSoftware.pdf (inferred; author's free PDF) (R. P. Gabriel, Oxford University Press, 1996; Foreword by C. Alexander (May 1996). Chapters read: Foreword; "Habitability and Piecemeal Growth"; "Pattern Languages"; "The Failure of Pattern Languages".) *[A; partial]*
- **Galhardo et al. 2020.** Measurements of the Most Significant Software Security Weaknesses (Galhardo, Mell, Bojanova & Gueye, 2020). https://arxiv.org/pdf/2104.05375v1 (Annual Computer Security Applications Conference (ACSAC 2020), Austin; DOI 10.1145/3427228.3427257; arXiv:2104.05375v1.) *[M; full]*
- **Gamma et al. 1994.** Design Patterns: Elements of Reusable Object-Oriented Software — Preface, Abstract Factory entry, and chapter 1 selection aids (Gamma, Helm, Johnson & Vlissides, 1994). https://www.informit.com/store/design-patterns-elements-of-reusable-object-oriented-9780201633610 ; https://www.informit.com/articles/article.aspx?p=1398599 ; https://mrcet.com/downloads/digital_notes/CSE/IV%20Year/DESIGN%20PATTERNS.pdf ; IARE lecture notes (https://www.iare.ac.in/sites/default/files/lecture_notes/DP%20Lecture%20Notes.pdf per search result; the first run did not log its URL) (Addison-Wesley, 1994 (Preface dated August 1994). Publisher texts on InformIT: the Preface (store page) and "Design Patterns: Abstract Factory" (article p=1398599, 2009). Chapter 1 (§§1.3, 1.5–1.8) and ch. 6 were read only through university course notes that reproduce the book's headings and lists.) *[A; full]*
- **Gamma, Helm & Johnson 2009.** Design Patterns 15 Years Later: An Interview with Erich Gamma, Richard Helm, and Ralph Johnson (O'Brien, interviewer; 2009). https://www.informit.com/articles/article.aspx?p=1404056 (InformIT, 22 October 2009.) *[A; full]*
- **Gan & Sun 2025.** RAG-MCP: mitigating prompt bloat in LLM tool selection via retrieval-augmented generation (Gan & Sun, 2025). https://arxiv.org/abs/2505.03275 (arXiv 2505.03275v1 (2025).) *[X; full]*
- **Gao et al. 2026.** SkillReducer: optimizing LLM agent skills for token efficiency (Gao, Li, Yuan, Ji, Ma & Wang, 2026). https://arxiv.org/abs/2603.29919 (arXiv 2603.29919v2 (2026), HKUST et al.) *[X; partial]*
- **Garcia et al. 2009.** Toward a catalogue of architectural bad smells (Garcia, Popescu, Edwards & Medvidovic, 2009). author copy (URL not logged by the first run) (QoSA 2009, Lecture Notes in Computer Science, pp. 146–162; doi:10.1007/978-3-642-02351-4_10. Companion short paper: "Identifying architectural bad smells", CSMR 2009, doi:10.1109/csmr.2009.59 (not read; the only open copy found was a Dropbox link on the first author's publications page, not fetched).) *[R; partial]*
- **Gautam et al. 2025.** RefactorBench: evaluating stateful reasoning in language agents through code (Gautam, Garg, Jang, Sundaresan & Zilouchian Moghaddam, 2025). https://arxiv.org/pdf/2503.07832 (ICLR 2025; arXiv 2503.07832v1.) *[X; partial]*
- **Gentner & Markman 1997.** Structure Mapping in Analogy and Similarity (Gentner & Markman, 1997). http://groups.psych.northwestern.edu/gentner/papers/GentnerMarkman97.pdf (American Psychologist 52(1):45–56; DOI 10.1037/0003-066X.52.1.45.) *[M; partial]*
- **Gentner et al. 1993.** The Roles of Similarity in Transfer: Separating Retrievability from Inferential Soundness (Gentner, Rattermann & Forbus, 1993); with MAC/FAC (Gentner & Forbus, 1991). http://groups.psych.northwestern.edu/gentner/papers/GentnerRattForbus93.pdf ; https://escholarship.org/content/qt1gb7n02g/qt1gb7n02g.pdf (Cognitive Psychology 25:524–575; DOI 10.1006/cogp.1993.1013. Companion: Gentner & Forbus, "MAC/FAC: A Model of Similarity-based Retrieval", Proceedings of the 13th Annual Conference of the Cognitive Science Society (1991), pp. 504–509 (eScholarship).) *[X; partial]*
- **Gentner et al. 2003.** Learning and Transfer: A General Role for Analogical Encoding (Gentner, Loewenstein & Thompson, 2003). http://groups.psych.northwestern.edu/gentner/papers/GentnerLoewensteinThompson03.pdf (Journal of Educational Psychology 95(2):393–408; DOI 10.1037/0022-0663.95.2.393.) *[X; partial]*
- **Gick & Holyoak 1980.** Analogical Problem Solving (Gick & Holyoak, 1980). https://sites.lifesci.ucla.edu/psych-reasoninglab/wp-content/uploads/sites/273/2021/04/Gick-Holyoak1980Analogical-Problem-Solving.pdf (second author's lab site; scanned) (Cognitive Psychology 12:306–355; DOI 10.1016/0010-0285(80)90013-4.) *[X; partial]*
- **Gick & Holyoak 1983.** Schema Induction and Analogical Transfer (Gick & Holyoak, 1983). https://sites.lifesci.ucla.edu/psych-reasoninglab/wp-content/uploads/sites/273/2021/04/Gick_Holyoak1983_SchemaInduction.pdf (Cognitive Psychology 15:1–38; DOI 10.1016/0010-0285(83)90002-6.) *[X; partial]*
- **Gloaguen et al. 2026.** Evaluating AGENTS.md: are repository-level context files helpful for coding agents? (Gloaguen, Mündler, Müller, Raychev & Vechev, 2026). https://arxiv.org/pdf/2602.11988 (arXiv 2602.11988v1 (2026), ETH Zurich / LogicStar.) *[X; partial]*
- **Golubev et al. 2021.** One Thousand and One Stories: A Large-Scale Survey of Software Refactoring (Golubev, Kurbatova, AlOmar, Bryksin & Mkaouer, 2021). arXiv PDF (the first run did not record the exact URL) (Proc. ESEC/FSE 2021, pp. 1303–1313, DOI 10.1145/3468264.3473924 (Crossref-verified); arXiv:2107.07357v2.) *[M; partial]*
- **Google AIPs.** Google API Improvement Proposals (AIPs; google.aip.dev). https://google.aip.dev/1 ; https://google.aip.dev/general *[A; full]*
- **Goulart et al. 2026.** Field-aware agent skill retrieval (Goulart, Wu, Wan, Papalexakis & Hong, 2026). https://arxiv.org/abs/2608.02880 (Lifelong Agent Workshop at COLM 2026; arXiv 2608.02880v3.) *[X; full]*
- **GOV.UK Design System.** GOV.UK Design System: Contribution criteria; Component lifecycle statuses; Propose a component or pattern (Government Digital Service, pages current 2026). https://design-system.service.gov.uk/community/contribution-criteria/ ; https://design-system.service.gov.uk/community/component-lifecycle-statuses/ ; https://design-system.service.gov.uk/community/propose-a-component-or-pattern/ (design-system.service.gov.uk/community pages.) *[A; full]*
- **Gu et al. 2015.** Certified abstraction layers and deep specifications (CertiKOS; Gu, Koenig, Ramananandro, Shao, Wu, Weng, Zhang & Guo, POPL 2015). https://flint.cs.yale.edu/flint/publications/dscal.pdf *[T/R; partial]*
- **Guttman & Thayer 2000.** Disjoint-encryption rule for protocol composition (Guttman & Thayer, CSFW 2000; extended by Malladi 2010). https://arxiv.org/pdf/1003.5384v2 (Malladi's extension) *[T; secondary]*
- **Gysel & Kölbener 2015.** Service Cutter: coupling-criteria catalogue and tool (Gysel & Kölbener, 2015; Context Mapper integration). copy held from an earlier session (Gysel, M. & Kölbener, L., *Service Cutter: A Structured Way to Service Decomposition*, Bachelor thesis, HSR Hochschule für Technik Rapperswil, 2015; Context Mapper documentation, "Service Cutter Generators".) *[A; partial]*
- **Hahsler 2005.** A quantitative study of the adoption of design patterns by open source software developers (Hahsler, 2005). author preprint (the first run; host inferred: author's site) (In S. Koch (ed.), Free/Open Source Software Development, Idea Group, 2005 (chapter; preprint says "To appear: 2004"; pages and DOI not verified).) *[M; partial]*
- **Hall et al. 2014.** Some code smells have a significant but small effect on faults (Hall, Zhang, Bowes & Sun, 2014). author copy (URL not logged by the first run) (ACM Transactions on Software Engineering and Methodology 23(4), 2014, 39 pp.; doi:10.1145/2629648 (the author copy is headed "Article 39 … March 2013"; metadata checked on Crossref).) *[M; partial]*
- **Hamdy & Elsayed 2018.** Automatic Recommendation of Software Design Patterns: Text Retrieval Approach (Hamdy & Elsayed, 2018). http://www.jsoftware.us/vol13/331-IE016.pdf (Journal of Software 13(4):260–268; DOI 10.17706/jsw.13.4.260-268.) *[X; full]*
- **Han et al. 2026a.** Skill-Use: can LLMs actually use skills in agentic harnesses? (Han, Xu, Liao, Wang, Jiang, Di, Lu, Hu & Xiao, 2026). https://arxiv.org/abs/2608.04828 (arXiv 2608.04828v1 (2026), Tencent Hunyuan with ECNU/HKUST/Fudan.) *[X; partial]*
- **Han et al. 2026b.** SWE-Skills-Bench: do agent skills actually help in real-world software engineering? (Han, Zhang, Fang, Song, Chen, Sun & Hu, 2026). https://arxiv.org/abs/2603.15401 (arXiv 2603.15401v1 (2026), preprint with preliminary results; Nanjing University / MBZUAI.) *[X; partial]*
- **Hanmer 2012.** Pattern Mining Patterns (Hanmer, 2012). https://plopcon.org/proceedings/plop/2012/papers/20-hanmer.pdf (reconstructed from the PLoP 2012 proceedings page link "papers/20-hanmer.pdf") (PLoP '12, Tucson; ACM 978-1-4503-2786-2. Shepherded by Michael Weiss.) *[A; full]*
- **HaRe catalogue.** Refactorings for Haskell (HaRe catalogue; Refactoring Functional Programs project, Kent, c. 2003–2005). https://www.cs.kent.ac.uk/projects/refactor-fp/catalogue/ and its schema page *[A/T; full]*
- **Harrison & Avgeriou 2010.** How do architecture patterns and tactics interact? A model and annotation (Harrison & Avgeriou, 2010). https://pure.rug.nl/ws/files/2617153/2010JSystSoftwHarrison.pdf (the research.rug.nl/files URL for the same file returned a bot-wall page) (Journal of Systems and Software 83(10): 1735–1758, 2010; DOI 10.1016/j.jss.2010.04.067 (publisher's PDF self-archived under the Dutch "Taverne" provision).) *[M; partial]*
- **Harrison 1999.** The Language of Shepherding: A Pattern Language for Shepherds and Sheep (Harrison, 1999). PDF linked from https://hillside.net/index.php/the-language-of-shepherding (exact PDF URL not logged by the first run) (PLoP 1999 paper (Lucent Technologies, "Permission granted to copy for PLoP 1999"); later in Pattern Languages of Program Design 5 (2006).) *[A; full]*
- **Harrison et al. 2007.** Using Patterns to Capture Architectural Decisions (Harrison, Avgeriou & Zdun, 2007). https://pure.rug.nl/ws/files/2815284/2007IEEESoftwHarrison.pdf (the research.rug.nl/files URL returned a bot-wall page) (IEEE Software 24(4): 38–45, 2007; DOI 10.1109/MS.2007.124 (publisher's PDF self-archived under the Dutch "Taverne" provision).) *[A; partial]*
- **Hasan et al. 2026.** Model Context Protocol (MCP) tool descriptions are smelly! Towards improving AI agent efficiency with augmented MCP tool descriptions (Hasan, Li, Rajbahadur, Adams & Hassan, 2026). https://arxiv.org/abs/2602.14878 (arXiv 2602.14878v3 (2026), Queen's University; 52 pp.) *[M; partial]*
- **Hellerstein & Alvaro 2019.** CALM theorem (Hellerstein & Alvaro, "Keeping CALM", CACM 2020; arXiv 2019). https://arxiv.org/pdf/1901.01930v2 *[T; partial]*
- **Henninger & Ashokkumar 2005.** An ontology-based infrastructure for pattern languages (Henninger & Ashokkumar, 2005). Not searched: the pass had used its search budget *[—; not read]*
- **Henninger & Corrêa 2007.** Software Pattern Communities: Current Practices and Challenges (Henninger & Corrêa, 2007). https://hillside.net/plop/2007/papers/PLoP2007_HenningerAndCorrea.pdf (S. Henninger & V. Corrêa, Proc. 14th Conference on Pattern Languages of Programs (PLoP 2007), Monticello IL, 2007, pp. 1–19, DOI 10.1145/1772070.1772087 (per Crossref); hillside.net copy.) *[M; full]*
- **HHS 2006.** Research-Based Web Design & Usability Guidelines (U.S. Department of Health and Human Services with GSA, 2006 edition). https://web.archive.org/web/2020id_/https://www.usability.gov/sites/default/files/documents/guidelines_book.pdf (Internet Archive copy; the live usability.gov URL now redirects to an unrelated digital.gov page, saved in disc/) (HHS/GSA, 2006 edition (ISBN 0-16-076270-7; updates the 2004 edition), 292 pp.) *[M; partial]*
- **Hillside Group 2026.** Submissions — PLoP 2026 (Hillside Group, 2026). https://plopcon.org/plop2026/submissions/ (plopcon.org, call for submissions for the 33rd PLoP (2026).) *[A; full]*
- **Hohpe & Woolf 2003.** Enterprise Integration Patterns: Introduction, Message Routing introduction and pattern pages (Hohpe & Woolf, 2003; site maintained since). https://www.enterpriseintegrationpatterns.com/patterns/messaging/Introduction.html ; …/MessageRoutingIntro.html ; …/Aggregator.html ; …/index.html (Hohpe, G. & Woolf, B., *Enterprise Integration Patterns: Designing, Building, and Deploying Messaging Solutions*, Addison-Wesley, 2003. Book text republished by the authors on enterpriseintegrationpatterns.com (Introduction; ch. 7 introduction; abridged pattern pages).) *[A; partial]*
- **Holyoak & Koh 1987.** Surface and Structural Similarity in Analogical Transfer (Holyoak & Koh, 1987). https://sites.lifesci.ucla.edu/psych-reasoninglab/wp-content/uploads/sites/273/2021/04/HollyoakKoh1987.pdf (Memory & Cognition 15(4):332–340; DOI 10.3758/BF03197035.) *[X; partial]*
- **Hong et al. 2025.** Context rot: how increasing input tokens impacts LLM performance (Hong, Troynikov & Huber / Chroma, 2025). https://trychroma.com/research/context-rot (Chroma technical report, 14 July 2025.) *[R; partial]*
- **Horikawa et al. 2025.** Agentic refactoring: an empirical study of AI coding agents (Horikawa, Li, Kashiwa, Adams, Iida & Hassan, 2025). https://arxiv.org/pdf/2511.04824 (arXiv 2511.04824v1 (2025).) *[M; partial]*
- **Hsieh et al. 2023.** Tool documentation enables zero-shot tool-usage with large language models (Hsieh, Chen, Li, Fujii, Ratner, Lee, Krishna & Pfister, 2023). https://arxiv.org/abs/2308.00675 (arXiv 2308.00675v1 (2023), U. Washington / Google.) *[X; partial]*
- **Hüttel et al. 2016.** "Foundations of session types and behavioural contracts" (Hüttel et al., 2016). ACM Computing Surveys; found as a lead, not fetched *[—; not read]*
- **Iba & Isaku 2016.** A Pattern Language for Creating Pattern Languages: 364 Patterns for Pattern Mining, Writing, and Symbolizing (Iba & Isaku, 2016). https://plopcon.org/proceedings/plop/2016/papers/iba-2.pdf (reconstructed from the PLoP 2016 proceedings page) (PLoP '16, Monticello; HILLSIDE 978-1-941652-04-6; 63 pp.) *[R; partial]*
- **Ivers et al. 2022.** Industry Experiences with Large-Scale Refactoring (Ivers, Nord, Ozkaya, Seifried, Timperley & Kessentini, 2022). copy held from an earlier session (ESEC/FSE 2022 industry track; arXiv:2202.00173v2 (Feb 2022).) *[M; partial]*
- **Izurieta & Bieman 2007.** How software designs decay: a pilot study of pattern evolution (Izurieta & Bieman, 2007). author preprint (the first run; host inferred: Colorado State University) (Proc. 1st Int. Symposium on Empirical Software Engineering and Measurement (ESEM 2007), pp. 449–451 per Crossref (the preprint header says 459–461); DOI 10.1109/ESEM.2007.55.) *[M; full]*
- **Jackson 2022.** Concept design moves (Jackson, NFM 2022; *The Essence of Software*, 2021). "Concept Design Moves" preprint (URL not recorded); https://essenceofsoftware.com/ *[A; partial]*
- **Jansson & Smith 1991.** Design Fixation (Jansson & Smith, 1991). https://cecas.clemson.edu/cedar/wp-content/uploads/2016/07/9-JanssonAndSmith1991.pdf (copy on a Clemson design-research lab site; scanned) (Design Studies 12(1):3–11; DOI 10.1016/0142-694X(91)90003-F.) *[X; full]*
- **Jaroslawicz et al. 2025.** How many instructions can LLMs follow at once? IFScale (Jaroslawicz, Whiting, Shah & Maamari, 2025). https://arxiv.org/abs/2507.11538 (arXiv 2507.11538v1 (2025), Distyl AI.) *[X; partial]*
- **Järvenpää et al. 2024.** A Synthesis of Green Architectural Tactics for ML-Enabled Systems (Järvenpää, Lago, Bogner, Lewis, Muccini & Ozkaya, 2024). https://arxiv.org/pdf/2312.09610v3 (ICSE-SEIS 2024, DOI 10.1145/3639475.3640111; arXiv:2312.09610v3 (14 Oct 2024).) *[A; partial]*
- **Jeanmart et al. 2009.** Impact of the Visitor pattern on program comprehension and maintenance (Jeanmart, Guéhéneuc, Sahraoui & Habra, 2009). the first run; host inferred: ptidej.net (Proc. 3rd Int. Symposium on Empirical Software Engineering and Measurement (ESEM 2009), pp. 69–78; DOI 10.1109/ESEM.2009.5316015.) *[X; full]*
- **Jerzyk & Madeyski 2023.** Code Smells: A Comprehensive Online Catalog and Taxonomy (Jerzyk & Madeyski, 2022/2023), with the online catalogue. preprint (URL not logged by the first run); http://luzkan.github.io/smells ; http://luzkan.github.io/smells/base-class-depends-on-subclass (M. Jerzyk, L. Madeyski, "Code Smells: A Comprehensive Online Catalog and Taxonomy". Preprint read; the saved text carries no venue or date (its taxonomy table is headed "Proposed Taxonomy as of 2022"). The the first run filed it as 2023, and the published venue was not verified here. Catalogue: https://luzkan.github.io/smells/ from repository github.com/luzkan/smells.) *[A; partial]*
- **Jimenez 2006.** AntiPatterns (Jimenez, 2006). http://web.archive.org/web/20170101214847/http://antipatterns.com/EdJs_Paper/Antipatterns.html (E. Jimenez, "AntiPatterns", paper dated 24 Apr 2006, hosted at antipatterns.com/EdJs_Paper/.) *[A; full]*
- **Joshi 2020.** Patterns of Distributed Systems: catalogue page (2023) and original overview article (2020) (Joshi). https://martinfowler.com/articles/patterns-of-distributed-systems/ (catalogue page; reconstructed) ; https://web.archive.org/web/20210618053940/https://martinfowler.com/articles/patterns-of-distributed-systems/ (og:url) (Joshi, U., "Catalog of Patterns of Distributed Systems", martinfowler.com, 23 November 2023; "Patterns of Distributed Systems" overview article (2020 version, via Internet Archive capture of 18 June 2021); book *Patterns of Distributed Systems*, Addison-Wesley, 2023.) *[A; full]*
- **Kaloroumakis & Smith 2021.** Toward a Knowledge Graph of Cybersecurity Countermeasures [D3FEND] (Kaloroumakis & Smith, 2021). https://d3fend.mitre.org/re.) *[R; partial]*
- **Kampffmeyer & Zschaler 2007.** Finding the Pattern You Need: The Design Pattern Intent Ontology (Kampffmeyer & Zschaler, 2007). author preprint PDF (15 pp.); the first run did not log its URL — an author copy is listed at https://steffen-zschaler.de/assets/pdf/models07_dpio.pdf (search result, not re-fetched). (MoDELS 2007, LNCS 4735, pp. 211–225, Springer; DOI 10.1007/978-3-540-75209-7_15.) *[A; full]*
- **Kang et al. 2026.** SkillRet: a large-scale benchmark for skill retrieval in LLM agents (Kang, Cho & Kim, 2026). https://arxiv.org/abs/2605.05726 (arXiv 2605.05726v3 (2026), ThakiCloud / Korea University.) *[X; partial]*
- **Kerievsky 2002.** Refactoring To Patterns, public draft v0.15 and the catalogue's evolution 2002–2004 (Kerievsky, 2002/2004). http://web.archive.org/web/20020614235343/http://www.industriallogic.com/papers/rtp015.pdf; http://web.archive.org/web/20020614235343/http://www.industriallogic.com:80/xp/refactoring/index.html; http://web.archive.org/web/20040115091042/http://www.industriallogic.com:80/xp/refactoring/catalog.html (J. Kerievsky, *Refactoring To Patterns*, draft version 0.15, Industrial Logic, 22 May 2002, 137 pp. (author-released PDF); project pages industriallogic.com/xp/refactoring/ (June 2002 and January 2004 snapshots).) *[A; partial]*
- **Kerievsky 2004.** Refactoring to Patterns: composite, pattern-directed refactorings (Kerievsky, 2004). https://www.informit.com/store/refactoring-to-patterns-9780321213358 (TOC, description); https://www.informit.com/content/images/0321213351/samplechapter/kerievsky_ch02.pdf; .../forward/kerievsky_afterwords.pdf; https://www.industriallogic.com/refactoring-to-patterns/catalog/ and .../conditionalWithStrategy.html (J. Kerievsky, *Refactoring to Patterns*, Addison-Wesley (Fowler Signature Series), 2004 (©2005), 400 pp.; ch. 2 "Refactoring" (publisher sample chapter); Afterword by J. Brant and D. Roberts; online catalogue at industriallogic.com.) *[A; partial]*
- **Kerievsky 2005.** Smells to Refactorings Quick Reference Guide (Industrial Logic / Kerievsky, 2005). https://www.industriallogic.com/img/blog/2005/09/smellstorefactorings.pdf; https://www.industriallogic.com/blog/smells-to-refactorings-cheatsheet (Industrial Logic, "Smells to Refactorings Quick Reference Guide", 2 pp., ©2005; blog post "Smells to Refactorings Cheatsheet", J. Kerievsky, 3 May 2005.) *[A; full]*
- **Kermansaravi et al. 2021.** Investigating design anti-pattern and design pattern mutations and their change- and fault-proneness (Kermansaravi, Rahman, Khomh, Jaafar & Guéhéneuc, 2021). https://arxiv.org/pdf/2104.00058 (arXiv:2104.00058 (manuscript submitted to a journal, 2021).) *[M; partial]*
- **Kerth & Cunningham 1997.** On mining patterns for architectural vision (Kerth & Cunningham, 1997). IEEE Software 14(1):53–59, DOI 10.1109/52.566428; paywalled; mining approaches read through Kohls & Panke 2009 *[—; secondary]*
- **Keutzer & Mattson 2010.** Our Pattern Language (OPL): "A Design Pattern Language for Engineering (Parallel) Software" (Keutzer & Mattson, c. 2009–2010). https://patterns.eecs.berkeley.edu/?page_id=98 (Keutzer, K. (UC Berkeley) & Mattson, T. (Intel), paper text as published on the OPL website (Berkeley Par Lab); the published journal version was not checked. Mattson, Sanders & Massingill 2004, *Patterns for Parallel Programming* (brief target) was not accessible; it appears here only through OPL's description of its "Finding Concurrency" patterns.) *[A; full]*
- **Khatri 2026.** Do context files help coding agents? A two-agent ablation study on real repositories (Khatri, 2026). https://arxiv.org/abs/2607.27250 (arXiv 2607.27250v1 (2026), independent researcher.) *[X; partial]*
- **Khomh et al. 2012.** An exploratory study of the impact of antipatterns on class change- and fault-proneness (Khomh, Di Penta, Guéhéneuc & Antoniol, 2012). author manuscript (URL not logged by the first run) (Empirical Software Engineering 17(3):243–275, 2012; doi:10.1007/s10664-011-9171-y (author manuscript read).) *[M; partial]*
- **Kim et al. 2014.** An Empirical Study of Refactoring Challenges and Benefits at Microsoft (Kim, Zimmermann & Nagappan, 2014). copy held from an earlier session (IEEE TSE 40(7), July 2014, pp. 633–649.) *[M; partial]*
- **Kjellberg et al. 2026.** Strategies for guiding LLMs to use software design patterns: a case of Singleton (Kjellberg, Fotrousi & Staron, 2026). https://arxiv.org/abs/2605.26898 (arXiv 2605.26898v1 (2026), University of Gothenburg / Chalmers.) *[X; partial]*
- **Kohls & Panke 2009.** Is that true…? Thoughts on the epistemology of patterns (Kohls & Panke, 2009). https://www.hillside.net/plop/2009/papers/ACMVersions/kohls.pdf (C. Kohls & S. Panke, Proc. 16th Conference on Pattern Languages of Programs (PLoP '09), Chicago, 2009, ACM.) *[A; partial]*
- **Kohls 2010.** The structure of patterns (Kohls, 2010). https://hillside.net/plop/2010/papers/kohls.pdf (per disc/plop2010-papers-wb listing) (C. Kohls, "The structure of patterns", Proc. 17th Conference on Pattern Languages of Programs (PLoP 2010), Reno/Tahoe, DOI 10.1145/2493288.2493300 (per Crossref); the saved text is the third draft, 18 Sept 2010.) *[A; full]*
- **Kohls 2014.** Doctoral thesis on theories of design patterns (Kohls, 2014). KU Eichstätt repository behind a bot challenge *[—; inaccessible]*
- **Konrad & Cheng 2005.** Real-time specification patterns, an extension of Dwyer et al. (Konrad & Cheng, 2005). ICSE 2005, DOI 10.1145/1062455.1062526; ACM bot wall *[—; inaccessible]*
- **Köppe et al. 2016.** Towards Extending Online Pattern Repositories: Supporting the Design Pattern Lifecycle (Köppe, Inventado, Scupelli & van Heesch, 2016). https://plopcon.org/proceedings/plop/2016/papers/koppe.pdf (reconstructed from the PLoP 2016 proceedings page) (PLoP '16; HILLSIDE 978-1-941652-04-6; 26 pp.) *[M; partial]*
- **Kotzé et al. 2008.** "Don't do this – Pitfalls in using anti-patterns in teaching human–computer interaction principles" (Kotzé, Renaud & van Biljon, 2008). Computers & Education 50(3):979–1008, DOI 10.1016/j.compedu.2006.10.003; no open copy *[—; inaccessible]*
- **Krein et al. 2016.** A multi-site joint replication of a design patterns experiment using moderator variables to generalize across contexts (Krein, Prechelt, Juristo, Nanthaamornphong, Carver, Vegas, Knutson, Seppi & Eggett, 2016). accepted preprint with appendices, 68 pp. (the first run; host inferred: author preprint) (IEEE Transactions on Software Engineering 42(4):302–321, 2016; DOI 10.1109/TSE.2015.2488625. Builds on the RESER 2011 joint replication (e.g. Juristo & Vegas, DOI 10.1109/RESER.2011.8; Prechelt & Liesenberg, DOI 10.1109/RESER.2011.12).) *[X; partial]*
- **Kruschitz & Hitz 2010.** Human-Computer Interaction Design Patterns: Structure, Methods, and Tools (Kruschitz & Hitz, 2010). https://www.thinkmind.org/articles/soft_v3_n12_2010_17.pdf (International Journal on Advances in Software 3(1&2), 225–237, 2010 (IARIA; extended version of "The Anatomy of HCI Design Patterns", PATTERNS 2009).) *[M; full]*
- **Kubernetes project.** Kubernetes deprecation policy and version-skew policy (Kubernetes project). https://kubernetes.io/docs/reference/deprecation-policy/ ; https://kubernetes.io/releases/version-skew-policy/ *[A/R; full]*
- **Lacerda et al. 2020.** Code smells and refactoring: a tertiary systematic review of challenges and observations (Lacerda, Petrillo, Pimenta & Guéhéneuc, 2020). preprint (URL not logged by the first run) (Journal of Systems and Software 167:110610, 2020; doi:10.1016/j.jss.2020.110610 (arXiv:2004.10777 preprint read).) *[M; partial]*
- **Lakos 1996.** Levelization techniques: Large-Scale C++ Software Design (Lakos, 1996) as restated in "Advanced Levelization Techniques" (Lakos, CppCon 2016). https://raw.githubusercontent.com/CppCon/CppCon2016/master/Presentations/Advanced%20Levelization%20Techniques/Advanced%20Levelization%20Techniques%20-%20John%20Lakos%20-%20CppCon%202016.pdf (J. Lakos, *Large-Scale C++ Software Design*, Addison-Wesley, 1996 (not read); J. Lakos, "Large-Scale C++: Advanced Levelization Techniques", CppCon 2016 tutorial slides (975 slides; © 2014 Bloomberg L.P., with permission "to copy, distribute, and display this material").) *[A; partial]*
- **Lane 1990.** Studying Software Architecture through Design Spaces and Rules (Lane, 1990). https://ndownloader.figshare.com/files/12102140 (CMU KiltHub, DOI 10.1184/R1/6610001) (T. G. Lane, CMU-CS-90-175 / CMU/SEI-90-TR-18, Carnegie Mellon University, October 1990 (summary of the author's PhD thesis).) *[X; full]*
- **Larman 1997.** GRASP: General Responsibility Assignment Software Patterns (Larman, *Applying UML and Patterns*, 1997; 3rd ed. 2004). InformIT product page (3rd ed., TOC); publisher sample index (PDF) *[A; partial]*
- **Lea's checklist.** Hillside pattern-writing resources: Lea's checklist and the AG Communication Systems template (Lea; AG Communication Systems; hosted by Hillside Group, c. 1996–2007). hillside.net writing pages (URLs not recorded) (D. Lea, "Checklist" (contributed to hillside.net); "AGS Pattern Template" (AG Communication Systems); hillside.net "Writing Patterns" index page (© 2007).) *[A; full]*
- **Levy et al. 2024.** Same task, more tokens: the impact of input length on the reasoning performance of LLMs (Levy, Jacoby & Goldberg, 2024). https://arxiv.org/abs/2402.14848 (ACL 2024 (long papers); arXiv 2402.14848v2.) *[X; partial]*
- **Leymann & Barzen 2020.** Pattern Atlas (Leymann & Barzen, 2020). https://arxiv.org/pdf/2006.05120 (arXiv:2006.05120; in *Next-Gen Digital Services*, LNCS 12521, Springer, 2021; companion to Weigold et al. 2020) *[A; partial]*
- **Li et al. 2026.** SkillsBench: benchmarking how well agent skills work across diverse tasks (Li, Liu, Chen, You et al., 2026). https://arxiv.org/abs/2602.12670 (arXiv 2602.12670v4 (2026); large multi-institution author list (BenchFlow lead).) *[X; partial]*
- **Linsey et al. 2010.** A Study of Design Fixation, Its Mitigation and Perception in Engineering Design Faculty (Linsey, Tseng, Fu, Cagan, Wood et al., 2010); with Viswanathan & Linsey (2013). https://doi.org/10.1115/1.4001110 ; https://doi.org/10.1115/1.4024123 (abstracts via Crossref API) (Journal of Mechanical Design 132(4):041003 (2010), DOI 10.1115/1.4001110; Viswanathan & Linsey, "Design Fixation and Its Mitigation: A Study on the Role of Expertise", Journal of Mechanical Design 135(5) (2013), DOI 10.1115/1.4024123.) *[X; abstract]*
- **Lippert & Roock 2006.** *Refactoring in Large Software Projects* (Lippert & Roock, 2006). Book; known through Samarthyam et al. 2016 *[—; secondary]*
- **Liu et al. 2026.** How well do agentic skills work in the wild: benchmarking LLM skill usage in realistic settings (Liu, Ji, An, Jaakkola, Zhang & Chang, 2026). https://arxiv.org/abs/2604.04323 (arXiv 2604.04323v1 (preprint, under review), UCSB / MIT.) *[X; partial]*
- **Liu, Jiang et al. 2024.** An empirical study on the potential of LLMs in automated software refactoring (Liu, Jiang, Zhang, Niu, Li & Liu, 2024/2025). https://arxiv.org/pdf/2411.04444 (arXiv 2411.04444v1 (2024), submitted to ACM TOSEM.) *[X; partial]*
- **Liu, Lin et al. 2024.** Lost in the middle: how language models use long contexts (Liu, Lin, Hewitt, Paranjape, Bevilacqua, Petroni & Liang, 2024). https://arxiv.org/abs/2307.03172 (Transactions of the ACL 12:157–173 (2024), doi:10.1162/tacl_a_00638; arXiv 2307.03172v3.) *[X; partial]*
- **Liu, Lo et al. 2025.** Agent design pattern catalogue: a collection of architectural patterns for foundation model based agents (Liu, Lo, Lu, Zhu, Zhao, Xu, Harrer & Whittle, 2024/2025). https://arxiv.org/pdf/2405.10467 (v4; the first run did not log the exact URL) (Journal of Systems and Software 220 (2025) 112278; DOI 10.1016/j.jss.2024.112278. Read as arXiv:2405.10467v4 (6 Nov 2024).) *[A; partial]*
- **Lulla et al. 2026.** On the impact of AGENTS.md files on the efficiency of AI coding agents (Lulla, Mohsenimofidi, Galster, Zhang, Baltes & Treude, 2026). https://arxiv.org/abs/2601.20404 (arXiv 2601.20404v2 (2026).) *[X; partial]*
- **Lumer et al. 2024.** Toolshed (2024) and ScaleMCP (2025): tool knowledge bases with enhanced tool documents (Lumer, Subbiah, Burke, Basavaraju, Huber; Lumer, Gulati et al. / PwC). https://arxiv.org/abs/2408.04682 ; https://arxiv.org/abs/2505.06416 (Toolshed: arXiv 2408.04682 (2024); ScaleMCP: arXiv 2505.06416v1 (2025).) *[A; partial]*
- **MacLean et al. 1991.** Questions, Options and Criteria (QOC) design-space analysis (MacLean et al., 1991). Read only through Buckingham Shum & Hammond 1994 *[—; secondary]*
- **MADR.** MADR: Markdown Architectural (Any) Decision Records — project page and template (adr organisation, 2017–2024). copy held from an earlier session (MADR project documentation (adr.github.io/madr), MADR 4.0.0 (17 Sep 2024); scientific publication "Markdown Architectural Decision Records: Format and Tool Support" (2018) cited on the page but not read.) *[A; full]*
- **Maher & Pu 1997.** Case-based reasoning in design (Maher & Pu, 1997). Not searched: the pass had used its search budget *[—; not read]*
- **Mann & DeWulf 2003.** Updating TRIZ: 1985–2002 Patent Analysis Findings; Updating the TRIZ Contradiction Matrix (Mann & DeWulf, TRIZCON2003, 2003). https://www.osaka-gu.ac.jp/php/nakagawa/TRIZ/eTRIZ/epapers/e2003Papers/eMannDeWulf0303/eMannPatentAnal030316.html ; …/eMannMatrix030316.html (two papers, TRIZCON2003 (Altshuller Institute), Philadelphia, 16–18 March 2003; reposted with the authors' permission on T. Nakagawa's TRIZ Home Page (Osaka Gakuin University). Book: Mann, Dewulf, Zlotin & Zusman, *Matrix 2003* (CREAX Press) — not read.) *[R; partial]*
- **Manolescu et al. 2007.** "The Growing Divide in the Patterns World" (Manolescu, Kozaczynski, Miller & Hogg, 2007). IEEE Software 24(4):61–67, DOI 10.1109/MS.2007.120; paywalled, author pages 404 *[—; inaccessible]*
- **Mäntylä 2003.** Bad Smells in Software – a Taxonomy and an Empirical Study (Mäntylä, MSc thesis, 2003). author copy (URL not logged by the first run) (M. Mäntylä, Master's thesis, Helsinki University of Technology, Software Business and Engineering Institute, 2003 (supervisor C. Lassenius).) *[M; partial]*
- **Mäntylä 2005.** "An experiment on subjective evolvability evaluation of object-oriented software: explaining factors and interrater agreement" (Mäntylä, 2005). Proc. ISESE 2005, DOI 10.1109/ISESE.2005.1541837; read with the synthesis in Mäntylä's 2009 dissertation (*Software Evolvability*, TKK Dissertations 160), which also summarises Mäntylä & Lassenius 2006 (EMSE 11(3):395–431). Author copies *[M; partial]*
- **Márquez et al. 2023.** Architectural tactics in software architecture: a systematic mapping study (Márquez, Astudillo & Kazman, 2023). https://www.sciencedirect.com/science/article/pii/S0164121222002345 (bot wall); OpenAlex's "open copy" at eprints.ncl.ac.uk was a different document (Journal of Systems and Software 197 (2023) 111558; DOI 10.1016/j.jss.2022.111558 (study protocol: Zenodo 10.5281/zenodo.7195055).) *[M; inaccessible]*
- **Martin 2000.** Design Principles and Design Patterns (Martin, 2000). copy held from an earlier session (Martin, R. C., objectmentor.com article (book-chapter draft), 2000.) *[A; partial]*
- **Mason & Singh 2011.** Assessing Expertise in Introductory Physics Using Categorization Task (Mason & Singh, 2011). https://arxiv.org/pdf/1602.08781 (Physical Review Special Topics – Physics Education Research 7(2):020110 (2011), DOI 10.1103/PhysRevSTPER.7.020110; arXiv 1602.08781.) *[M; partial]*
- **Mattson et al. 2004.** *Patterns for Parallel Programming* / PLPP (Mattson, Sanders & Massingill, 2004; UF site 2004–2005). https://www.cise.ufl.edu/research/ParallelPatterns/ ; …/overview.htm *[A; full]*
- **McCool et al. 2012.** *Structured Parallel Programming: Patterns for Efficient Computation* (McCool, Robison & Reinders, 2012). http://parallelbook.com/ (now a redirect to a retail page); https://web.archive.org/web/2016/http://parallelbook.com/ *[A; secondary]*
- **McGregor et al. 2007.** Using ArchE in the Classroom: One Experience (McGregor, Bachmann, Bass, Bianco & Klein, 2007). https://ndownloader.figshare.com/files/12072665 (CMU KiltHub item 6585680; also DTIC ADA472934) (CMU/SEI-2007-TN-001, Software Engineering Institute, September 2007.) *[R; full]*
- **Mendling et al. 2010.** "Seven Process Modeling Guidelines (7PMG)" (Mendling, Reijers & van der Aalst, 2010). *Information and Software Technology* 52(2):127–136, DOI 10.1016/j.infsof.2009.08.004; the 2008 author manuscript, held from an earlier session *[A; full]*
- **Mens & Tourwé 2004.** A Survey of Software Refactoring (Mens & Tourwé, 2004), incl. Roberts' postconditions and refactoring dependencies (SECONDARY for Roberts 1999). https://orbi.umons.ac.be/bitstream/20.500.12907/20050/1/TSE2004-surveyrefactoring.pdf (institutional repository) (IEEE TSE 30(2), Feb 2004, pp. 126–139, DOI 10.1109/TSE.2004.1265817 (Crossref-verified).) *[A; partial]*
- **Meszaros & Doble 1998.** A Pattern Language for Pattern Writing (Meszaros & Doble, 1998). https://hillside.net/index.php/a-pattern-language-for-pattern-writing (G. Meszaros & J. Doble, in R. Martin, D. Riehle & F. Buschmann (eds.), *Pattern Languages of Program Design 3*, Addison-Wesley 1998, pp. 529–574 (page range as commonly cited; not verified here) (PLoP-95/96 origin). Web text hosted by the Hillside Group.) *[A; full]*
- **Microsoft Azure Architecture Center.** Azure Architecture Center, "Cloud design patterns" catalogue, Circuit Breaker entry, and Well-Architected reliability view (Microsoft, current pages). https://learn.microsoft.com/en-us/azure/architecture/patterns/ ; https://learn.microsoft.com/en-us/azure/architecture/patterns/circuit-breaker ; https://learn.microsoft.com/en-us/azure/well-architected/reliability/design-patterns (Microsoft Learn, Azure Architecture Center, "Cloud design patterns" (page last updated 2026-06-03); "Circuit Breaker pattern"; Azure Well-Architected Framework, "Architecture design patterns that support reliability" (last updated 2026-04-30).) *[A; full]*
- **MITRE ATT&CK 2026.** MITRE ATT&CK: Design and Philosophy (Strom et al., March 2020), Version History page, STIX data usage notes, and the Contribute page (2026). https://attack.mitre.org/docs/ATTACK_Design_and_Philosophy_March_2020.pdf (reconstructed) ; https://attack.mitre.org/re ; https://github.com/mitre-attack/attack-stix-data/blob/master/USAGE.md (reconstructed) ; https://attack.mitre.org/re (MITRE product MP180360R1, ©2020, "maintained as a living document"; attack.mitre.org/re; mitre-attack/attack-stix-data USAGE.md.) *[A; partial]*
- **MITRE CAPEC schema.** CAPEC Schema Documentation, Schema Version 3.5 (MITRE CAPEC Team, 2023). https://capec.mitre.org/documents/schema/index.html (MITRE, "CAPEC Schema Documentation – Schema Version 3.5", 2023-01-24 (draft document).) *[A; full]*
- **MITRE CWE 2024.** CVE → CWE Mapping "Root Cause Mapping" Guidance (MITRE CWE Team, 2024). https://cwe.mitre.org/documents/cwe_usage/guidance.html (MITRE, "CVE → CWE Mapping 'Root Cause Mapping' Guidance", document version 1.1, released 22 March 2024.) *[A; full]*
- **MITRE CWE glossary.** CWE Glossary (MITRE CWE Team, 2024). https://cwe.mitre.org/documents/glossary/index.html (MITRE, "CWE Glossary", cwe.mitre.org, page last updated 7 July 2024.) *[A; full]*
- **MITRE CWE schema.** CWE Schema Documentation, Schema Version 7.3 (MITRE CWE Team, 2026). https://cwe.mitre.org/documents/schema/index.html (MITRE, "Schema Documentation – Schema Version 7.3", document version 7.3, 2026-04-30 (draft document for CWE maintainers).) *[A; full]*
- **MITRE CWE Top 25 Team 2024.** 2024 CWE Top 25 Methodology (MITRE CWE Top 25 Team, 2024). https://cwe.mitre.org/top25/archive/2024/2024_methodology.html (MITRE, "2024 CWE Top 25 Most Dangerous Software Weaknesses — Methodology" (Summers, Mullaly, Christey Coley), page last updated 8 Jan 2026.) *[M; full]*
- **Mo et al. 2015.** Hotspot patterns: the formal definition and automatic detection of architecture smells (Mo, Cai, Kazman & Xiao, 2015). held (12th Working IEEE/IFIP Conference on Software Architecture (WICSA 2015). Extended as Mo et al., "Architecture anti-patterns: automatically detectable violations of design principles", IEEE TSE 2019 (doi:10.1109/tse.2019.2910856; not read).) *[M; partial]*
- **Mo et al. 2019.** "Architecture anti-patterns: automatically detectable violations of design principles" (Mo, Cai, Kazman, Xiao & Feng, 2019). IEEE TSE; no open copy found *[—; not read]*
- **Modarressi et al. 2025.** NoLiMa: long-context evaluation beyond literal matching (Modarressi, Deilamsalehy, Dernoncourt, Bui, Rossi, Yoon & Schütze, 2025). https://arxiv.org/abs/2502.05167 (ICML 2025 (PMLR 267); arXiv 2502.05167v3.) *[X; partial]*
- **Moha et al. 2010.** DECOR: a method for the specification and detection of code and design smells (Moha, Guéhéneuc, Duchien & Le Meur, 2010). accepted manuscript (URL not logged by the first run) (IEEE Transactions on Software Engineering 36(1):20–36, 2010; doi:10.1109/TSE.2009.50 (accepted manuscript read).) *[M; partial]*
- **Morgan 1990.** Refinement-calculus laws (*Programming from Specifications*, Morgan, 2nd ed. 1994; web edition). https://www.cs.ox.ac.uk/publications/books/PfS/ ; appendix C "Summary of laws" (PDF, URL not recorded) *[T; full]*
- **Moseley & Marks 2006.** "Out of the Tar Pit" state and control categories (Moseley & Marks, 2006). https://curtclifton.net/papers/MoseleyMarks06a.pdf *[A; partial]*
- **Murphy-Hill & Black 2008.** Preconditions as the user meets them: Breaking the Barriers (2008) and Programmer-Friendly Refactoring Errors (Murphy-Hill & Black, 2008, 2012). http://web.archive.org/web/20170808042219id_/https://people.engr.ncsu.edu/ermurph3/papers/icse08.pdf; http://web.archive.org/web/20170921225618id_/https://people.engr.ncsu.edu/ermurph3/papers/tse11.pdf (E. Murphy-Hill and A. P. Black, "Breaking the barriers to successful refactoring: observations and tools for Extract Method", Proc. ICSE 2008, pp. 421–430, DOI 10.1145/1368088.1368146 (Crossref-verified); E. Murphy-Hill and A. P. Black, "Programmer-Friendly Refactoring Errors", IEEE TSE 38(6): 1417–1431, Nov 2012, DOI 10.1109/TSE.2011.110 (Crossref-verified; text read is the author preprint).) *[X; partial]*
- **Murphy-Hill & Black 2012.** Preconditions as the user meets them: Breaking the Barriers (2008) and Programmer-Friendly Refactoring Errors (Murphy-Hill & Black, 2008, 2012). http://web.archive.org/web/20170808042219id_/https://people.engr.ncsu.edu/ermurph3/papers/icse08.pdf; http://web.archive.org/web/20170921225618id_/https://people.engr.ncsu.edu/ermurph3/papers/tse11.pdf (E. Murphy-Hill and A. P. Black, "Breaking the barriers to successful refactoring: observations and tools for Extract Method", Proc. ICSE 2008, pp. 421–430, DOI 10.1145/1368088.1368146 (Crossref-verified); E. Murphy-Hill and A. P. Black, "Programmer-Friendly Refactoring Errors", IEEE TSE 38(6): 1417–1431, Nov 2012, DOI 10.1109/TSE.2011.110 (Crossref-verified; text read is the author preprint).) *[X; partial]*
- **Murphy-Hill et al. 2009.** How We Refactor, and How We Know It (Murphy-Hill, Parnin & Black, 2009; extended TSE 2012). http://web.archive.org/web/20130626023049id_/http://people.engr.ncsu.edu:80/ermurph3/papers/icse09.pdf (author copy; the original host no longer answers) (Proc. ICSE 2009, pp. 287–297, DOI 10.1109/ICSE.2009.5070529; extended version IEEE TSE 38(1): 5–18, 2012, DOI 10.1109/TSE.2011.41 (both Crossref-verified; extended version not read).) *[M; partial]*
- **Neighbors 1989.** Draco: A Method for Engineering Reusable Software Systems (Neighbors, 1987/1989). http://www.bayfronttechnologies.com/awchap87.pdf (Chapter 12 of Biggerstaff & Perlis (eds.), Software Reusability, Vol. 1: Concepts and Models, ACM Press / Addison-Wesley, 1989, pp. 295–319 (manuscript dated May 1, 1987). Companion to Neighbors 1984, "The Draco approach to constructing software from reusable components", IEEE TSE SE-10(5).) *[R; full]*
- **Neri et al. 2020.** Design principles, architectural smells and refactorings for microservices: a multivocal review (Neri, Soldani, Zimmermann & Brogi, 2019/2020). preprint (URL not logged by the first run) (SICS Software-Intensive Cyber-Physical Systems 35(1–2):3–15 (online 2019); doi:10.1007/s00450-019-00407-8; published author order per Crossref: Neri, Soldani, Zimmermann, Brogi. Preprint arXiv:1906.01553v2 read (its running head lists Brogi, Neri, Soldani, Zimmermann).) *[M; partial]*
- **Newman 2015.** *Monolith to Microservices* decomposition patterns and samnewman.io patterns (Newman, 2015–2019). https://samnewman.io/books/monolith-to-microservices/ ; https://samnewman.io/patterns/ (3 pages) *[A/R; full]*
- **Ng et al. 2006.** Work experience versus refactoring to design patterns: a controlled experiment (Ng, Cheung, Chan & Yu, 2006). https://researchportal.hkust.edu.hk/en/publications/work-experience-versus-refactoring-to-design-patterns-a-controlle (abstract page) (Proc. 14th ACM SIGSOFT Int. Symposium on Foundations of Software Engineering (FSE 2006), pp. 12–22; DOI 10.1145/1181775.1181778. Follow-ups: Ng et al., "Do maintainers utilize deployed design patterns effectively?", ICSE 2007, pp. 168–177, DOI 10.1109/ICSE.2007.33; Ng, Yu, Cheung & Chan, "Human and program factors affecting the maintenance of programs with deployed design patterns", IST 54(1):99–118, 2012, DOI 10.1016/j.infsof.2011.08.002 (neither read).) *[X; abstract]*
- **Nielsen 1994.** 10 Usability Heuristics for User Interface Design (Nielsen; NN/g article, 1994, updated 2020, reviewed 2024); for Nielsen 1994, "Enhancing the explanatory power of usability heuristics" (CHI '94). https://www.nngroup.com/articles/ten-usability-heuristics/ (nngroup.com article dated "April 24, 1994 · Last reviewed Jan. 30, 2024"; Nielsen 1994a = Proc. CHI '94, 152–158, DOI 10.1145/191666.191729.) *[M; partial]*
- **Noble 1998.** Classifying Relationships Between Object-Oriented Design Patterns (Noble, 1998). https://homepages.ecs.vuw.ac.nz/~kjx/papers/classify.pdf (J. Noble, Proc. Australian Software Engineering Conference (ASWEC '98), IEEE, 1998, pp. 98–107, DOI 10.1109/ASWEC.1998.730917 (per Crossref).) *[A; partial]*
- **Norvig 1996.** Design patterns in dynamic programming [Object World talk; often cited as "Design patterns in dynamic languages"] (Norvig, 1996). the first run; host inferred: norvig.com (design-patterns slides PDF, re-rendered 2013) (Presentation at Object World, 5 May 1996 (Harlequin Inc.); slides, 76 pp.) *[A; full]*
- **Nygard 2007.** Stability patterns and antipatterns (*Release It!*, Nygard, 2007; 2nd ed. 2018). https://pragprog.com/titles/mnee2/release-it-second-edition ; publisher extract of ch. 4 (PDF) *[R/A; partial]*
- **Oliveira et al. 2019.** Revisiting the Refactoring Mechanics (Oliveira, Gheyi, Mongiovi, Soares, Ribeiro & Garcia, 2019). https://www.microsoft.com/en-us/research/publication/revisiting-the-refactoring-mechanics/ (abstract); full text at ScienceDirect (paywalled) (Information and Software Technology 110: 136–138, 2019, DOI 10.1016/j.infsof.2019.03.002 (Crossref-verified; the 3-page length suggests a short or journal-first version).) *[M; abstract]*
- **Opdyke 1992.** Refactoring object-oriented frameworks (Opdyke, 1992). copy held from an earlier session (PhD thesis, University of Illinois at Urbana-Champaign, 1992 (advisor R. E. Johnson).) *[A; partial]*
- **OpenAI, Build skills.** Build skills (OpenAI, ChatGPT/Codex documentation, undated; fetched 2026-09-22). https://learn.chatgpt.com/docs/build-skills (OpenAI documentation page "Build skills" (learn.chatgpt.com).) *[A; full]*
- **Ousterhout 2021.** *A Philosophy of Software Design*, 2nd ed. (Ousterhout, 2021; 1st ed. 2018). Yaknyam Press. Read as the author's free extract for owners of the first edition (ch. 6, the comparisons with *Clean Code*, and ch. 21), linked from his Stanford page *[A; partial]*
- **OWASP 2021.** OWASP Top 10:2021 and Top 10:2025 — Introductions and Methodology (OWASP Top 10 team, 2021, 2025). https://owasp.org/Top10/2021/A00_2021_Introduction/ ; https://owasp.org/Top10/2025/0x00_2025-Introduction/ (owasp.org/Top10/2021 introduction; owasp.org/Top10/2025 introduction ("the 8th installment").) *[M; partial]*
- **Paiva et al. 2017.** On the agreement of code-smell detection tools (Paiva et al., 2017). JSERD; Springer bot-challenge page *[—; inaccessible]*
- **Palma et al. 2012.** Recommendation System for Design Patterns in Software Development: An DPR Overview (Palma, Farzin, Guéhéneuc & Moha, 2012). http://www.ptidej.net/publications/documents/RSSE12.doc.pdf (authors' group site) (3rd International Workshop on Recommendation Systems for Software Engineering (RSSE 2012), Zurich; DOI 10.1109/RSSE.2012.6233399.) *[X; full]*
- **Palomba et al. 2018.** "On the diffuseness and the impact on maintainability of code smells: a large scale empirical investigation" (Palomba, Bavota, Di Penta, Fasano, Oliveto & De Lucia, 2018). *Empirical Software Engineering* 23(3):1188–1221, DOI 10.1007/s10664-017-9535-z; open-access author version from the TU Delft repository *[M; partial]*
- **Pan & Stolterman 2013.** Interviews on why pattern languages are not more widely used (Pan & Stolterman, 2013). CHI Extended Abstracts, DOI 10.1145/2468356.2468716; ACM bot wall *[—; inaccessible]*
- **Pan et al. 2025.** Do Code LLMs Understand Design Patterns? (Pan, Song, Wang, Cao, Li, Li & Liu, 2025). https://arxiv.org/pdf/2501.04835v1 (arXiv:2501.04835v1 (8 January 2025).) *[X; full]*
- **Paramanayakam et al. 2024.** Less is more: optimizing function calling for LLM execution on edge devices (Paramanayakam, Karatzas, Anagnostopoulos & Stamoulis, 2024). https://arxiv.org/abs/2411.15399 (DATE 2025; arXiv 2411.15399v1.) *[X; partial]*
- **Parnas 1972.** Information-hiding decomposition criterion (Parnas, 1972). https://www.win.tue.nl/~wstomv/edu/2ip30/references/criteria_for_modularization.pdf *[A; full]*
- **Partsch & Steinbrüggen 1983.** "Program transformation systems" (Partsch & Steinbrüggen, 1983). ACM Computing Surveys 15(3):199–236; ACM bot wall *[—; inaccessible]*
- **PatternForge wiki.** Building a Pattern Repository: Benefitting from the Open, Lightweight, and Participative Nature of Wikis (Weiss & Birukou, 2007); with the PatternForge wiki pages (2007–2012). http://www.sce.carleton.ca/faculty/weiss/papers/2007/weiss-wikis4se-2007.pdf ; http://web.archive.org/web/20110928135128id_/http://www.patternforge.net:80/wiki/index.php?title=Beyond_Pattern_Repositories ; http://web.archive.org/web/20110928233105id_/http://www.patternforge.net:80/wiki/index.php?title=Main_Page&oldid=718 ; http://web.archive.org/web/20120703031858id_/http://www.patternforge.net:80/wiki/index.php?title=Main_Page (Wikis for Software Engineering Workshop (Wikis4SE 2007), at WikiSym 2007, Montréal, 21 Oct 2007 (2 pp.). Companion material: PatternForge wiki page "Beyond Pattern Repositories" (last modified 31 July 2007) and main page revisions archived 28 Sept 2011 and 3 July 2012 by the Internet Archive.) *[A; full]*
- **Pavlič et al. 2014.** A Question-Based Design Pattern Advisement Approach (Pavlič, Podgorelec & Heričko, 2014). https://doi.org/10.2298/CSIS130824025P (PDF at doiserbia.nb.rs) (Computer Science and Information Systems 11(2):645–664; DOI 10.2298/CSIS130824025P.) *[X; full]*
- **Petter et al. 2010.** A design science based evaluation framework for patterns (Petter, Khazanchi & Murphy, 2010). https://doi.org/10.1145/1851175.1851177. Full text INACCESSIBLE: the UNO DigitalCommons PDF and the ACM DL PDF were behind bot walls (2026-09-23; not circumvented). (The DATA BASE for Advances in Information Systems 41(3), 9–26, 2010; DOI 10.1145/1851175.1851177.) *[A; abstract]*
- **Politowski et al. 2020.** A large scale empirical study of the impact of Spaghetti Code and Blob anti-patterns on program comprehension (Politowski, Khomh, Romano, Scanniello, Petrillo, Guéhéneuc & Maiga, 2020). preprint (URL not logged by the first run) (Information and Software Technology 122:106278, 2020; doi:10.1016/j.infsof.2020.106278; preprint arXiv:2009.02438 (read). Replication package on Zenodo.) *[X; partial]*
- **Pomian et al. 2024.** Together we go further: LLMs and IDE static analysis for extract method refactoring — EM-Assist (Pomian, Bellur, Dilhara, Kurbatova, Bogomolov, Bryksin & Dig, 2024). https://arxiv.org/abs/2401.15298 (arXiv 2401.15298v2 (2024); JetBrains Research / CU Boulder.) *[X; partial]*
- **Ponde et al. 2023.** Knowledge Discovery for Design Pattern Selection (Ponde, Bharambe, Khobragade & Suryawanshi, 2023). https://www.atlantis-press.com/article/125986322.pdf (ICAMIDA 2022, Atlantis Highlights in Computer Sciences / ACSR 105, pp. 47–60, 2023; DOI 10.2991/978-94-6463-136-4_7 (open access).) *[M; partial]*
- **Porter et al. 2005.** "Sequences as a basis for pattern language composition" (Porter, Coplien & Winn, 2005). Science of Computer Programming 56:231–249; bot walls and unreachable repositories *[—; inaccessible]*
- **Posnett et al. 2010.** Pattern roles, size and change-proneness (Posnett, Bird & Devanbu, 2010). Empirical Software Engineering 16(3):396–423; Springer challenge page *[—; inaccessible]*
- **Prechelt et al. 2001.** A controlled experiment in maintenance comparing design patterns to simpler solutions (Prechelt, Unger, Tichy, Brössler & Votta, 2001). author preprint dated 2 December 2000 (the first run; host inferred: Prechelt's publication list at wwwipd.ira.uka.de/~prechelt/Biblio/) (IEEE Transactions on Software Engineering 27(12):1134–1144, 2001; DOI 10.1109/32.988711.) *[X; full]*
- **Prechelt et al. 2002.** Two controlled experiments assessing the usefulness of design pattern documentation in program maintenance (Prechelt, Unger-Lamprecht, Philippsen & Tichy, 2002). accepted manuscript dated 28 July 2001 (the first run; host inferred: Prechelt's publication list) (IEEE Transactions on Software Engineering 28(6):595–606, 2002; DOI 10.1109/TSE.2002.1010061.) *[X; partial]*
- **Qu et al. 2025.** From exploration to mastery: enabling LLMs to master tools via self-driven interactions — DRAFT (Qu, Dai, Wei, Cai, Wang, Yin, Xu & Wen, 2025). https://arxiv.org/abs/2410.08197 (ICLR 2025; arXiv 2410.08197v2.) *[X; partial]*
- **Razavian et al. 2016.** In Two Minds: How Reflections Influence Software Design Thinking (Razavian, Tang, Capilla & Lago, 2016). https://pure.tue.nl/ws/files/22224469/10.1002_smr.1776.pdf (typeset version, TU/e repository) (Journal of Software: Evolution and Process 28(6):394–426; DOI 10.1002/smr.1776.) *[M; partial]*
- **Rea 2001.** TRIZ 40 inventive principles and their software analogies (Altshuller; Rea, TRIZ Journal 2001). https://novalis.org/triz-talk/softwarearticle.html (copy of Rea, Part 1) *[A; partial]*
- **Rechtin & Maier 1997.** Systems-architecting heuristics (*The Art of Systems Architecting*, Rechtin & Maier, 1997; later editions). http://web.mit.edu/esd.83/www/notebook/Architecting.pdf (MIT ESD.83 book review, 2000) *[A/R; secondary]*
- **Refactoring.Guru.** Refactoring.Guru: an open smells-and-refactorings catalogue site (Refactoring.Guru, 2014–2026). https://refactoring.guru/refactoring/catalog ; https://refactoring.guru/smells/divergent-change ; https://refactoring.guru/smells/long-parameter-list ; https://refactoring.guru/extract-class (Refactoring.Guru, "Catalog of Refactoring", smell pages and refactoring pages (site © 2014–2026; individual author not named on the pages saved).) *[A; full]*
- **Reiners et al. 2012.** An Approach to Evolutionary Design Pattern Engineering (Reiners, Halvorsrud, Wegner Eide & Pohl, 2012). https://plopcon.org/proceedings/plop/2012/papers/19-reiners.pdf (reconstructed from the PLoP 2012 proceedings page) (PLoP '12, Tucson; ACM 978-1-4503-2786-2. EU project BRIDGE (emergency response).) *[M; full]*
- **Riaz et al. 2015.** How have we evaluated software pattern application? A systematic mapping study of research design practices (Riaz, Breaux & Williams, 2015). published PDF (the first run; host not recorded) (Information and Software Technology 65:14–38, 2015; DOI 10.1016/j.infsof.2015.04.002.) *[M; partial]*
- **Rich & Waters 1987.** The Programmer's Apprentice Project: A Research Overview (Rich & Waters, 1987). https://dspace.mit.edu/server/api/core/bitstreams/81426174-f279-4faf-a2f7-bb7ddad8dbc2/content (MIT DSpace hdl 1721.1/6054, AIM-1004.pdf) (MIT AI Laboratory, A.I. Memo No. 1004, November 1987 (submitted to the joint IEEE Software/IEEE Expert special issue; a version appeared as "The Programmer's Apprentice: a research overview", IEEE Computer 21(11):10–25, 1988).) *[R; full]*
- **Richardson 2014.** microservices.io: "A pattern language for microservices" and its pattern form (Richardson, 2014–2024). http://microservices.io/patterns/ ; "The pattern format: an antidote to hype" (8 August 2024); "About PLoP" (13 June 2024); the 2024 post on the language's evolution; and the Saga pattern page, held from an earlier session *[A; full]*
- **Richardson 2021.** Dark energy and dark matter forces for service decomposition (Richardson, microservices.io, 2021–2023). https://microservices.io/post/architecture/2023/03/26/dark-energy-dark-matter-force-descriptions.html *[A; full]*
- **Riehle 2011.** Lessons learned from using design patterns in industry projects (Riehle, 2011). https://dirkriehle.com/wp-content/uploads/2010/12/Riehle-Using-Design-Patterns-v6-Final.pdf (author's final version) (Transactions on Pattern Languages of Programming II, LNCS 6510, Springer, 2011, pp. 1–15; DOI 10.1007/978-3-642-19432-0_1.) *[R; full]*
- **Riel 1996.** *Object-Oriented Design Heuristics* (Riel, 1996). https://www.informit.com/store/object-oriented-design-heuristics-9780201633856 *[A; partial]*
- **Rising 2000.** The Pattern Almanac 2000 (Rising, 2000): preface and publisher description. https://www.informit.com/store/pattern-almanac-2000-9780201615678 (publisher page with the book's Preface as "Sample Content") (L. Rising, *The Pattern Almanac 2000*, Addison-Wesley, 2000 (ISBN 0-201-61567-3). Henninger & Corrêa describe it as "a catalog of over 1000 individual patterns".) *[A; partial]*
- **Roberts 1999.** "Practical Analysis for Refactoring" (Roberts, 1999). PhD thesis, University of Illinois; download restricted to institutional login; read through Mens & Tourwé 2004 *[—; secondary]*
- **Robinson 2006.** Consumer-Driven Contracts: a service evolution pattern (Robinson, 2006). https://martinfowler.com/articles/consumerDrivenContracts.html *[A/R; full]*
- **Ross 1984.** Remindings in learning a cognitive skill (Ross, 1984). Reported by Gentner et al. 2003 *[—; secondary]*
- **Rushby 1981.** Separation kernel and proof of separability (Rushby, SOSP 1981). https://www.csl.sri.com/users/rushby/papers/sosp81.pdf *[A/T; partial]*
- **Russell et al. 2006.** Workflow Control-Flow Patterns: A Revised View (Russell, ter Hofstede, van der Aalst & Mulyar, 2006). http://www.workflowpatterns.com/documentation/documents/BPM-06-22.pdf (reconstructed) (Workflow Patterns Initiative technical report, 2006 (commonly cited as BPM Center Report BPM-06-22; the number is not printed in the saved text; PDF generated January 2007), 134 pp.) *[M; partial]*
- **Salingaros 2000.** The Structure of Pattern Languages (Salingaros, 2000). author-posted HTML "posted by permission" (URL not recorded) (N. A. Salingaros, *arq: Architectural Research Quarterly* 4(2), 2000, pp. 149–161 per the author-posted text (Crossref: 149–162, DOI 10.1017/S1359135500002591) (Cambridge University Press); reprinted as ch. 8 of *Principles of Urban Structure* (Techne Press, 2005).) *[A; full]*
- **Samarthyam et al. 2013.** Towards a principle-based classification of structural design smells (Ganesh [Samarthyam], Sharma & Suryanarayana, 2013). http://www.jot.fm/issues/issue_2013_06/article1.pdf (Journal of Object Technology 12(2), 2013, article 1, pp. 1:1–29; doi:10.5381/jot.2013.12.2.a1. The authors say the detailed catalogue was being published as a book, i.e. Suryanarayana, Samarthyam & Sharma, Refactoring for Software Design Smells, Morgan Kaufmann 2014, which was not read.) *[M; partial]*
- **Sane 1995.** The Elements of Pattern Style (Sane, 1995). author's draft PDF (URL not recorded) (A. Sane, "The Elements of Pattern Style", draft, University of Illinois at Urbana-Champaign, 28 Dec 1995 (notes from PLoP'95 writers' workshop Group One); listed on hillside.net's "Writing Patterns" page (PL25).) *[A; full]*
- **Santilli et al. 2026.** SAKE: Software Architectural Knowledge Evaluation Benchmark for Large Language Models (Santilli, Daghero & Tourchi Moghaddam, 2026). https://arxiv.org/pdf/2606.29520 (the first run did not log the exact URL) (arXiv:2606.29520v1 [cs.SE], 28 June 2026.) *[X; partial]*
- **Saponas et al. 2006.** "The impact of pre-patterns on the design of digital home applications" (Saponas, Prabaker, Abowd & Landay, 2006). DIS 2006, DOI 10.1145/1142405.1142436; author URL 404 *[—; inaccessible]*
- **Scanniello et al. 2015.** Documenting design-pattern instances: a family of experiments on source-code comprehensibility (Scanniello, Gravino, Risi, Tortora & Dodero, 2015). https://bia.unibz.it/view/delivery/39UBZ_INST/12291598170001241/13291628280001241 (accepted manuscript, 41 pp., found via the Semantic Scholar API) (ACM Transactions on Software Engineering and Methodology 24(3), Article 14, 35 pp., 2015; DOI 10.1145/2699696. Pilot: Gravino, Risi, Scanniello & Tortora, WCRE 2011, pp. 67–76, DOI 10.1109/WCRE.2011.18 (not read).) *[X; partial]*
- **Schoenfeld 1992.** Learning to Think Mathematically: Problem Solving, Metacognition, and Sense-Making in Mathematics (Schoenfeld, 1992). https://jwilson.coe.uga.edu/emat7050/schoenfeld_maththinking.pdf (course copy at the University of Georgia; an earlier attempt at the Berkeley copy returned 404) (In D. Grouws (Ed.), Handbook for Research on Mathematics Teaching and Learning, pp. 334–370, Macmillan, 1992. Read as the author's 102-page manuscript (page numbers below are the manuscript's).) *[M; partial]*
- **Schwartz & Bransford 1998.** A Time for Telling (Schwartz & Bransford, 1998). https://aaalab.stanford.edu/assets/papers/earlier/A_time_for_telling.pdf (first author's lab site; JSTOR scan) (Cognition and Instruction 16(4):475–522; DOI 10.1207/s1532690xci1604_4.) *[X; partial]*
- **Seidel 2017.** "Empirical Evaluation Methods for Pattern Languages" (Seidel, 2017). EuroPLoP 2017, DOI 10.1145/3147704.3147719; bot walls *[—; inaccessible]*
- **Shapiro et al. 2011.** Conflict-free replicated data types (Shapiro, Preguiça, Baquero & Zawirski, Inria RR-7506, 2011; overview Preguiça, Baquero & Shapiro 2018). https://arxiv.org/pdf/1805.06358v1 (encyclopedia overview) *[T/R; secondary]*
- **Sharma & Spinellis 2018.** A survey on software smells (Sharma & Spinellis, 2018). https://www.dmst.aueb.gr/dds/pubs/jrnl/2018-JSS-smells-survey/html/SS18.pdf (Journal of Systems and Software 138:158–173, April 2018; doi:10.1016/j.jss.2017.12.034 (author preprint, CC-BY-NC-ND).) *[M; partial]*
- **Silva et al. 2016.** Why We Refactor? Confessions of GitHub Contributors (Silva, Tsantalis & Valente, 2016). https://arxiv.org/pdf/1607.02459 (inferred) (Proc. ESEC/FSE 2016, pp. 858–870, DOI 10.1145/2950290.2950305; arXiv:1607.02459.) *[M; partial]*
- **Silva et al. 2024.** Detecting code smells using ChatGPT: initial insights (Silva, Silva, Montandon, Andrade & Valente, 2024). https://homepages.dcc.ufmg.br/~mtov/pub/2024-esem-code-smells-llm.pdf (author copy; fetched via its Internet Archive snapshot https://web.archive.org/web/2025id_/… because the host timed out; the ACM PDF is behind a bot wall) (ESEM 2024 (Emerging Results), pp. 400–406, doi:10.1145/3674805.3690742.) *[X; partial]*
- **Sjøberg et al. 2013.** Quantifying the effect of code smells on maintenance effort (Sjøberg, Yamashita, Anda, Mockus & Dybå, 2013). author/accepted copy (URL not logged by the first run) (IEEE Transactions on Software Engineering 39(8):1144–1156, 2013; doi:10.1109/TSE.2012.89 (accepted manuscript read; metadata checked on Crossref).) *[X; partial]*
- **Skiena.** The Stony Brook Algorithm Repository / "Hitchhiker's Guide to Algorithms" catalogue of The Algorithm Design Manual (Skiena, 1997–2020; site current). https://www.algorist.com/algorist.html ; https://www.algorist.com/problems/Shortest_Path.html ; https://www.algorist.com/problems/Graph_Partition.html ; https://www.algorist.com/ (S. S. Skiena, The Algorithm Design Manual, 3rd ed., Springer 2020, Part II (catalogue of algorithmic problems); companion web repository.) *[A; partial]*
- **Smith 1990.** KIDS: A Semi-Automatic Program Development System (Smith, 1990). https://www.kestrel.edu/people/smith/pub/TSE-90.pdf (IEEE Transactions on Software Engineering 16(9), 1024–1043, Sept. 1990 (special issue on formal methods); DOI 10.1109/32.58788. Author's preprint dated 4 Feb 1994.) *[R; full]*
- **Smyth & Keane 1998.** Adaptation-guided retrieval (Smyth & Keane, 1998). No open copy found *[—; inaccessible]*
- **Software Patterns Criteria 1998.** Software Patterns Criteria: Proposed Definitions for Evaluating Software Pattern Quality (anonymous, v10.2, 1998). http://antipatterns.com/1999/whatisapattern/ ("The Software Patterns Criteria — Proposed Definitions for Evaluating Software Pattern Quality", Version 10.2, 2 June 1998; hosted in the 1999 archive of antipatterns.com (the AntiPatterns authors' site); no author named on the page; "the result of a single draft review process on the software patterns community email lists".) *[A; full]*
- **Song & Wei 2026.** More skills, worse agents? Skill shadowing degrades performance when expanding skill libraries (Song & Wei, 2026). https://arxiv.org/abs/2605.24050 (arXiv 2605.24050v2 (2026), Databricks.) *[X; partial]*
- **Speicher 2020.** Did JHotDraw respect the Law of Good Style? A deep dive into the nature of false positives of bad code smells (Speicher, 2020). open journal PDF (URL not logged by the first run) (The Art, Science, and Engineering of Programming 4(3), article 14, 81 pp., 2020; doi:10.22152/programming-journal.org/2020/4/14 (CC BY 4.0).) *[M; partial]*
- **Srinivasan 2026.** A Methodology for Selecting and Composing Runtime Architecture Patterns for Production LLM Agents (Srinivasan, 2026). https://arxiv.org/pdf/2605.20173v2 (arXiv:2605.20173v2 (11 August 2026); single independent author; not peer reviewed as read.) *[A; partial]*
- **Stepney et al. 2003.** *A Z Patterns Catalogue I: specification and refactorings* (Stepney, Polack & Toyn, York YCS-2003-349, 2003). https://www-users.york.ac.uk/~ss44/bib/ss/zpattern/349.pdf *[A; partial]*
- **Stocker & Zimmermann 2021.** From Code Refactoring to API Refactoring: Agile Service Design and Evolution (Stocker & Zimmermann, 2021). author PDF (the first run did not record the URL) (Service-Oriented Computing (SummerSOC 2021), CCIS, Springer, 2021, pp. 174–193, DOI 10.1007/978-3-030-87568-8_11 (Crossref-verified).) *[M; partial]*
- **Stocker & Zimmermann 2025.** Interface Refactoring Catalog, Version 1.0 (Stocker & Zimmermann, 2023–2026). https://interface-refactoring.github.io/ ; /refactorings/splitoperation ; /refactorings/by-smells-drivers/ (M. Stocker and O. Zimmermann, *Interface Refactoring Catalog* (IRC), interface-refactoring.github.io, "Version 1.0" (site © 2026; news item 05/2026); entries published at EuroPLoP 2023–2024.) *[A; full]*
- **Stripe 2017.** Stripe API version-change modules (Leach, Stripe engineering blog, 2017). https://stripe.com/blog/api-versioning *[R; full]*
- **Strom et al. 2020.** MITRE ATT&CK: Design and Philosophy (Strom, Applebaum, Miller, Nickels, Pennington & Thomas, 2018/2020). https://attack.mitre.org/docs/ATTACK_Design_and_Philosophy_March_2020.pdf (MITRE Product MP180360R1, originally published July 2018, revised March 2020 (adds sub-techniques). 46 pp.) *[R; full]*
- **Stroustrup & Sutter.** C++ Core Guidelines (Stroustrup & Sutter, eds.; version of Jun 14, 2026). https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines (reconstructed) (isocpp.github.io/CppCoreGuidelines (single-page edition dated Jun 14, 2026).) *[A; partial]*
- **Suryanarayana et al. 2014.** Principle-based catalogue of structural design smells (Ganesh [Samarthyam], Sharma & Suryanarayana, JOT 2013; book *Refactoring for Software Design Smells*, Suryanarayana, Samarthyam & Sharma, 2014). http://www.jot.fm/issues/issue_2013_06/article1.pdf *[A/M; partial]*
- **Sutcliffe & Maiden 1998.** "The domain theory for requirements engineering" (Sutcliffe & Maiden, 1998). IEEE TSE 24(3):174–196; paywalled; a login-walled copy was not used *[—; inaccessible]*
- **Taibi & Lenarduzzi 2018.** On the definition of microservice bad smells (Taibi & Lenarduzzi, 2018). https://researchportal.tuni.fi/en/publications/on-the-definition-of-microservice-bad-smells/ (IEEE Software 35(3):56–62, 2018; doi:10.1109/MS.2018.2141031.) *[M; abstract]*
- **Taibi et al. 2019.** Microservices anti-patterns: a taxonomy (Taibi, Lenarduzzi & Pahl, 2019/2020). held (In A. Bucchiarone et al. (eds.), Microservices: Science and Engineering, Springer, 2019/2020, ch. 1 (author version).) *[M; partial]*
- **Thoughtworks Radar FAQ.** Technology Radar FAQ (Thoughtworks, current page 2026). https://www.thoughtworks.com/radar/faq (thoughtworks.com/radar/faq.) *[A; full]*
- **Tsantalis & Chatzigeorgiou 2009.** Identification of Move Method Refactoring Opportunities (Tsantalis & Chatzigeorgiou, 2009) — JDeodorant. author PDF (the first run did not record the source URL) (IEEE TSE 35(3), May/June 2009, pp. 347–367, DOI 10.1109/TSE.2009.1 (Crossref-verified).) *[M/A; partial]*
- **Tufano et al. 2017.** When and why your code starts to smell bad (and whether the smells go away) (Tufano, Palomba, Bavota, Oliveto, Di Penta, De Lucia & Poshyvanyk, 2017). accepted manuscript (URL not logged by the first run) (IEEE Transactions on Software Engineering 43(11):1063–1088, 2017; doi:10.1109/TSE.2017.2653105; extends ICSE 2015.) *[M; partial]*
- **Uludağ & Matthes 2019.** Identifying and Documenting Recurring Concerns and Best Practices of Agile Coaches and Scrum Masters in Large-Scale Agile Development (Uludağ & Matthes, 2019). https://hillside.net/plop/2019/papers/proceedings/papers/16-uludag.pdf (PLoP '19, Ottawa; HILLSIDE 978-1-941652-14-5; 25 pp.) *[A; partial]*
- **Vakilian et al. 2012.** Use, Disuse, and Misuse of Automated Refactorings (Vakilian, Chen, Negara, Rajkumar, Bailey & Johnson, 2012). author PDF (extended version); the first run did not record the source URL (Proc. ICSE 2012, pp. 233–243, DOI 10.1109/ICSE.2012.6227190 (Crossref-verified); text read is the authors' extended version.) *[M; partial]*
- **van Heesch et al. 2013.** Does Decision Documentation Help Junior Designers Rationalize Their Decisions? A Comparative Multiple-Case Study (van Heesch, Avgeriou & Tang, 2013). http://web.archive.org/web/20150927010434id_/http://www.cs.rug.nl/%7Eparis/papers/JSS13.pdf (Internet Archive copy of the second author's page) (Journal of Systems and Software 86(6):1545–1565; DOI 10.1016/j.jss.2013.01.057.) *[M; partial]*
- **van Welie & van der Veer 2003.** Pattern Languages in Interaction Design: Structure and Organization (van Welie & van der Veer, 2003). authors' PDF (URL not recorded) (M. van Welie & G. C. van der Veer, Proc. INTERACT 2003 (IFIP TC13), 2003 (the saved text states "This paper was published at Interact 2003"; page range not verified).) *[A; full]*
- **Vargas Hernandez et al. 2012.** Experimental Assessment of TRIZ Effectiveness in Idea Generation (Vargas Hernandez, Schmidt & Okudan Kremer, 2012); journal version "Systematic Ideation Effectiveness Study of TRIZ" (2013). https://peer.asee.org/experimental-assessment-of-triz-effectiveness-in-idea-generation.pdf (ASEE Annual Conference 2012, paper AC 2012-4512 (Proceedings pp. 25.612.1–25.612.13). Journal version: Journal of Mechanical Design 135(10):101009 (2013), DOI 10.1115/1.4024976 (abstract only, via Crossref).) *[X; full]*
- **Vasconcelos & Crilly 2016.** Inspiration and Fixation: Questions, Methods, Findings, and Challenges (Vasconcelos & Crilly, 2016). https://api.semanticscholar.org/graph/v1/paper/DOI:10.1016/j.destud.2015.11.001 (abstract; no key, no identifiers) (Design Studies 42:1–32 (2016); DOI 10.1016/j.destud.2015.11.001 (open access at the publisher, which blocked automated retrieval).) *[M; abstract]*
- **Vasilopoulos 2026.** Codified context: infrastructure for AI agents in a complex codebase (Vasilopoulos, 2026). https://arxiv.org/abs/2602.20478 (arXiv 2602.20478v1 (2026), independent researcher.) *[R; partial]*
- **Venners 2005.** "How to use design patterns: a conversation with Erich Gamma, part I" (Venners, 2005). Artima Developer, 23 May 2005 (interview recorded 27 October 2004); artima.com/lejava/articles/gammadp.html *[A; full]*
- **Vernon 2013.** Aggregate design rules of thumb (Vernon, *Implementing Domain-Driven Design*, 2013, ch. 10). InformIT product page; publisher sample pages (ch. 10 and index, PDF) *[A; partial]*
- **Visser 2001.** A Survey of Rewriting Strategies in Program Transformation Systems (Visser, 2001). author preprint (exact URL not recovered by run 1) (Electronic Notes in Theoretical Computer Science 57(2), 2001 (Workshop on Reduction Strategies in Rewriting and Programming); author preprint, 35 pp.) *[R; full]*
- **Vlissides 1996.** Seven Habits of Successful Pattern Writers (1996) and Patterns: The Top Ten Misconceptions (1997) (Vlissides). author's column pages (URLs not recorded by the first run) (J. Vlissides, "Seven Habits of Successful Pattern Writers", *C++ Report*, Nov/Dec 1996 ("Pattern Hatching" column); "Patterns: The Top Ten Misconceptions", *Object Magazine*, March 1997. Author's web copies.) *[A; full]*
- **Vokáč 2004.** Defect frequency and design patterns: an empirical study of industrial code (Vokáč, 2004). https://www.ptidej.net/courses/log6306/fall12/readingnotes/4/Vokac%20-%20Defect%20Frequency%20and%20Design%20Patterns%20-%20An%20Empirical%20Study%20of%20Industrial%20Code.pdf (author manuscript, TeX output dated 24 May 2004, posted as course reading) (IEEE Transactions on Software Engineering 30(12):904–917, 2004; DOI 10.1109/TSE.2004.99.) *[M; partial]*
- **Vokáč et al. 2004.** A controlled experiment comparing the maintainability of programs designed with and without design patterns: a replication in a real programming environment (Vokáč, Tichy, Sjøberg, Arisholm & Aldrin, 2004). author manuscript dated 22 Aug 2003 (the first run; host inferred: Simula Research Laboratory) (Empirical Software Engineering 9(3):149–195, 2004; DOI 10.1023/B:EMSE.0000027778.69251.1f.) *[X; partial]*
- **Wake 2003.** Refactoring Workbook: smell entries with What to Do, Payoff and Contraindications (Wake, 2003). http://web.archive.org/web/20090524220035id_/http://today.java.net/today/2003/11/12/ch3MeasuredSmells.pdf (java.net has closed; archived copy of the excerpt page and PDF); https://www.informit.com/store/refactoring-workbook-9780321109293 ; https://xp123.com/rwb/ (W. C. Wake, *Refactoring Workbook*, Addison-Wesley, 2003 (ISBN 0-321-10929-5); ch. 3 "Measured Smells" (pp. 17–31+) released as a PDF excerpt on java.net (12 Nov 2003); TOC from the publisher and the author's book page.) *[A; partial]*
- **Washizaki et al. 2019.** Studying Software Engineering Patterns for Designing Machine Learning Systems (Washizaki, Uchida, Khomh & Guéhéneuc, 2019). https://arxiv.org/pdf/1910.04736 (reconstructed) (arXiv:1910.04736v2 (IWESEP 2019, preliminary results). The later IEEE Computer 2022 article named in the brief was not read.) *[M; full]*
- **Weigold et al. 2020.** Pattern Views: Concept and Tooling for Interconnected Pattern Languages (Weigold, Barzen, Breitenbücher, Falkenthal, Leymann & Wild, 2020). https://arxiv.org/pdf/2003.09127v1 (arXiv:2003.09127v1 (20 Mar 2020); published in SummerSoC 2020 (Communications in Computer and Information Science 1310, Springer).) *[A; full]*
- **Weiss & Birukou 2007.** Building a Pattern Repository: Benefitting from the Open, Lightweight, and Participative Nature of Wikis (Weiss & Birukou, 2007); with the PatternForge wiki pages (2007–2012). http://www.sce.carleton.ca/faculty/weiss/papers/2007/weiss-wikis4se-2007.pdf ; http://web.archive.org/web/20110928135128id_/http://www.patternforge.net:80/wiki/index.php?title=Beyond_Pattern_Repositories ; http://web.archive.org/web/20110928233105id_/http://www.patternforge.net:80/wiki/index.php?title=Main_Page&oldid=718 ; http://web.archive.org/web/20120703031858id_/http://www.patternforge.net:80/wiki/index.php?title=Main_Page (Wikis for Software Engineering Workshop (Wikis4SE 2007), at WikiSym 2007, Montréal, 21 Oct 2007 (2 pp.). Companion material: PatternForge wiki page "Beyond Pattern Repositories" (last modified 31 July 2007) and main page revisions archived 28 Sept 2011 and 3 July 2012 by the Internet Archive.) *[R; full]*
- **Weiss 2024.** An Exploration of Pattern Mining with ChatGPT (Weiss, 2024). https://arxiv.org/pdf/2412.16814v1 (EuroPLoP 2024, Irsee; DOI 10.1145/3698322.3698338; author's version arXiv:2412.16814v1. Experiment conducted February 2024 with GPT-4.) *[R; partial]*
- **Wellhausen & Fießer 2011.** How to write a pattern? A rough guide for first-time pattern authors (Wellhausen & Fießer, 2011). https://europlop.net/wp-content/uploads/2022/10/How-to-write-a-pattern.pdf (T. Wellhausen & A. Fießer, Proc. 16th European Conference on Pattern Languages of Programs (EuroPLoP 2011), Irsee, Article 5, pp. 1–9, DOI 10.1145/2396716.2396721 (version dated 30 Nov 2011).) *[A; full]*
- **Wendorff 2001.** Assessment of design patterns during software reengineering: lessons learned from a large commercial project (Wendorff, 2001). https://web.archive.org/web/2016id_/http://integrative-paradigm.org/papers/CSMR500.pdf (Internet Archive copy of the author's site; the live URL returned nothing) (Proc. 5th European Conf. on Software Maintenance and Reengineering (CSMR 2001), pp. 77–84; DOI 10.1109/CSMR.2001.914971.) *[R; full]*
- **White et al. 2023.** A prompt pattern catalog to enhance prompt engineering with ChatGPT (White, Fu, Hays, Sandborn, Olea, Gilbert, Elnashar, Spencer-Smith & Schmidt, 2023). https://arxiv.org/abs/2302.11382 (arXiv 2302.11382v1 (2023); later PLoP 2023.) *[A; partial]*
- **Wilcox et al. 2015.** Verified system transformers (Verdi; Wilcox, Woos, Panchekha, Tatlock, Wang, Ernst & Anderson, PLDI 2015). https://homes.cs.washington.edu/~ztatlock/pubs/verdi-wilcox-pldi15.pdf *[T/R; partial]*
- **Winn & Calder 2002.** "Is this a pattern?" (Winn & Calder, 2002). *IEEE Software* 19(1):59–66, DOI 10.1109/52.976942; paywalled; its nine characteristics read through Dearden & Finlay 2006, §4.1 *[A; secondary]*
- **Winston 1970.** Learning Structural Descriptions from Examples (Winston, 1970). https://dspace.mit.edu/server/api/core/bitstreams/12675ee3-1b6f-493d-869c-cde2232acdf7/content (MIT DSpace, handle 1721.1/6884) (PhD thesis, MIT, January 1970; reproduced as MIT Project MAC TR-76 / AI-TR-231, September 1970.) *[T; partial]*
- **Wirfs-Brock & McKean 2003.** Responsibility-Driven Design role stereotypes (Wirfs-Brock & McKean, *Object Design*, 2003; "A Brief Tour of RDD", 2006). http://www.wirfs-brock.com/PDFs/A_Brief-Tour-of-RDD.pdf *[A; partial]*
- **Wojcik et al. 2006.** Attribute-Driven Design (ADD), Version 2.0 (Wojcik, Bachmann, Bass, Clements, Merson, Nord & Wood, 2006). SEI technical-report PDF; the first run did not log the exact URL. (Technical Report CMU/SEI-2006-TR-023 (ESC-TR-2006-023), Software Engineering Institute, November 2006.) *[A; partial]*
- **Wu et al. 1997.** Legacy information-system migration methods: Chicken Little and Butterfly (Brodie & Stonebraker 1993/1995; Wu, Lawless, Bisbal, Grimson et al. 1997). Wu et al., DATASEM '97 paper (TCD; URL not recorded) *[A/R; partial]*
- **Xu & Wu 2026.** Skill availability and presentation granularity in LLM agents: a controlled SkillsBench study (Xu & Wu, 2026). https://arxiv.org/abs/2605.31408 (arXiv 2605.31408v1 (2026).) *[X; partial]*
- **Xu et al. 2025.** MANTRA: enhancing automated method-level refactoring with contextual RAG and multi-agent LLM collaboration (Xu, Lin, Yang & Chen, 2025). https://arxiv.org/abs/2503.14340 (arXiv 2503.14340v2 (2025), Concordia University.) *[X; partial]*
- **Xu et al. 2026.** SWE-Refactor: a repository-level benchmark for real-world LLM-based code refactoring (Xu, Yang & Chen, 2026). https://arxiv.org/pdf/2602.03712 (arXiv 2602.03712v1 (2026), Concordia University.) *[X; partial]*
- **Yamashita & Moonen 2013.** Do developers care about code smells? An exploratory survey (Yamashita & Moonen, 2013). author copy (URL not logged by the first run) (Proc. 20th Working Conference on Reverse Engineering (WCRE 2013), pp. 242–251; doi:10.1109/WCRE.2013.6671299.) *[M; partial]*
- **Ye & Fischer 2002.** Supporting Reuse by Delivering Task-Relevant and Personalized Information [CodeBroker] (Ye & Fischer, 2002). https://l3d.colorado.edu/wp-content/uploads/2022/09/icse2002.pdf (authors' lab archive) (Proceedings of the 24th International Conference on Software Engineering (ICSE 2002), pp. 513–523; DOI 10.1145/581339.581402.) *[M; partial]*
- **Yegge 2004.** Singleton considered stupid (Yegge, 2004). https://sites.google.com/site/steveyegge2/singleton-considered-stupid (Blog post, "Stevey's Drunken Blog Rants", 3 Sep 2004 (re-hosted on Google Sites).) *[A; full]*
- **Yilmaz & Seifert 2011.** Design Heuristics mining: Yilmaz & Seifert 2011, "Creativity through design heuristics: A case study of expert product design"; Daly, Yilmaz, Christian, Seifert & Gonzalez 2012, "Design Heuristics in Engineering Concept Generation". https://www.designheuristics.com/wp-content/uploads/2012/08/7_DesignStudies_2011.pdf ; https://www.designheuristics.com/wp-content/uploads/2012/08/1_JEE_2012.pdf ; https://www.designheuristics.com/wp-content/uploads/2012/08/4_IJEE_2012.pdf (authors' project site). Publisher and repository copies (Wiley, ScienceDirect, Deep Blue) were behind bot walls. (Design Studies 32(4), 384–415, 2011 (DOI 10.1016/j.destud.2011.01.003); Journal of Engineering Education 101(4), 601–629, 2012 (DOI 10.1002/j.2168-9830.2012.tb01121.x; author manuscript read). Companion: Daly et al. 2012, IJEE 28(2), 463–473 (use study; P7's topic).) *[M; partial]*
- **Yilmaz et al. 2010.** Cognitive Heuristics in Design: Instructional Strategies to Increase Creativity in Idea Generation (Yilmaz, Seifert & Gonzalez, 2010). https://www.designheuristics.com/wp-content/uploads/2012/08/12_AIDEAM_2010.pdf (the authors' Design Heuristics site) (Artificial Intelligence for Engineering Design, Analysis and Manufacturing 24:335–355; DOI 10.1017/S0890060410000235.) *[X; full]*
- **Yilmaz et al. 2013.** Can Experienced Designers Learn from New Tools? A Case Study of Idea Generation in a Professional Engineering Team (Yilmaz, Daly, Christian, Seifert & Gonzalez, 2013). https://www.designheuristics.com/wp-content/uploads/2014/06/Can-Experienced-Designers-Learn-from-New-Tools-A-Case-Study-of-Idea-Generation-in-a-Professional-Engineering-Team.pdf (International Journal of Design Creativity and Innovation 2(2):82–96 (online 2013); DOI 10.1080/21650349.2013.832016.) *[M; full]*
- **Yin et al. 2026.** @skills: attention is all you have — an open agent skills protocol (Yin, Li, Shi, Zhang, Seong & Wang, 2026). https://arxiv.org/abs/2608.12610 (arXiv 2608.12610v1 (2026), SylphAI / UT Austin.) *[A; partial]*
- **Yoder & Merson 2020.** "Strangler Patterns" (Yoder & Merson, 2020). PLoP 2020; found as a lead, not fetched *[—; not read]*
- **Yskout et al. 2012.** Experiment on organising a security-pattern catalogue (Yskout, Scandariato & Joosen, 2012). ICSE 2012, pp. 617–627; paper not readable; raw data public *[—; inaccessible]*
- **Yskout et al. 2015.** Experiment on security patterns and design (Yskout, Scandariato & Joosen, 2015). ICSE 2015, pp. 292–302; repository page 404 *[—; inaccessible]*
- **Zannier et al. 2007.** A Model of Design Decision Making Based on Empirical Results of Interviews with Software Designers (Zannier, Chiasson & Maurer, 2007). http://web.archive.org/web/20110331170318id_/http://ase.cpsc.ucalgary.ca/ase/uploads/Publications/ZannierChiassonMaurer2007.pdf (Internet Archive copy of the authors' group page; publisher layout) (Information and Software Technology 49(6):637–653; DOI 10.1016/j.infsof.2007.02.010.) *[M; partial]*
- **Zaostrovnykh et al. 2017.** Vigor's verified-library split (Zaostrovnykh, Pirelli, Iyer, Rizzo, Pedrosa, Argyraki & Candea, SOSP 2019; VigNAT, SIGCOMM 2017). https://vigor-nf.github.io/vigor-paper.pdf *[T/R; partial]*
- **Zdun 2007.** Systematic Pattern Selection Using Pattern Language Grammars and Design Space Analysis (Zdun, 2007). http://web.archive.org/web/20090625182945id_/http://www.infosys.tuwien.ac.at/Staff/zdun/publications/designSpacePatterns.pdf (Internet Archive copy of the author's page) (Software: Practice and Experience 37(9):983–1016 (2007; online 2006); DOI 10.1002/spe.799. Read as the author's preprint (39 pp.; page numbers below are the preprint's).) *[A; full]*
- **Zdun et al. 2018.** Guiding Architectural Decision Making on Quality Aspects in Microservice APIs (Zdun, Stocker, Zimmermann, Pautasso & Lübke, 2018). http://eprints.cs.univie.ac.at/5956/1/Guiding%20Architectural%20Decision%20Making%20on%20Quality%20Aspects%20in%20Microservice%20APIs.pdf (ICSOC 2018 (author copy, University of Vienna eprints).) *[M; partial]*
- **Zhang & Budgen 2012.** What do we know about the effectiveness of software design patterns? (Zhang & Budgen, 2012). https://durham-repository.worktribe.com/output/1476205 (the only open copy found; it returned a bot wall to a plain fetch — not circumvented) (IEEE Transactions on Software Engineering 38(5):1213–1231, 2012; DOI 10.1109/TSE.2011.79.) *[M; secondary]*
- **Zhang & Budgen 2013.** Survey of experienced users of design patterns (Zhang & Budgen, 2013). Information and Software Technology 55(5):822–835, DOI 10.1016/j.infsof.2012.11.003; repository bot wall *[—; inaccessible]*
- **Zhang et al. 2025.** Equipping agents for the real world with Agent Skills (Zhang, Lazuka & Murag / Anthropic, 2025). https://www.anthropic.com/engineering/equipping-agents-for-the-real-world-with-agent-skills (Anthropic Engineering blog, published 16 Oct 2025; update note 18 Dec 2025 (published as an open standard).) *[A; full]*
- **Zhang et al. 2026.** What keeps agent skills from being reusable? Evidence from 138K SKILL.md files (Zhang, Liu, Chen & Ji, 2026). https://arxiv.org/abs/2608.08453 (Agent Skills '26 workshop (San Jose, May 2026); arXiv 2608.08453v1.) *[M; partial]*
- **Zheng et al. 2026.** SkillRouter: skill routing for LLM agents at scale (Zheng, Zhang, Ma et al. / Alibaba, 2026). https://arxiv.org/abs/2603.22455 (arXiv 2603.22455v5 (2026).) *[X; partial]*
- **Zhu et al. 2026.** AI-generated smells: an analysis of code and architecture in LLM- and agent-driven development (Zhu, Tsantalis & Rigby, 2026). https://arxiv.org/abs/2605.02741 (arXiv 2605.02741v1 (2026), Concordia University.) *[X; partial]*
- **Zimmermann 2009.** Reusable architectural decision models: "An Architectural Decision Modeling Framework for Service-Oriented Architecture Design" (Zimmermann, PhD thesis, 2009) with "Reusable Architectural Decision Models for Enterprise Application Development" (Zimmermann, Gschwind, Küster, Leymann & Schuster, 2007). https://ozimmer.ch/assets/SOAD_ArchitecturalDecisionModeling_PhDThesisOlafZimmermann.pdf ; http://soadecisions.org/download/QOSA2007_4880_0015_0032.pdf (Zimmermann, O., Dr. rer. nat. thesis, Universität Stuttgart, 2009 (oral exam 17 March 2009; ISBN 978-3-86624-438-2 per search result); Zimmermann et al., QoSA 2007, LNCS 4880, pp. 15–32. The JSS 82(8) 2009 paper on dependency relations, integrity constraints and production rules (brief target) was not read; the thesis covers the same concepts (§6.3.2 "Temporal Relations and Production Rules").) *[M; partial]*
- **Zimmermann 2015.** Architectural Refactoring: A Task-Centric View on Software Evolution (Zimmermann, 2015). https://www.ost.ch/fileadmin/dateiliste/3_forschung_dienstleistung/institute/ifs/cloud-application-lab/ieeesw-pragarch-archrefactoringv10ac.pdf (linked from the OST project page "Architectural Refactoring for the Cloud (ARC)") (IEEE Software 32(2): 26–29, 2015 ("Pragmatic Architect" column), DOI 10.1109/MS.2015.37; author's copy.) *[A; full]*
- **Zimmermann 2017.** Architectural Refactoring for the Cloud: a Decision-Centric View on Cloud Migration (Zimmermann, SummerSOC 2015; Computing 2017). https://www.ost.ch/fileadmin/dateiliste/3_forschung_dienstleistung/institute/ifs/cloud-application-lab/arc-summersocsubmission2015v11.pdf (submission version for SummerSOC 2015 (v1.1); published as O. Zimmermann, "Architectural refactoring for the cloud: a decision-centric view on cloud migration", Computing 99(2): 129–145, 2017 (online 2016), DOI 10.1007/s00607-016-0520-y (Crossref-verified). The text read is the submission version, which may differ from the journal version.) *[A; partial]*
- **Zimmermann et al. 2022.** Patterns for API Design / Microservice API Patterns (MAP): site introduction, cheat sheet, quality category, Pagination entry (Zimmermann, Stocker, Lübke, Zdun & Pautasso, 2019–2026). https://api-patterns.org/ (home) ; introduction, cheat sheet, quality-category and Pagination pages (paths reconstructed from the site's links: /introduction, /cheatsheet, /patterns/quality, /patterns/quality/dataTransferParsimony/Pagination) (api-patterns.org (© 2019–2023; news items to June 2026); book: Zimmermann, O., Stocker, M., Lübke, D., Zdun, U. & Pautasso, C., *Patterns for API Design: Simplifying Integration with Loosely Coupled Message Exchanges*, Addison-Wesley (Vaughn Vernon Signature Series), 2022.) *[A; full]*
